use crate::engine::Net;
use crate::finder::{ROOM, sure};
use crate::head::{self, Head};
use crate::picture::{Edge, Picture, Region, edges};
use crate::shape::{SHAPES, SUBSET, Shape};

pub(crate) const RIGHT_EYE: usize = 33;
pub(crate) const LEFT_EYE: usize = 263;
const MARKS: usize = 478;
const SIDE: usize = 256;

pub struct Face {
    pub marks: Vec<[f32; 3]>,
    shapes: [f32; SHAPES],
}

impl Face {
    pub fn shape(&self, shape: Shape) -> f32 {
        self.shapes[shape as usize]
    }

    pub fn head(&self) -> Head {
        head::read(&self.marks)
    }
}

pub(crate) fn read(
    mesh: &mut Net,
    gestures: &mut Net,
    picture: &Picture<'_>,
    region: Region,
) -> Option<(Face, Region)> {
    picture.fill(region, SIDE, (0.0, 1.0), Edge::Stretched, mesh.input());
    if !mesh.run() || !sure(mesh.output(1)[0]) {
        return None;
    }
    let (raw, _) = mesh.output(0).as_chunks::<3>();
    let placed = raw.iter().map(|&mark| region.place(mark, SIDE));
    let marks: Vec<[f32; 3]> = placed.take(MARKS).collect();
    let next = around(&marks);
    let (pairs, _) = gestures.input().as_chunks_mut::<2>();
    for (pair, index) in pairs.iter_mut().zip(SUBSET) {
        *pair = [marks[index][0], marks[index][1]];
    }
    if !gestures.run() {
        return None;
    }
    let mut shapes = [0.0; SHAPES];
    shapes.copy_from_slice(&gestures.output(0)[..SHAPES]);
    Some((Face { marks, shapes }, next))
}

fn around(marks: &[[f32; 3]]) -> Region {
    let [left, top, right, bottom] = edges(marks.iter().map(|&[x, y, _]| [x, y]));
    let (from, to) = (marks[RIGHT_EYE], marks[LEFT_EYE]);
    Region {
        centre: [(left + right) / 2.0, (top + bottom) / 2.0],
        side: ROOM * (right - left).max(bottom - top),
        turn: (to[1] - from[1]).atan2(to[0] - from[0]),
    }
}
