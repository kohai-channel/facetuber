use crate::mesh::{LEFT_EYE, RIGHT_EYE};

const FOREHEAD: usize = 10;
const NOSE_BASE: usize = 2;
const LEAN: f32 = 0.151_17;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Head {
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
}

pub(crate) type Point = [f32; 3];

pub(crate) fn between(from: Point, to: Point) -> Point {
    [to[0] - from[0], to[1] - from[1], to[2] - from[2]]
}

pub(crate) fn cross(a: Point, b: Point) -> Point {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub(crate) fn unit(a: Point) -> Point {
    let length = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
    a.map(|part| part / length)
}

pub(crate) fn read(marks: &[Point]) -> Head {
    let across = unit(between(marks[RIGHT_EYE], marks[LEFT_EYE]));
    let leaned = unit(cross(across, between(marks[FOREHEAD], marks[NOSE_BASE])));
    let along = cross(leaned, across);
    let (sin, cos) = LEAN.sin_cos();
    let away = [0, 1, 2].map(|axis| leaned[axis] * cos - along[axis] * sin);
    let down = cross(away, across);
    Head {
        yaw: (-away[0]).atan2(away[2]).to_degrees(),
        pitch: away[1].asin().to_degrees(),
        roll: across[1].atan2(down[1]).to_degrees(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn turned(yaw: f32, pitch: f32, roll: f32) -> Vec<Point> {
        let rest = [
            (RIGHT_EYE, [-4.4459, -2.664, -3.1734]),
            (LEFT_EYE, [4.4459, -2.664, -3.1734]),
            (FOREHEAD, [0.0, -8.2618, -4.4815]),
            (NOSE_BASE, [0.0, 2.089, -6.0583]),
        ];
        let (yaw, pitch, roll) = (yaw.to_radians(), pitch.to_radians(), roll.to_radians());
        let mut marks = vec![[0.0; 3]; 478];
        for (at, [x, y, z]) in rest {
            let (x, y) = (
                x * roll.cos() - y * roll.sin(),
                x * roll.sin() + y * roll.cos(),
            );
            let (y, z) = (
                y * pitch.cos() + z * pitch.sin(),
                z * pitch.cos() - y * pitch.sin(),
            );
            let (x, z) = (x * yaw.cos() - z * yaw.sin(), x * yaw.sin() + z * yaw.cos());
            marks[at] = [x + 300.0, y + 200.0, z];
        }
        marks
    }

    #[test]
    fn reads_the_turn() {
        let near = |head: Head, yaw: f32, pitch: f32, roll: f32| {
            let off = [head.yaw - yaw, head.pitch - pitch, head.roll - roll];
            off.iter().all(|part| part.abs() < 0.02)
        };
        assert!(near(read(&turned(0.0, 0.0, 0.0)), 0.0, 0.0, 0.0));
        assert!(near(read(&turned(20.0, -15.0, 10.0)), 20.0, -15.0, 10.0));
        assert!(near(read(&turned(-35.0, 25.0, -20.0)), -35.0, 25.0, -20.0));
    }
}
