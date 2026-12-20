use std::f32::consts::FRAC_PI_2;

use crate::engine::Net;
use crate::finder::{anchor, chance, sure};
use crate::picture::{Bounds, Edge, Picture, Region, overlap};

pub(crate) const HANDS: usize = 2;
const SIDE: usize = 192;
const CELLS: usize = SIDE / 8;
const VALUES: usize = 18;
const SAME: f32 = 0.3;
const ROOM: f32 = 2.6;
const SHIFT: f32 = 0.5;
const WRIST: usize = 4;
const MIDDLE: usize = 8;

type Palm = [f32; VALUES];

fn bounds(palm: &Palm) -> Bounds {
    let [x, y, wide, tall] = [palm[0], palm[1], palm[2] / 2.0, palm[3] / 2.0];
    [x - wide, y - tall, x + wide, y + tall]
}

fn region(palm: &Palm) -> Region {
    let up = palm[WRIST + 1] - palm[MIDDLE + 1];
    let turn = FRAC_PI_2 - up.atan2(palm[MIDDLE] - palm[WRIST]);
    let (sin, cos) = turn.sin_cos();
    Region {
        centre: [
            palm[0] + SHIFT * palm[3] * sin,
            palm[1] - SHIFT * palm[3] * cos,
        ],
        side: ROOM * palm[2].max(palm[3]),
        turn,
    }
}

fn merged(same: &[(f32, Palm)]) -> Palm {
    let weight: f32 = same.iter().map(|(score, _)| score).sum();
    let mut palm = [0.0; VALUES];
    for (score, values) in same {
        for (sum, value) in palm.iter_mut().zip(values) {
            *sum += value * score / weight;
        }
    }
    palm
}

pub(crate) fn find(finder: &mut Net, picture: &Picture<'_>) -> Vec<Region> {
    let whole = picture.whole();
    picture.fill(whole, SIDE, (0.0, 1.0), Edge::Black, finder.input());
    if !finder.run() {
        return Vec::new();
    }
    let scale = SIDE as f32;
    let (raw, _) = finder.output(0).as_chunks::<VALUES>();
    let scored = raw.iter().zip(finder.output(1)).enumerate();
    let mut found: Vec<(f32, Palm)> = scored
        .filter(|(_, (_, score))| sure(**score))
        .map(|(index, (values, score))| {
            let [x, y] = anchor(index, CELLS);
            let mut palm = *values;
            for (at, value) in palm.iter_mut().enumerate() {
                *value = match at {
                    2 | 3 => *value / scale * whole.side,
                    _ if at % 2 == 0 => whole.centre[0] + (*value / scale + x - 0.5) * whole.side,
                    _ => whole.centre[1] + (*value / scale + y - 0.5) * whole.side,
                };
            }
            (chance(*score), palm)
        })
        .collect();
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut regions = Vec::new();
    while regions.len() < HANDS && !found.is_empty() {
        let best = found.remove(0);
        let near = |other: &(f32, Palm)| overlap(bounds(&best.1), bounds(&other.1)) > SAME;
        let (mut same, rest): (Vec<_>, Vec<_>) = found.into_iter().partition(near);
        same.push(best);
        regions.push(region(&merged(&same)));
        found = rest;
    }
    regions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upright_palm_gives_upright_region() {
        let mut palm = [0.0; VALUES];
        palm[..4].copy_from_slice(&[100.0, 200.0, 40.0, 60.0]);
        (palm[WRIST], palm[WRIST + 1]) = (100.0, 230.0);
        (palm[MIDDLE], palm[MIDDLE + 1]) = (100.0, 180.0);
        let found = region(&palm);
        assert!(found.turn.abs() < 1e-6);
        assert_eq!((found.centre, found.side), ([100.0, 170.0], 156.0));
    }

    #[test]
    fn overlapping_palms_merge_by_score() {
        let palm = |x: f32| {
            let mut palm = [0.0; VALUES];
            palm[..4].copy_from_slice(&[x, 50.0, 40.0, 40.0]);
            palm
        };
        let both = merged(&[(0.75, palm(100.0)), (0.25, palm(108.0))]);
        assert_eq!(both[0], 102.0);
        assert!(overlap(bounds(&palm(100.0)), bounds(&palm(108.0))) > SAME);
        assert_eq!(overlap(bounds(&palm(100.0)), bounds(&palm(300.0))), 0.0);
    }
}
