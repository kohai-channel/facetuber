use std::ffi::{CStr, CString, c_void};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

type Handle = *mut c_void;

const FLOAT32: i32 = 1;

#[derive(Clone, Copy)]
struct Calls {
    model: unsafe extern "C" fn(*const c_void, usize) -> Handle,
    drop_model: unsafe extern "C" fn(Handle),
    options: unsafe extern "C" fn() -> Handle,
    drop_options: unsafe extern "C" fn(Handle),
    threads: unsafe extern "C" fn(Handle, i32),
    delegate: unsafe extern "C" fn(*const c_void) -> Handle,
    drop_delegate: unsafe extern "C" fn(Handle),
    add_delegate: unsafe extern "C" fn(Handle, Handle),
    interpreter: unsafe extern "C" fn(Handle, Handle) -> Handle,
    drop_interpreter: unsafe extern "C" fn(Handle),
    allocate: unsafe extern "C" fn(Handle) -> i32,
    invoke: unsafe extern "C" fn(Handle) -> i32,
    input: unsafe extern "C" fn(Handle, i32) -> Handle,
    output: unsafe extern "C" fn(Handle, i32) -> Handle,
    outputs: unsafe extern "C" fn(Handle) -> i32,
    kind: unsafe extern "C" fn(Handle) -> i32,
    data: unsafe extern "C" fn(Handle) -> *mut c_void,
    bytes: unsafe extern "C" fn(Handle) -> usize,
}

pub(crate) struct Engine {
    calls: Calls,
}

pub struct Net {
    calls: Calls,
    outputs: i32,
    model: Handle,
    options: Handle,
    delegate: Handle,
    interpreter: Handle,
}

unsafe fn symbol<T: Copy>(library: Handle, name: &CStr) -> Option<T> {
    // SAFETY: `library` is a live handle from `dlopen` and `name` is a C string.
    let found = unsafe { libc::dlsym(library, name.as_ptr()) };
    // SAFETY: the caller names a symbol whose C signature is `T`, a function pointer.
    (!found.is_null()).then(|| unsafe { std::mem::transmute_copy(&found) })
}

impl Engine {
    pub(crate) fn open(library: &Path) -> Option<Engine> {
        let path = CString::new(library.as_os_str().as_bytes()).ok()?;
        // SAFETY: `path` is a C string; the library's initialisers are trusted as the caller's own.
        let library = unsafe { libc::dlopen(path.as_ptr(), libc::RTLD_NOW) };
        if library.is_null() {
            return None;
        }
        // SAFETY: each name is paired with its signature in the library's C header.
        let calls = unsafe {
            Calls {
                model: symbol(library, c"TfLiteModelCreate")?,
                drop_model: symbol(library, c"TfLiteModelDelete")?,
                options: symbol(library, c"TfLiteInterpreterOptionsCreate")?,
                drop_options: symbol(library, c"TfLiteInterpreterOptionsDelete")?,
                threads: symbol(library, c"TfLiteInterpreterOptionsSetNumThreads")?,
                delegate: symbol(library, c"TfLiteXNNPackDelegateCreate")?,
                drop_delegate: symbol(library, c"TfLiteXNNPackDelegateDelete")?,
                add_delegate: symbol(library, c"TfLiteInterpreterOptionsAddDelegate")?,
                interpreter: symbol(library, c"TfLiteInterpreterCreate")?,
                drop_interpreter: symbol(library, c"TfLiteInterpreterDelete")?,
                allocate: symbol(library, c"TfLiteInterpreterAllocateTensors")?,
                invoke: symbol(library, c"TfLiteInterpreterInvoke")?,
                input: symbol(library, c"TfLiteInterpreterGetInputTensor")?,
                output: symbol(library, c"TfLiteInterpreterGetOutputTensor")?,
                outputs: symbol(library, c"TfLiteInterpreterGetOutputTensorCount")?,
                kind: symbol(library, c"TfLiteTensorType")?,
                data: symbol(library, c"TfLiteTensorData")?,
                bytes: symbol(library, c"TfLiteTensorByteSize")?,
            }
        };
        Some(Engine { calls })
    }

    pub(crate) fn net(&self, model: &'static [u8]) -> Option<Net> {
        let calls = self.calls;
        // SAFETY: the calls follow the order the C API asks for and `model` outlives the net. The
        // model, the delegate and the interpreter are checked before use, the options are a plain
        // `new` in the library, and `Net` frees every handle in reverse order.
        unsafe {
            let model = (calls.model)(model.as_ptr().cast(), model.len());
            if model.is_null() {
                return None;
            }
            let options = (calls.options)();
            (calls.threads)(options, 1);
            let delegate = (calls.delegate)(std::ptr::null());
            if !delegate.is_null() {
                (calls.add_delegate)(options, delegate);
            }
            let interpreter = (calls.interpreter)(model, options);
            let mut net = Net {
                calls,
                outputs: 0,
                model,
                options,
                delegate,
                interpreter,
            };
            if interpreter.is_null() || (calls.allocate)(interpreter) != 0 {
                return None;
            }
            net.outputs = (calls.outputs)(interpreter);
            let float = |tensor: Handle| !tensor.is_null() && (calls.kind)(tensor) == FLOAT32;
            let usable = float((calls.input)(interpreter, 0))
                && (0..net.outputs).all(|at| float((calls.output)(interpreter, at)));
            usable.then_some(net)
        }
    }
}

impl Net {
    pub fn open(library: &Path, model: &'static [u8]) -> Option<Net> {
        Engine::open(library)?.net(model)
    }

    pub fn input(&mut self) -> &mut [f32] {
        // SAFETY: the interpreter is live and its first input is a float tensor it owns.
        unsafe {
            let tensor = (self.calls.input)(self.interpreter, 0);
            let count = (self.calls.bytes)(tensor) / size_of::<f32>();
            std::slice::from_raw_parts_mut((self.calls.data)(tensor).cast(), count)
        }
    }

    pub fn run(&mut self) -> bool {
        // SAFETY: the interpreter is live and its tensors are allocated.
        unsafe { (self.calls.invoke)(self.interpreter) == 0 }
    }

    pub fn output(&self, at: i32) -> &[f32] {
        assert!(
            (0..self.outputs).contains(&at),
            "the model has no output {at}"
        );
        // SAFETY: the interpreter is live and `at` names one of its float outputs.
        unsafe {
            let tensor = (self.calls.output)(self.interpreter, at);
            let count = (self.calls.bytes)(tensor) / size_of::<f32>();
            std::slice::from_raw_parts((self.calls.data)(tensor).cast(), count)
        }
    }
}

impl Drop for Net {
    fn drop(&mut self) {
        // SAFETY: each handle came from this library and is freed once, interpreter first.
        unsafe {
            if !self.interpreter.is_null() {
                (self.calls.drop_interpreter)(self.interpreter);
            }
            if !self.delegate.is_null() {
                (self.calls.drop_delegate)(self.delegate);
            }
            (self.calls.drop_options)(self.options);
            (self.calls.drop_model)(self.model);
        }
    }
}
