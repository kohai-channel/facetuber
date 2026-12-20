use crate::engine::Net;
use crate::picture::{Edge, Picture, Region};

pub(crate) const ROOM: f32 = 1.5;
const SIDE: usize = 128;
const SURE: f32 = 0.5;
const CELLS: usize = SIDE / 8;

pub(crate) fn chance(logit: f32) -> f32 {
    1.0 / (1.0 + (-logit).exp())
}

pub(crate) fn sure(logit: f32) -> bool {
    chance(logit) > SURE
}

pub(crate) fn anchor(index: usize, fine: usize) -> [f32; 2] {
    let (cell, cells) = if index < fine * fine * 2 {
        (index / 2, fine)
    } else {
        ((index - fine * fine * 2) / 6, fine / 2)
    };
    [
        ((cell % cells) as f32 + 0.5) / cells as f32,
        ((cell / cells) as f32 + 0.5) / cells as f32,
    ]
}

pub(crate) fn find(finder: &mut Net, picture: &Picture<'_>) -> Option<Region> {
    let whole = picture.whole();
    picture.fill(whole, SIDE, (-1.0, 1.0), Edge::Black, finder.input());
    if !finder.run() {
        return None;
    }
    let scores = finder.output(1).iter().enumerate();
    let (best, score) = scores.max_by(|a, b| a.1.total_cmp(b.1))?;
    if !sure(*score) {
        return None;
    }
    let raw = &finder.output(0)[best * 16..best * 16 + 16];
    let [x, y] = anchor(best, CELLS);
    let scale = SIDE as f32;
    let spot = |across: f32, down: f32| {
        [
            whole.centre[0] + (across / scale + x - 0.5) * whole.side,
            whole.centre[1] + (down / scale + y - 0.5) * whole.side,
        ]
    };
    let (right, left) = (spot(raw[4], raw[5]), spot(raw[6], raw[7]));
    Some(Region {
        centre: spot(raw[0], raw[1]),
        side: ROOM * raw[2].max(raw[3]) / scale * whole.side,
        turn: (left[1] - right[1]).atan2(left[0] - right[0]),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anchors_sit_mid_cell() {
        assert_eq!(anchor(0, 16), [1.0 / 32.0, 1.0 / 32.0]);
        assert_eq!(anchor(511, 16), [31.0 / 32.0, 31.0 / 32.0]);
        assert_eq!(anchor(512, 16), [1.0 / 16.0, 1.0 / 16.0]);
        assert_eq!(anchor(895, 16), [15.0 / 16.0, 15.0 / 16.0]);
        assert_eq!(anchor(2015, 24), [23.0 / 24.0, 23.0 / 24.0]);
    }
}
