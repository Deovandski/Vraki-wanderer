//! What stands between two spots of a town as a house does: as high as one's head and more, and too thick to look past.

use crate::furniture::HEAD;
use crate::{Solid, Stand, Town, V2, models};

/// Something that covers what is behind it.
#[derive(Debug, Clone, PartialEq)]
pub struct Cover {
    /// Its corners, seen from above, in a round.
    pub corners: Vec<V2>,
    /// How high it is, in metres, without its roof.
    pub high: f32,
}

/// How thick and how high something has to be. A trunk, a stall and a garden wall hide nothing.
const THICK: f32 = 1.5;
const HIGH: f32 = 2.6;

impl Cover {
    fn of(solid: &Solid, high: f32) -> Option<Cover> {
        let corners: Vec<V2> = match *solid {
            Solid::Box {
                at,
                half,
                turn: [s, c],
            } => {
                if half[0].min(half[1]) * 2.0 < THICK {
                    return None;
                }
                let corner = |[x, z]: [f32; 2]| {
                    let [x, z] = [x * half[0], z * half[1]];
                    [at[0] + x * c - z * s, at[1] + x * s + z * c]
                };
                [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]
                    .map(corner)
                    .into()
            }
            Solid::Round { at, r } => {
                if r * 2.0 < THICK {
                    return None;
                }
                let corner = |n: u8| {
                    let (s, c) = (f32::from(n) * std::f32::consts::FRAC_PI_4).sin_cos();
                    [at[0] + c * r, at[1] + s * r]
                };
                (0..8).map(corner).collect()
            }
        };
        (high >= HIGH).then_some(Cover { corners, high })
    }
}

impl Town {
    /// Everything in its streets that covers something.
    pub fn covers(&self) -> Vec<Cover> {
        let mut all = vec![];
        for t in &self.things {
            if t.high < HIGH || t.w.min(t.d) < THICK {
                continue;
            }
            match t.stand {
                Stand::Model(n) => {
                    let model = self.models.get(usize::from(n)).filter(|m| !m.row);
                    let bodies = model.map_or(vec![], |m| models::bodies(t, &m.shape));
                    let stand = bodies.iter().filter(|b| b.up[0] < HEAD);
                    all.extend(stand.filter_map(|b| Cover::of(&b.solid, b.up[1])));
                }
                Stand::Sprite(_) | Stand::Stall(_) | Stand::Furniture(_) | Stand::Fountain => {}
                _ => all.extend(Solid::of(t).and_then(|s| Cover::of(&s, t.high))),
            }
        }
        all
    }
}
