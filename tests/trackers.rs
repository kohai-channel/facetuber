use std::path::{Path, PathBuf};

use facetuber::{Picture, Shape, Tracker};

const WIDTH: usize = 820;
const HEIGHT: usize = 1024;
const GOOGLE_MARKS: [(usize, [f32; 2]); 5] = [
    (1, [0.4966, 0.2260]),
    (33, [0.4244, 0.1734]),
    (263, [0.5665, 0.1719]),
    (152, [0.4967, 0.3396]),
    (10, [0.4947, 0.0999]),
];
const GOOGLE_YAW: f32 = 1.87;
const GOOGLE_ROLL: f32 = -0.90;

fn local(file: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("local")
        .join(file)
}

#[test]
#[ignore = "needs local/libtensorflowlite_c.so and local/portrait.rgb"]
fn matches_google_on_a_portrait() {
    let rgb = std::fs::read(local("portrait.rgb")).unwrap();
    let picture = Picture::new(&rgb, WIDTH, HEIGHT).unwrap();
    let mut tracker = Tracker::open(&local("libtensorflowlite_c.so")).unwrap();
    for _ in 0..3 {
        let face = tracker.track(&picture).unwrap();
        for (at, [x, y]) in GOOGLE_MARKS {
            let [across, down, _] = face.marks[at];
            assert!((across / WIDTH as f32 - x).abs() < 0.004, "mark {at}");
            assert!((down / HEIGHT as f32 - y).abs() < 0.004, "mark {at}");
        }
        assert!(face.shape(Shape::MouthSmileLeft) > 0.9);
        assert!(face.shape(Shape::MouthSmileRight) > 0.9);
        assert!(face.shape(Shape::EyeBlinkLeft) < 0.3);
        let head = face.head();
        assert!((head.yaw - GOOGLE_YAW).abs() < 1.0, "{head:?}");
        assert!((head.roll - GOOGLE_ROLL).abs() < 1.0, "{head:?}");
    }
}

#[test]
#[ignore = "needs local/libtensorflowlite_c.so"]
fn finds_no_face_in_the_dark() {
    let rgb = vec![0; WIDTH * HEIGHT * 3];
    let picture = Picture::new(&rgb, WIDTH, HEIGHT).unwrap();
    let mut tracker = Tracker::open(&local("libtensorflowlite_c.so")).unwrap();
    assert!(tracker.track(&picture).is_none());
}
