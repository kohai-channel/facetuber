use std::f32::consts::FRAC_PI_2;

use crate::engine::Net;
use crate::head::{Point, between, cross, unit};
use crate::picture::{Bounds, Edge, Picture, Region, edges, overlap};

const MARKS: usize = 21;
const SIDE: usize = 224;
const SURE: f32 = 0.5;
const DEPTH: f32 = 0.4;
const ROOM: f32 = 2.0;
const SHIFT: f32 = 0.1;
const WRIST: usize = 0;
const INDEX: usize = 5;
const MIDDLE: usize = 9;
const RING: usize = 13;
const PINKY: usize = 17;
const KNUCKLES: [usize; 5] = [1, INDEX, MIDDLE, RING, PINKY];
const STEADY: [usize; 12] = [0, 1, 2, 3, 5, 6, 9, 10, 13, 14, 17, 18];
const THUMB_BENDS: (f32, f32) = (35.0, 110.0);
const FINGER_BENDS: (f32, f32) = (20.0, 150.0);
const NEAR: f32 = 0.2;
const NEAR_MARKS: usize = 10;
const SHARED: f32 = 0.2;

pub const HAND_BONES: [&[usize]; 6] = [
    &[0, 1, 2, 3, 4],
    &[0, 5, 6, 7, 8],
    &[5, 9, 10, 11, 12],
    &[9, 13, 14, 15, 16],
    &[13, 17, 18, 19, 20],
    &[0, 17],
];

pub struct Hand {
    pub marks: [Point; MARKS],
    pub right: bool,
}

fn dot(a: Point, b: Point) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn bend(a: Point, b: Point) -> f32 {
    dot(unit(a), unit(b)).clamp(-1.0, 1.0).acos().to_degrees()
}

fn apart(a: Point, b: Point) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

impl Hand {
    pub fn fingers(&self) -> [f32; 5] {
        KNUCKLES.map(|knuckle| {
            let [a, b, c, d] = [0, 1, 2, 3].map(|joint| self.marks[knuckle + joint]);
            let bent = bend(between(a, b), between(b, c)) + bend(between(b, c), between(c, d));
            let (straight, curled) = if knuckle == 1 {
                THUMB_BENDS
            } else {
                FINGER_BENDS
            };
            (1.0 - (bent - straight) / (curled - straight)).clamp(0.0, 1.0)
        })
    }

    pub fn lean(&self) -> f32 {
        let [across, down, _] = between(self.marks[WRIST], self.marks[MIDDLE]);
        across.atan2(-down).to_degrees()
    }

    pub fn spin(&self) -> f32 {
        let wrist = self.marks[WRIST];
        let out = cross(
            between(wrist, self.marks[INDEX]),
            between(wrist, self.marks[PINKY]),
        );
        let palm = if self.right {
            out
        } else {
            out.map(|part| -part)
        };
        let along = unit(between(wrist, self.marks[MIDDLE]));
        let facing = [
            along[2] * along[0],
            along[2] * along[1],
            along[2] * along[2] - 1.0,
        ];
        dot(palm, cross(along, facing))
            .atan2(dot(palm, facing))
            .to_degrees()
    }

    pub fn centre(&self) -> [f32; 2] {
        let palm = [WRIST, INDEX, MIDDLE, RING, PINKY];
        [0, 1].map(|axis| palm.iter().map(|&at| self.marks[at][axis]).sum::<f32>() / 5.0)
    }

    pub fn size(&self) -> f32 {
        let [across, down, away] = between(self.marks[WRIST], self.marks[MIDDLE]);
        (across * across + down * down + away * away).sqrt()
    }

    fn reach(&self) -> f32 {
        let corners = [WRIST, INDEX, PINKY, WRIST].map(|at| self.marks[at]);
        let sides = corners.windows(2).map(|pair| apart(pair[0], pair[1]));
        sides.fold(0.0, f32::max)
    }

    fn bounds(&self) -> Bounds {
        edges(self.marks.map(|[x, y, _]| [x, y]))
    }

    pub(crate) fn same(&self, other: &Hand) -> bool {
        let near = NEAR * self.reach().max(other.reach());
        let pairs = self.marks.iter().zip(&other.marks);
        let matched = pairs.filter(|(a, b)| apart(**a, **b) < near).count();
        matched >= NEAR_MARKS && overlap(self.bounds(), other.bounds()) > SHARED
    }

    fn around(&self) -> Region {
        let wrist = self.marks[WRIST];
        let [index, middle, ring] = [INDEX, MIDDLE, RING].map(|at| self.marks[at]);
        let ahead = [0, 1].map(|axis| ((index[axis] + ring[axis]) / 2.0 + middle[axis]) / 2.0);
        let turn = FRAC_PI_2 - (wrist[1] - ahead[1]).atan2(ahead[0] - wrist[0]);
        let (sin, cos) = turn.sin_cos();
        let turned = STEADY.map(|at| {
            let [x, y, _] = self.marks[at];
            [x * cos + y * sin, y * cos - x * sin]
        });
        let [left, top, right, bottom] = edges(turned);
        let (wide, tall) = (right - left, bottom - top);
        let (across, down) = ((left + right) / 2.0, (top + bottom) / 2.0 - SHIFT * tall);
        Region {
            centre: [across * cos - down * sin, across * sin + down * cos],
            side: ROOM * wide.max(tall),
            turn,
        }
    }
}

pub(crate) fn read(
    mesh: &mut Net,
    picture: &Picture<'_>,
    region: Region,
) -> Option<(Hand, Region)> {
    picture.fill(region, SIDE, (0.0, 1.0), Edge::Stretched, mesh.input());
    if !mesh.run() || mesh.output(1)[0] <= SURE {
        return None;
    }
    let (raw, _) = mesh.output(0).as_chunks::<3>();
    let mut marks = [[0.0; 3]; MARKS];
    for (mark, &raw) in marks.iter_mut().zip(raw) {
        let [x, y, z] = region.place(raw, SIDE);
        *mark = [x, y, z / DEPTH];
    }
    let hand = Hand {
        marks,
        right: mesh.output(2)[0] > 0.5,
    };
    let next = hand.around();
    Some((hand, next))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn upright(right: bool, curled: &[usize]) -> Hand {
        let mut marks = [[0.0; 3]; MARKS];
        let side = if right { 1.0 } else { -1.0 };
        for (finger, knuckle) in KNUCKLES.into_iter().enumerate() {
            let x = side * (40.0 - 20.0 * finger as f32);
            for joint in 0..4 {
                let (up, toward) = match (curled.contains(&finger), joint) {
                    (true, 2) => (-70.0, -20.0),
                    (true, 3) => (-50.0, -20.0),
                    _ => (-50.0 - 20.0 * joint as f32, 0.0),
                };
                marks[knuckle + joint] = [x, up, toward];
            }
        }
        Hand { marks, right }
    }

    #[test]
    fn reads_which_fingers_are_straight() {
        assert_eq!(upright(true, &[]).fingers(), [1.0; 5]);
        assert_eq!(
            upright(false, &[0, 3, 4]).fingers(),
            [0.0, 1.0, 1.0, 0.0, 0.0]
        );
    }

    #[test]
    fn reads_lean_and_spin() {
        for right in [true, false] {
            let hand = upright(right, &[]);
            assert!(hand.lean().abs() < 0.01 && hand.spin().abs() < 0.01);
            let turned = |[x, y, z]: Point| [-x, y, -z];
            let back = Hand {
                marks: hand.marks.map(turned),
                right,
            };
            assert!((back.spin().abs() - 180.0).abs() < 0.01);
            let lying = Hand {
                marks: hand.marks.map(|[x, y, z]| [-y, x, z]),
                right,
            };
            assert!((lying.lean() - 90.0).abs() < 0.01 && lying.spin().abs() < 0.01);
        }
    }

    #[test]
    fn next_region_sits_on_the_palm() {
        let region = upright(true, &[]).around();
        assert!(region.turn.abs() < 1e-6);
        assert!(region.centre[0].abs() < 1e-3 && region.side > 100.0);
    }

    #[test]
    fn same_hand_twice_is_one() {
        let hand = upright(true, &[]);
        let shifted = Hand {
            marks: hand.marks.map(|[x, y, z]| [x + 300.0, y, z]),
            right: true,
        };
        assert!(hand.same(&upright(true, &[1])));
        assert!(!hand.same(&shifted));
    }
}
