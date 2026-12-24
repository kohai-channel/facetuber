# facetuber

Face and hand tracking for VTuber apps, in Rust, on one CPU core.

> **Status:** pre-release, and the API can still change. Face points, gestures, head angles and hands work today on Linux. On Windows and macOS it builds and loads the library, but nobody has run the models there yet.

```rust
use std::path::Path;

use facetuber::{Hands, Picture, Shape, Tracker};

let library = Path::new("libtensorflowlite_c.so");
let mut tracker = Tracker::open(library)?;
let mut hands = Hands::open(library)?;

let picture = Picture::new(&rgb, width, height)?;
if let Some(face) = tracker.track(&picture) {
    let head = face.head();
    let jaw = face.shape(Shape::JawOpen);
}
for hand in hands.track(&picture) {
    let [thumb, index, middle, ring, pinky] = hand.fingers();
}
```

Each call takes one camera picture as rows of 8-bit RGB. A face comes back as 478 points, 52 gestures and the turn of the head; a hand as 21 points, how straight each finger is, and its lean, spin, centre and size.

## What sets it apart

- No GPU, no Python and no camera code. On one core of a desktop CPU the face takes about 4 ms a picture and each hand about 4 ms more.
- The face points are steadied while a face is followed, so a still face trembles less and a quick move still keeps up.
- Hands are a tracker of their own: a program that only needs the face loads no hand model.
- `FACE_OUTLINES` and `HAND_BONES` list the points to join to draw what the tracker sees.
- The models are built into the crate, so nothing is downloaded at run time.
- `Net::open` runs a TensorFlow Lite model of your own on the same library: fill `input()`, call `run()` and read `output(0)`.

## Install

```sh
cargo add facetuber
```

Running the models takes TensorFlow Lite's C library, which is not part of the crate. [`scripts/build-tflite.sh`](scripts/build-tflite.sh) builds it from source into an empty folder; it needs git, CMake, Ninja and a C++ compiler and took about 15 minutes on eight cores. Hand the path of the built `libtensorflowlite_c.so` to `Tracker::open` and `Hands::open`.

## Reading the result

- `face.marks`: x and y in picture pixels, and a depth in the same unit that grows away from the camera.
- `face.shape(..)`: 0 to 1.
- `face.head()`: degrees. `yaw` grows as the face turns towards the right edge of the picture, `pitch` as it looks up and `roll` as it tilts clockwise.
- `hand.marks`: wrist first, in the same units as the face. `hand.right` is the hand as the picture shows it, so a mirrored picture swaps them.
- `hand.fingers()`: 0 curled to 1 straight. `hand.lean()` is 0 with the fingers up and grows clockwise; `hand.spin()` is 0 with the palm to the camera and 180 with its back to it.
- `hand.centre()` and `hand.size()`: picture pixels. The size is the wrist to the middle knuckle, so it grows as the hand nears the camera.
- Call `track` once per camera picture, as the pictures arrive: the steadying reads the clock.

## Tests

`cargo test` runs the unit tests. Six more run the models and need `local/libtensorflowlite_c.so`; three of them also read `portrait.jpg`, `victory.jpg` and `left_hands.jpg` from MediaPipe's test assets, decoded to raw RGB as `local/portrait.rgb`, `local/victory.rgb` and `local/left_hands.rgb`. Run them with `cargo test -- --ignored`.

## License

Licensed under either of [Apache License 2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT), at your option. The models in `models/` and the point lists in the code come from Google's MediaPipe, under Apache License 2.0.

facetuber is not affiliated with Google.
