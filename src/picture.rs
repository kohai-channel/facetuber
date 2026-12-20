pub struct Picture<'a> {
    rgb: &'a [u8],
    width: usize,
    height: usize,
}

#[derive(Clone, Copy)]
pub(crate) struct Region {
    pub(crate) centre: [f32; 2],
    pub(crate) side: f32,
    pub(crate) turn: f32,
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Edge {
    Black,
    Stretched,
}

pub(crate) type Bounds = [f32; 4];

pub(crate) fn overlap(a: Bounds, b: Bounds) -> f32 {
    let across = (a[2].min(b[2]) - a[0].max(b[0])).max(0.0);
    let down = (a[3].min(b[3]) - a[1].max(b[1])).max(0.0);
    let area = |bounds: Bounds| (bounds[2] - bounds[0]) * (bounds[3] - bounds[1]);
    across * down / (area(a) + area(b) - across * down)
}

pub(crate) fn edges(points: impl IntoIterator<Item = [f32; 2]>) -> Bounds {
    let none = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    let widen = |[left, top, right, bottom]: Bounds, [x, y]: [f32; 2]| {
        [left.min(x), top.min(y), right.max(x), bottom.max(y)]
    };
    points.into_iter().fold(none, widen)
}

impl Region {
    pub(crate) fn bounds(&self) -> Bounds {
        let [x, y] = self.centre;
        let half = self.side / 2.0;
        [x - half, y - half, x + half, y + half]
    }

    pub(crate) fn place(&self, [x, y, z]: [f32; 3], side: usize) -> [f32; 3] {
        let (sin, cos) = self.turn.sin_cos();
        let scale = self.side / side as f32;
        let across = x * scale - self.side / 2.0;
        let down = y * scale - self.side / 2.0;
        [
            self.centre[0] + across * cos - down * sin,
            self.centre[1] + across * sin + down * cos,
            z * scale,
        ]
    }
}

impl<'a> Picture<'a> {
    pub fn new(rgb: &'a [u8], width: usize, height: usize) -> Option<Picture<'a>> {
        let whole = width > 0 && rgb.len() == width * height * 3;
        (whole && height > 0).then_some(Picture { rgb, width, height })
    }

    pub(crate) fn whole(&self) -> Region {
        Region {
            centre: [self.width as f32 / 2.0, self.height as f32 / 2.0],
            side: self.width.max(self.height) as f32,
            turn: 0.0,
        }
    }

    fn pixel(&self, x: isize, y: isize, edge: Edge) -> [f32; 3] {
        let (wide, tall) = (self.width as isize, self.height as isize);
        let outside = x < 0 || y < 0 || x >= wide || y >= tall;
        if outside && edge == Edge::Black {
            return [0.0; 3];
        }
        let (x, y) = (x.clamp(0, wide - 1), y.clamp(0, tall - 1));
        let at = (y as usize * self.width + x as usize) * 3;
        [self.rgb[at], self.rgb[at + 1], self.rgb[at + 2]].map(f32::from)
    }

    fn sample(&self, x: f32, y: f32, edge: Edge) -> [f32; 3] {
        let (left, top) = (x.floor(), y.floor());
        let (across, down) = (x - left, y - top);
        let (left, top) = (left as isize, top as isize);
        let corners = [
            (self.pixel(left, top, edge), (1.0 - across) * (1.0 - down)),
            (self.pixel(left + 1, top, edge), across * (1.0 - down)),
            (self.pixel(left, top + 1, edge), (1.0 - across) * down),
            (self.pixel(left + 1, top + 1, edge), across * down),
        ];
        let mut mixed = [0.0; 3];
        for (colour, weight) in corners {
            for (sum, part) in mixed.iter_mut().zip(colour) {
                *sum += part * weight;
            }
        }
        mixed
    }

    pub(crate) fn fill(
        &self,
        region: Region,
        side: usize,
        (low, high): (f32, f32),
        edge: Edge,
        out: &mut [f32],
    ) {
        let (sin, cos) = region.turn.sin_cos();
        let step = region.side / side as f32;
        let (pixels, _) = out.as_chunks_mut::<3>();
        for (at, pixel) in pixels.iter_mut().enumerate() {
            let across = ((at % side) as f32 + 0.5) * step - region.side / 2.0;
            let down = ((at / side) as f32 + 0.5) * step - region.side / 2.0;
            let x = region.centre[0] + across * cos - down * sin;
            let y = region.centre[1] + across * sin + down * cos;
            let colour = self.sample(x - 0.5, y - 0.5, edge);
            for (value, part) in pixel.iter_mut().zip(colour) {
                *value = low + part / 255.0 * (high - low);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_the_turned_region() {
        let rgb: Vec<u8> = (0..4 * 2 * 3).map(|at| at as u8 * 10).collect();
        let picture = Picture::new(&rgb, 4, 2).unwrap();
        let upright = Region {
            centre: [3.0, 1.0],
            side: 2.0,
            turn: 0.0,
        };
        let mut out = [0.0; 2 * 2 * 3];
        picture.fill(upright, 2, (0.0, 255.0), Edge::Black, &mut out);
        assert_eq!(out[..3], [60.0, 70.0, 80.0]);
        assert_eq!(out[9..], [210.0, 220.0, 230.0]);

        let quarter = Region {
            turn: std::f32::consts::FRAC_PI_2,
            ..upright
        };
        picture.fill(quarter, 2, (0.0, 255.0), Edge::Black, &mut out);
        assert!((out[0] - 90.0).abs() < 0.01);
        assert!((out[9] - 180.0).abs() < 0.01);

        let past = Region {
            centre: [5.0, 1.0],
            ..upright
        };
        picture.fill(past, 2, (0.0, 255.0), Edge::Black, &mut out);
        assert_eq!(out[..3], [0.0; 3]);
        picture.fill(past, 2, (0.0, 255.0), Edge::Stretched, &mut out);
        assert_eq!(out[..3], [90.0, 100.0, 110.0]);

        assert!(Picture::new(&rgb, 4, 3).is_none());
    }
}
