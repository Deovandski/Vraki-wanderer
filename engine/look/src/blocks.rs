//! A model of the Atlas in a few blocks, for whoever sees it from across the street.
//!
//! Sanbi has a lamp every 15 metres. The light model of one has about 700 triangles, and dozens of them are in sight at
//! once. From 15 metres away a lamp is some 20 lines of the picture high, so there it is enough that it has the right
//! width and colour at every height. That can be read off any model, and nobody has to draw it.

use atlas::{Corner, Model};

/// How many slices a model is cut into, from its foot to its top, for whoever sees it from across the street, and from the
/// next street.
pub(crate) const SLICES: usize = 16;
pub(crate) const FEW_SLICES: usize = 4;

/// One slice, or some that look the same.
#[derive(Debug, Clone, Copy)]
struct Slice {
    /// From where to where: wide, high and deep.
    low: [f32; 3],
    high: [f32; 3],
    /// How much skin there is, and the sum of its colours.
    skin: f32,
    colour: [f32; 3],
    /// How much of it gives light, and the colours of that.
    lit: f32,
    light: [f32; 3],
}

impl Slice {
    /// The frame around the glass of a lamp has more skin than the glass, for one sees both of its sides.
    fn glows(&self) -> bool {
        self.lit > 0.15 * self.skin
    }

    fn colour(&self) -> [u8; 3] {
        let (sum, of) = if self.glows() {
            (self.light, self.lit)
        } else {
            (self.colour, self.skin)
        };
        sum.map(|v| (v / of).round() as u8)
    }

    fn like(&self, other: &Slice) -> bool {
        let far = |a: [f32; 3], b: [f32; 3]| {
            let wide = (self.high[0] - self.low[0]).max(self.high[2] - self.low[2]);
            [0, 2].iter().any(|k| (a[*k] - b[*k]).abs() > 0.08 * wide)
        };
        let (a, b) = (self.colour(), other.colour());
        let same = (0..3).all(|k| a[k].abs_diff(b[k]) < 28);
        same && self.glows() == other.glows()
            && !far(self.low, other.low)
            && !far(self.high, other.high)
    }

    fn join(&mut self, other: &Slice) {
        for k in 0..3 {
            self.low[k] = self.low[k].min(other.low[k]);
            self.high[k] = self.high[k].max(other.high[k]);
            self.colour[k] += other.colour[k];
            self.light[k] += other.light[k];
        }
        self.skin += other.skin;
        self.lit += other.lit;
    }
}

/// The model in blocks.
pub(crate) fn blocks(model: &Model, count: usize) -> Model {
    let [low, high] = model.bounds();
    let tall = (high[1] - low[1]).max(0.01);
    let mut slices: Vec<Option<Slice>> = vec![None; count];
    for t in model.corners.as_chunks::<3>().0 {
        let way = |a: usize, b: usize| [0, 1, 2].map(|k| t[b].at[k] - t[a].at[k]);
        let (u, v) = (way(0, 1), way(0, 2));
        let cross = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        let skin = cross.iter().map(|v| v * v).sum::<f32>().sqrt() / 2.0;
        // Spots all over it, close enough that no slice between its corners is left out.
        let rises = [0, 1, 2].map(|k| t[k].at[1]);
        let rise = rises.iter().copied().fold(f32::MIN, f32::max)
            - rises.iter().copied().fold(f32::MAX, f32::min);
        let n = (rise / tall * SLICES as f32 * 1.5).ceil().max(1.0) as usize;
        let part = skin / ((n + 1) * (n + 2) / 2) as f32;
        for i in 0..=n {
            for j in 0..=n - i {
                let (a, b) = (i as f32 / n as f32, j as f32 / n as f32);
                let at = [0, 1, 2].map(|k| t[0].at[k] + u[k] * a + v[k] * b);
                let up = ((at[1] - low[1]) / tall * count as f32) as usize;
                let up = up.min(count - 1);
                let c = t[0].colour.map(|c| f32::from(c) * part);
                let glows = t[0].glows;
                let floor = |k: usize| low[1] + tall * k as f32 / count as f32;
                let spot = Slice {
                    low: [at[0], floor(up), at[2]],
                    high: [at[0], floor(up + 1), at[2]],
                    skin: part,
                    colour: c,
                    lit: if glows { part } else { 0.0 },
                    light: if glows { c } else { [0.0; 3] },
                };
                match &mut slices[up] {
                    Some(s) => s.join(&spot),
                    none => *none = Some(spot),
                }
            }
        }
    }
    let mut found: Vec<Slice> = vec![];
    for s in slices.into_iter().flatten().filter(|s| s.skin > 0.0) {
        match found.last_mut() {
            Some(last) if last.like(&s) => last.join(&s),
            _ => found.push(s),
        }
    }
    let mut out = Model::default();
    for (n, s) in found.iter().enumerate() {
        block(&mut out, s, n > 0);
    }
    out
}

/// Four walls and a top, and a bottom where one can see it from below.
fn block(out: &mut Model, s: &Slice, hangs: bool) {
    let (l, h) = (s.low, s.high);
    let mut side = |way: [f32; 3], q: [[f32; 3]; 4]| {
        for k in [0, 1, 2, 0, 2, 3] {
            out.corners.push(Corner {
                at: q[k],
                way,
                colour: s.colour(),
                glows: s.glows(),
                paint: 0,
            });
        }
    };
    let [x0, y0, z0] = l;
    let [x1, y1, z1] = h;
    side(
        [0.0, 0.0, 1.0],
        [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]],
    );
    side(
        [0.0, 0.0, -1.0],
        [[x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0]],
    );
    side(
        [1.0, 0.0, 0.0],
        [[x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1]],
    );
    side(
        [-1.0, 0.0, 0.0],
        [[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]],
    );
    side(
        [0.0, 1.0, 0.0],
        [[x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0]],
    );
    if hangs {
        side(
            [0.0, -1.0, 0.0],
            [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]],
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lamp(file: &str) -> Model {
        let made = concat!(env!("CARGO_MANIFEST_DIR"), "/../../atlas/models/made/");
        Model::read(file, &std::fs::read(format!("{made}{file}")).unwrap()).unwrap()
    }

    #[test]
    fn a_street_lamp_keeps_its_size_and_its_light() {
        let whole = lamp("street-lamp.light.glb");
        let few = blocks(&whole, SLICES);
        let count = few.corners.len() / 3;
        assert!(count <= 100, "{count} triangles");
        let ([a, b], [c, d]) = (whole.bounds(), few.bounds());
        for k in 0..3 {
            assert!(
                (a[k] - c[k]).abs() < 0.05 && (b[k] - d[k]).abs() < 0.05,
                "{c:?} {d:?}"
            );
        }
        // It shines at the top, and only there.
        let shines = |up: bool| {
            few.corners
                .iter()
                .filter(|c| c.glows && (c.at[1] > 2.0) == up)
                .count()
        };
        assert!(shines(true) > 0 && shines(false) == 0);
        let least = blocks(&whole, FEW_SLICES);
        assert!(least.corners.len() / 3 <= 40 && least.corners.iter().any(|c| c.glows));
    }
}
