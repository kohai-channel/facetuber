use crate::engine::Net;
use crate::finder::{ROOM, sure};
use crate::head::{self, Head};
use crate::picture::{Edge, Picture, Region, edges};
use crate::shape::{SHAPES, SUBSET, Shape};
use crate::smooth::Smooth;

pub(crate) const RIGHT_EYE: usize = 33;
pub(crate) const LEFT_EYE: usize = 263;
const MARKS: usize = 478;
const SIDE: usize = 256;

pub const FACE_OUTLINES: [&[usize]; 15] = [
    &[
        10, 338, 297, 332, 284, 251, 389, 356, 454, 323, 361, 288, 397, 365, 379, 378, 400, 377,
        152, 148, 176, 149, 150, 136, 172, 58, 132, 93, 234, 127, 162, 21, 54, 103, 67, 109, 10,
    ],
    &[33, 7, 163, 144, 145, 153, 154, 155, 133],
    &[33, 246, 161, 160, 159, 158, 157, 173, 133],
    &[263, 249, 390, 373, 374, 380, 381, 382, 362],
    &[263, 466, 388, 387, 386, 385, 384, 398, 362],
    &[46, 53, 52, 65, 55],
    &[70, 63, 105, 66, 107],
    &[276, 283, 282, 295, 285],
    &[300, 293, 334, 296, 336],
    &[61, 146, 91, 181, 84, 17, 314, 405, 321, 375, 291],
    &[61, 185, 40, 39, 37, 0, 267, 269, 270, 409, 291],
    &[78, 95, 88, 178, 87, 14, 317, 402, 318, 324, 308],
    &[78, 191, 80, 81, 82, 13, 312, 311, 310, 415, 308],
    &[469, 470, 471, 472, 469],
    &[474, 475, 476, 477, 474],
];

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
    smooth: &mut Smooth,
    waited: Option<f32>,
) -> Option<(Face, Region)> {
    picture.fill(region, SIDE, (0.0, 1.0), Edge::Stretched, mesh.input());
    if !mesh.run() || !sure(mesh.output(1)[0]) {
        return None;
    }
    let (raw, _) = mesh.output(0).as_chunks::<3>();
    let placed = raw.iter().map(|&mark| region.place(mark, SIDE));
    let mut marks: Vec<[f32; 3]> = placed.take(MARKS).collect();
    let next = around(&marks);
    smooth.apply(waited, &mut marks);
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
