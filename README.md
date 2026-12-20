# facetuber

Face tracking for VTuber apps, written in Rust. A camera picture goes in; 478 face points, 52
gestures (blink, jaw, smile, brows and so on) and the turn of the head come out.

It runs the models of MediaPipe's Face Landmarker on one CPU core: no GPU, no Python, no
camera code. On one core of a desktop CPU a picture takes about 4 ms and the tracker holds
about 37 MB.

## Use

```rust
use std::path::Path;

use facetuber::{Picture, Shape, Tracker};

let mut tracker = Tracker::open(Path::new("libtensorflowlite_c.so"))?;
let picture = Picture::new(&rgb, width, height)?;
if let Some(face) = tracker.track(&picture) {
    let head = face.head();
    let jaw = face.shape(Shape::JawOpen);
}
```

- `Picture::new` takes rows of 8-bit RGB with no padding.
- `Tracker::track` searches the whole picture for a face once and then follows it from one
  picture to the next. It searches again after losing it.
- `face.marks` holds the 478 points: x and y in picture pixels, and a depth in the same unit
  that grows away from the camera.
- `face.shape` gives one of the 52 gestures, from 0 to 1.
- `face.head()` gives degrees. `yaw` grows as the face turns towards the right edge of the
  picture, `pitch` as it looks up and `roll` as it tilts clockwise. They come from four points
  that do not move with the jaw, set against the same points of MediaPipe's resting face.
- Unix only for now: the library is opened with `dlopen`.

## The inference library

The three models are built into the crate. Running them takes TensorFlow Lite's C library,
which is not part of this repository:

```sh
scripts/build-tflite.sh /path/to/an/empty/folder
```

That clones TensorFlow 2.19.0 and builds `build/libtensorflowlite_c.so` there. It needs git,
CMake, Ninja and a C++ compiler, and took about 15 minutes on eight cores. Hand the path of the
built file to `Tracker::open`.

## Tests

`cargo test` runs what needs nothing else. Two more tests run the models and need
`local/libtensorflowlite_c.so`. One of them compares the tracker with the output of Google's
own package on `portrait.jpg` from MediaPipe's test assets, decoded to raw RGB as
`local/portrait.rgb` (820 by 1024). Run them with `cargo test -- --ignored`.

## Credits

- The files in `models/` are the three models inside Google's `face_landmarker.task`
  (BlazeFace short range, Face Mesh V2 and Blendshape V2), unchanged. Apache-2.0.
- The steps around the models follow MediaPipe's Face Landmarker graphs. Apache-2.0.
- TensorFlow Lite is Apache-2.0 and XNNPACK, which it uses for the arithmetic, is BSD.
