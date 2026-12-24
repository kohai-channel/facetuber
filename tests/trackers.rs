use std::path::{Path, PathBuf};

use facetuber::{Hand, Hands, Net, Picture, Shape, Tracker};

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
const WRIST: usize = 0;
const INDEX_TIP: usize = 8;
const PINKY_TIP: usize = 20;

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

#[repr(align(16))]
struct Model<Bytes: ?Sized>(Bytes);

static GESTURES: &Model<[u8]> = &Model(*include_bytes!("../models/face_blendshapes.tflite"));

#[test]
#[ignore = "needs local/libtensorflowlite_c.so"]
fn runs_a_model_of_the_caller() {
    let library = local("libtensorflowlite_c.so");
    assert!(Net::open(&library, b"not a model").is_none());
    let mut net = Net::open(&library, &GESTURES.0).unwrap();
    for (at, value) in net.input().iter_mut().enumerate() {
        *value = (at as f32 * 0.7).sin();
    }
    assert!(net.run());
    let shapes = net.output(0);
    assert_eq!(shapes.len(), 52);
    assert!(shapes.iter().all(|value| (0.0..=1.0).contains(value)));
}

fn settled(file: &str, width: usize, height: usize) -> Vec<(bool, [[f32; 2]; 3], [f32; 5])> {
    let rgb = std::fs::read(local(file)).unwrap();
    let picture = Picture::new(&rgb, width, height).unwrap();
    let mut hands = Hands::open(&local("libtensorflowlite_c.so")).unwrap();
    let found = (0..6).fold(Vec::new(), |_, _| hands.track(&picture));
    let read = |hand: &Hand| {
        let at = |mark: usize| {
            let [x, y, _] = hand.marks[mark];
            [x / width as f32, y / height as f32]
        };
        let marks = [WRIST, INDEX_TIP, PINKY_TIP].map(at);
        (hand.right, marks, hand.fingers())
    };
    found.iter().map(read).collect()
}

fn close(found: [[f32; 2]; 3], google: [[f32; 2]; 3]) -> bool {
    let mut pairs = found.as_flattened().iter().zip(google.as_flattened());
    pairs.all(|(a, b)| (a - b).abs() < 0.008)
}

#[test]
#[ignore = "needs local/libtensorflowlite_c.so and local/victory.rgb"]
fn matches_google_on_a_victory_sign() {
    let hands = settled("victory.rgb", 342, 362);
    let [(right, marks, fingers)] = hands[..] else {
        panic!("{} hands", hands.len());
    };
    let google = [[0.5277, 0.8013], [0.587, 0.1725], [0.3961, 0.6124]];
    assert!(right && close(marks, google), "{marks:?}");
    assert!(fingers[1] > 0.9 && fingers[2] > 0.9, "{fingers:?}");
    assert!(fingers[3] < 0.1 && fingers[4] < 0.1, "{fingers:?}");
}

#[test]
#[ignore = "needs local/libtensorflowlite_c.so and local/left_hands.rgb"]
fn follows_two_left_hands() {
    let hands = settled("left_hands.rgb", 720, 382);
    let [(false, down, _), (false, up, _)] = hands[..] else {
        panic!("{hands:?}");
    };
    let (up, down) = if up[0][1] < down[0][1] {
        (down, up)
    } else {
        (up, down)
    };
    let google_up = [[0.1861, 0.9432], [0.3586, 0.1376], [0.0976, 0.2332]];
    let google_down = [[0.8126, 0.0547], [0.6405, 0.8602], [0.9013, 0.7646]];
    assert!(close(up, google_up), "{up:?}");
    assert!(close(down, google_down), "{down:?}");
}

#[test]
#[ignore = "needs local/libtensorflowlite_c.so"]
fn finds_no_hand_in_the_dark() {
    let rgb = vec![0; 64 * 48 * 3];
    let picture = Picture::new(&rgb, 64, 48).unwrap();
    let mut hands = Hands::open(&local("libtensorflowlite_c.so")).unwrap();
    assert!(hands.track(&picture).is_empty());
}
