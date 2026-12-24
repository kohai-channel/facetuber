use std::ffi::{CStr, c_void};
use std::path::Path;

pub(crate) type Handle = *mut c_void;

#[cfg(unix)]
pub(crate) fn open(path: &Path) -> Option<Handle> {
    use std::os::unix::ffi::OsStrExt;

    let path = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
    // SAFETY: `path` is a C string; the library's initialisers are trusted as the caller's own.
    let library = unsafe { libc::dlopen(path.as_ptr(), libc::RTLD_NOW) };
    (!library.is_null()).then_some(library)
}

#[cfg(unix)]
unsafe fn address(library: Handle, name: &CStr) -> Handle {
    // SAFETY: the caller hands a live handle from `open`, and `name` is a C string.
    unsafe { libc::dlsym(library, name.as_ptr()) }
}

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(path: *const u16) -> Handle;
    fn GetProcAddress(library: Handle, name: *const std::ffi::c_char) -> Handle;
}

#[cfg(windows)]
pub(crate) fn open(path: &Path) -> Option<Handle> {
    use std::os::windows::ffi::OsStrExt;

    let mut path: Vec<u16> = path.as_os_str().encode_wide().collect();
    if path.contains(&0) {
        return None;
    }
    path.push(0);
    // SAFETY: `path` ends in zero; the library's initialisers are trusted as the caller's own.
    let library = unsafe { LoadLibraryW(path.as_ptr()) };
    (!library.is_null()).then_some(library)
}

#[cfg(windows)]
unsafe fn address(library: Handle, name: &CStr) -> Handle {
    // SAFETY: the caller hands a live handle from `open`, and `name` is a C string.
    unsafe { GetProcAddress(library, name.as_ptr()) }
}

pub(crate) unsafe fn symbol<T: Copy>(library: Handle, name: &CStr) -> Option<T> {
    // SAFETY: the caller hands a live handle from `open`.
    let found = unsafe { address(library, name) };
    // SAFETY: the caller names a symbol whose C signature is `T`, a function pointer.
    (!found.is_null()).then(|| unsafe { std::mem::transmute_copy(&found) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn symbols_of_a_library_are_found() {
        let (system, name) = if cfg!(windows) {
            ("kernel32.dll", c"GetTickCount")
        } else if cfg!(target_os = "macos") {
            ("/usr/lib/libSystem.B.dylib", c"getpid")
        } else {
            ("libc.so.6", c"getpid")
        };
        let library = open(Path::new(system)).unwrap();
        // SAFETY: both take nothing and return 32 bits on their system.
        let call = unsafe { symbol::<extern "system" fn() -> u32>(library, name) };
        assert!(call.unwrap()() > 0);
        // SAFETY: nothing is called.
        let missing = unsafe { symbol::<extern "system" fn()>(library, c"no_such_symbol") };
        assert!(missing.is_none());
        assert!(open(Path::new("no-such-library")).is_none());
    }
}
