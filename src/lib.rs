mod engine;
mod finder;
mod hand;
mod head;
mod library;
mod mesh;
mod palm;
mod picture;
mod shape;
mod smooth;

use std::path::Path;
use std::time::Instant;

use engine::Engine;
use palm::HANDS;
use picture::{Region, overlap};
use smooth::Smooth;

pub use engine::Net;
pub use hand::{HAND_BONES, Hand};
pub use head::Head;
pub use mesh::{FACE_OUTLINES, Face};
pub use picture::Picture;
pub use shape::Shape;

#[repr(C, align(64))]
struct Aligned<Bytes: ?Sized>(Bytes);

static FINDER: &Aligned<[u8]> = &Aligned(*include_bytes!("../models/face_detector.tflite"));
static MESH: &Aligned<[u8]> = &Aligned(*include_bytes!("../models/face_landmarks_detector.tflite"));
static GESTURES: &Aligned<[u8]> = &Aligned(*include_bytes!("../models/face_blendshapes.tflite"));
static PALMS: &Aligned<[u8]> = &Aligned(*include_bytes!("../models/hand_detector.tflite"));
static HAND: &Aligned<[u8]> = &Aligned(*include_bytes!("../models/hand_landmarks_detector.tflite"));

const SEARCH_EVERY: u32 = 5;
const FOLLOWED: f32 = 0.5;

pub struct Tracker {
    finder: Net,
    mesh: Net,
    gestures: Net,
    followed: Option<(Region, Instant)>,
    smooth: Smooth,
}

impl Tracker {
    pub fn open(library: &Path) -> Option<Tracker> {
        let engine = Engine::open(library)?;
        Some(Tracker {
            finder: engine.net(&FINDER.0)?,
            mesh: engine.net(&MESH.0)?,
            gestures: engine.net(&GESTURES.0)?,
            followed: None,
            smooth: Smooth::default(),
        })
    }

    pub fn track(&mut self, picture: &Picture<'_>) -> Option<Face> {
        let now = Instant::now();
        let (region, waited) = match self.followed.take() {
            Some((region, seen)) => (region, Some(now.duration_since(seen).as_secs_f32())),
            None => (finder::find(&mut self.finder, picture)?, None),
        };
        let (face, next) = mesh::read(
            &mut self.mesh,
            &mut self.gestures,
            picture,
            region,
            &mut self.smooth,
            waited,
        )?;
        self.followed = Some((next, now));
        Some(face)
    }
}

pub struct Hands {
    finder: Net,
    mesh: Net,
    regions: Vec<Region>,
    waited: u32,
}

impl Hands {
    pub fn open(library: &Path) -> Option<Hands> {
        let engine = Engine::open(library)?;
        Some(Hands {
            finder: engine.net(&PALMS.0)?,
            mesh: engine.net(&HAND.0)?,
            regions: Vec::new(),
            waited: SEARCH_EVERY,
        })
    }

    pub fn track(&mut self, picture: &Picture<'_>) -> Vec<Hand> {
        let mut regions = std::mem::take(&mut self.regions);
        self.waited += 1;
        if regions.len() < HANDS && self.waited >= SEARCH_EVERY {
            self.waited = 0;
            for palm in palm::find(&mut self.finder, picture) {
                let followed = |region: &Region| overlap(region.bounds(), palm.bounds()) > FOLLOWED;
                if regions.len() < HANDS && !regions.iter().any(followed) {
                    regions.push(palm);
                }
            }
        }
        let mut hands: Vec<Hand> = Vec::new();
        for region in regions {
            let Some((hand, next)) = hand::read(&mut self.mesh, picture, region) else {
                continue;
            };
            if !hands.iter().any(|other| hand.same(other)) {
                hands.push(hand);
                self.regions.push(next);
            }
        }
        hands
    }
}
