# facetuber

Face and hand tracking for VTuber apps, written in Rust. A camera picture goes in; 478 face
points, 52 gestures (blink, jaw, smile, brows and so on), the turn of the head and up to two
hands of 21 points each come out.

It runs the models of MediaPipe's Face Landmarker and Hand Landmarker on one CPU core: no GPU,
no Python, no camera code. On one core of a desktop CPU the face takes about 4 ms a picture and
holds about 37 MB. Each hand being followed adds about 4 ms, and the hand tracker held about
70 MB in a small test program once it had followed a hand.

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
- While it follows a face it steadies the points with the One Euro filter and the settings
  MediaPipe uses on live video, so the points, the gestures and the head tremble less on a still
  face and keep up with a quick move. The filter reads the clock at each call: call `track` once
  per camera picture, as the pictures arrive.
- `face.marks` holds the 478 points: x and y in picture pixels, and a depth in the same unit
  that grows away from the camera.
- `face.shape` gives one of the 52 gestures, from 0 to 1.
- `face.head()` gives degrees. `yaw` grows as the face turns towards the right edge of the
  picture, `pitch` as it looks up and `roll` as it tilts clockwise. They come from four points
  that do not move with the jaw, set against the same points of MediaPipe's resting face.
- `FACE_OUTLINES` lists the points that draw the face as open lines: the oval, the upper and
  lower edge of each eye, brow and lip, and both irises. The oval and the irises end on the
  point they start from. `HAND_BONES` does the same for a hand.
- Unix only for now: the library is opened with `dlopen`.

Hands are a tracker of their own, so a program that tracks only the face loads no hand model:

```rust
use facetuber::Hands;

let mut hands = Hands::open(Path::new("libtensorflowlite_c.so"))?;
for hand in hands.track(&picture) {
    let [thumb, index, middle, ring, pinky] = hand.fingers();
}
```

- `Hands::track` follows up to two hands and searches the picture for palms every fifth
  picture while it follows fewer than two.
- `hand.marks` holds the 21 points in MediaPipe's order, wrist first, in the same units as the
  face points.
- `hand.right` tells a right hand from a left one as the picture shows it, so a mirrored
  picture swaps them. Checked on MediaPipe's test pictures of left and right hands.
- `hand.fingers()` gives how straight each finger is, from 0 (curled) to 1.
- `hand.lean()` gives degrees: 0 with the fingers pointing up, growing clockwise in the
  picture. `hand.spin()` gives the turn about the hand's long axis: 0 with the palm to the
  camera, 180 with its back to it.
- `hand.centre()` gives the middle of the palm in picture pixels and `hand.size()` the length
  from the wrist to the middle knuckle, which grows as the hand nears the camera.

## The inference library

The five models are built into the crate. Running them takes TensorFlow Lite's C library,
which is not part of this repository:

```sh
scripts/build-tflite.sh /path/to/an/empty/folder
```

That clones TensorFlow 2.19.0 and builds `build/libtensorflowlite_c.so` there. It needs git,
CMake, Ninja and a C++ compiler, and took about 15 minutes on eight cores. Hand the path of the
built file to `Tracker::open` and `Hands::open`.

## Tests

`cargo test` runs what needs nothing else. Five more tests run the models and need
`local/libtensorflowlite_c.so`. Three of them compare the trackers with the output of Google's
own package on `portrait.jpg`, `victory.jpg` and `left_hands.jpg` from MediaPipe's test assets,
decoded to raw RGB as `local/portrait.rgb` (820 by 1024), `local/victory.rgb` (342 by 362) and
`local/left_hands.rgb` (720 by 382). Run them with `cargo test -- --ignored`.

## Credits

- The files in `models/` are the three models inside Google's `face_landmarker.task`
  (BlazeFace short range, Face Mesh V2 and Blendshape V2) and the two inside its
  `hand_landmarker.task` (palm detection and hand landmarks, full), unchanged. Apache-2.0.
- The steps around the models follow MediaPipe's Face Landmarker and Hand Landmarker graphs.
  Apache-2.0.
- TensorFlow Lite is Apache-2.0 and XNNPACK, which it uses for the arithmetic, is BSD.
