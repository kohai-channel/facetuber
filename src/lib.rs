mod engine;
mod finder;
mod head;
mod mesh;
mod picture;
mod shape;

use std::path::Path;

use engine::{Engine, Net};
use picture::Region;

pub use head::Head;
pub use mesh::Face;
pub use picture::Picture;
pub use shape::Shape;

#[repr(C, align(64))]
struct Aligned<Bytes: ?Sized>(Bytes);

static FINDER: &Aligned<[u8]> = &Aligned(*include_bytes!("../models/face_detector.tflite"));
static MESH: &Aligned<[u8]> = &Aligned(*include_bytes!("../models/face_landmarks_detector.tflite"));
static GESTURES: &Aligned<[u8]> = &Aligned(*include_bytes!("../models/face_blendshapes.tflite"));

pub struct Tracker {
    finder: Net,
    mesh: Net,
    gestures: Net,
    region: Option<Region>,
}

impl Tracker {
    pub fn open(library: &Path) -> Option<Tracker> {
        let engine = Engine::open(library)?;
        Some(Tracker {
            finder: engine.net(&FINDER.0)?,
            mesh: engine.net(&MESH.0)?,
            gestures: engine.net(&GESTURES.0)?,
            region: None,
        })
    }

    pub fn track(&mut self, picture: &Picture<'_>) -> Option<Face> {
        let region = match self.region.take() {
            Some(region) => region,
            None => finder::find(&mut self.finder, picture)?,
        };
        let (face, next) = mesh::read(&mut self.mesh, &mut self.gestures, picture, region)?;
        self.region = Some(next);
        Some(face)
    }
}
