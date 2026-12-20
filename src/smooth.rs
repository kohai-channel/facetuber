use std::f32::consts::TAU;

use crate::head::Point;
use crate::picture::edges;

const STILL_HZ: f32 = 0.05;
const QUICKEN: f32 = 80.0;
const SPEED_HZ: f32 = 1.0;

struct Kept {
    raw: f32,
    speed: f32,
    shown: f32,
}

#[derive(Default)]
pub(crate) struct Smooth {
    kept: Vec<[Kept; 3]>,
}

fn weight(cutoff: f32, dt: f32) -> f32 {
    1.0 / (1.0 + 1.0 / (TAU * cutoff * dt))
}

fn size(marks: &[Point]) -> f32 {
    let [left, top, right, bottom] = edges(marks.iter().map(|&[x, y, _]| [x, y]));
    ((right - left) + (bottom - top)) / 2.0
}

impl Smooth {
    pub(crate) fn apply(&mut self, waited: Option<f32>, marks: &mut [Point]) {
        let Some(dt) = waited else {
            let fresh = |raw: f32| Kept {
                raw,
                speed: 0.0,
                shown: raw,
            };
            self.kept = marks.iter().map(|mark| mark.map(fresh)).collect();
            return;
        };
        let pace = size(marks) * dt;
        for (value, kept) in marks
            .iter_mut()
            .flatten()
            .zip(self.kept.iter_mut().flatten())
        {
            let speed = (*value - kept.raw) / pace;
            kept.speed += (speed - kept.speed) * weight(SPEED_HZ, dt);
            let cutoff = STILL_HZ + QUICKEN * kept.speed.abs();
            kept.shown += (*value - kept.shown) * weight(cutoff, dt);
            kept.raw = *value;
            *value = kept.shown;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: Option<f32> = Some(1.0 / 30.0);

    fn face(nose: f32) -> [Point; 3] {
        [[0.0, 0.0, 0.0], [100.0, 100.0, 0.0], [nose, 50.0, 0.0]]
    }

    #[test]
    fn steadies_a_trembling_mark() {
        let mut smooth = Smooth::default();
        smooth.apply(None, &mut face(50.0));
        let mut worst: f32 = 0.0;
        for look in 0..60 {
            let mut marks = face(if look % 2 == 0 { 50.5 } else { 49.5 });
            smooth.apply(DT, &mut marks);
            if look >= 30 {
                worst = worst.max((marks[2][0] - 50.0).abs());
            }
        }
        assert!(worst < 0.15, "{worst}");
    }

    #[test]
    fn keeps_up_with_a_quick_move() {
        let mut smooth = Smooth::default();
        smooth.apply(None, &mut face(50.0));
        let mut marks = face(50.0);
        for look in 1..=5 {
            marks = face(50.0 + 2.0 * look as f32);
            smooth.apply(DT, &mut marks);
        }
        assert!(marks[2][0] > 59.0, "{}", marks[2][0]);
    }

    #[test]
    fn starts_afresh_on_a_new_face() {
        let mut smooth = Smooth::default();
        smooth.apply(None, &mut face(50.0));
        let mut marks = face(80.0);
        smooth.apply(None, &mut marks);
        assert_eq!(marks[2][0], 80.0);
    }
}
