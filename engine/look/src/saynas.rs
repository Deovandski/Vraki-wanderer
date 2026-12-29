//! How a Sayna is built, alive and as a figure of mud, after the World Lore's picture: a small desert fox with the spikes
//! of a horned lizard, large black eyes and enormous ears.

use crate::{
    Layer, Mesh,
    animals::swing,
    mesh::Own,
    sights::Stuff,
    textures::{Draw, Page},
};
use town::Thing;

/// "About 25 cm tall, to the ear tips" (Fauna.md).
const TALL: f32 = 0.25;

/// What one is made of. Everything is built one high, and then `size` metres.
struct Make {
    hide: Layer,
    /// Its legs and its tail.
    limbs: Layer,
    face: Layer,
    /// Both sides of an ear.
    ear: [Layer; 2],
    size: f32,
    low: f32,
}

impl Mesh {
    pub(crate) fn sayna(&mut self, own: &Own, step: Option<f32>, male: bool, near: bool) {
        // "Male" has spots in the picture, and "Female" stripes.
        let hide = Layer::Sight(if male { Stuff::Spotted } else { Stuff::Striped });
        let make = Make {
            hide,
            limbs: hide,
            face: Layer::Sight(Stuff::SaynaFace),
            ear: [
                Layer::Sight(Stuff::SaynaEar),
                Layer::Sight(Stuff::SaynaEarBack),
            ],
            size: TALL,
            low: 0.0,
        };
        self.fox(own, &make, step, near);
    }

    /// One of mud on a stone, that sits by a door.
    pub(crate) fn mud_sayna(&mut self, t: &Thing) {
        const FOOT: f32 = 0.5;
        let mud = Layer::Sight(Stuff::Mud);
        let own = Own::of(t);
        let half = [t.w / 2.0, t.d / 2.0];
        self.oblong(&own, [0.0; 2], half, [0.0, FOOT], Layer::Sandstone, 1.2);
        let make = Make {
            hide: mud,
            limbs: mud,
            face: Layer::Sight(Stuff::MudFace),
            ear: [mud, mud],
            size: t.high - FOOT,
            low: FOOT,
        };
        self.fox(&own, &make, None, true);
    }

    fn fox(&mut self, own: &Own, make: &Make, step: Option<f32>, near: bool) {
        let k = make.size;
        let at = |u: f32, y: f32, v: f32| own.spot(u * k, (make.low + y * k).max(0.0), v * k);
        let up = |low: f32, high: f32| [low, high].map(|y| make.low + y * k);
        let bay = 0.5 * k;
        // The body is behind the middle, and the head before it.
        let body = [0.0, 0.17 * k];
        self.oblong(
            own,
            body,
            [0.13 * k, 0.3 * k],
            up(0.24, 0.47),
            make.hide,
            bay,
        );
        let head = [0.0, -0.22 * k];
        self.oblong(
            own,
            head,
            [0.17 * k, 0.16 * k],
            up(0.4, 0.7),
            make.hide,
            bay,
        );
        let nod = 0.02 * swing(step, 0.25);
        if near {
            // Its face, just before the head, so that it shows on that side alone.
            let v = -0.385;
            let (low, high) = (0.4, 0.7);
            let corners = [
                (at(-0.17, high, v), [0.0, 0.0]),
                (at(0.17, high, v), [1.0, 0.0]),
                (at(0.17, low, v), [1.0, 1.0]),
                (at(-0.17, low, v), [0.0, 1.0]),
            ];
            self.quad(corners, make.face, 1.0);
        }
        // An ear is a long leaf, that stands up and out: pink in front, and black behind.
        for side in [-1.0, 1.0] {
            let ear = |out: f32, y: f32, back: f32| at(side * out, y, -0.2 + back);
            for (layer, back, shade) in [(make.ear[0], 0.0, 1.0), (make.ear[1], 0.025, 0.85)] {
                self.quad(
                    [
                        (ear(0.05, 0.68, back), [0.3, 1.0]),
                        (ear(0.17, 0.62, back), [0.8, 1.0]),
                        (ear(0.32, 0.84 + nod, back), [1.0, 0.45]),
                        (ear(0.31, 1.0, back), [0.6, 0.0]),
                    ],
                    layer,
                    shade,
                );
                self.quad(
                    [
                        (ear(0.05, 0.68, back), [0.3, 1.0]),
                        (ear(0.31, 1.0, back), [0.6, 0.0]),
                        (ear(0.18, 0.88, back), [0.25, 0.35]),
                        (ear(0.08, 0.76, back), [0.1, 0.7]),
                    ],
                    layer,
                    shade,
                );
            }
        }
        for (n, (u, v)) in [(-0.09, -0.06), (0.09, -0.06), (-0.09, 0.4), (0.09, 0.4)]
            .into_iter()
            .enumerate()
        {
            let to = 0.09 * swing(step, if n == 0 || n == 3 { 0.0 } else { 0.5 });
            self.beam(at(u, 0.3, v), at(u, 0.0, v - to), 0.08 * k, make.limbs);
        }
        let tail = at(0.06 * swing(step, 0.0), 0.34, 0.74);
        self.beam(at(0.0, 0.42, 0.44), tail, 0.06 * k, make.limbs);
        if near {
            // The spikes along its back.
            for n in 0..5u8 {
                let v = -0.02 + 0.11 * f32::from(n);
                self.quad(
                    [
                        (at(0.0, 0.46, v), [0.0, 0.2]),
                        (at(0.0, 0.46, v + 0.09), [0.2, 0.2]),
                        (at(0.0, 0.52, v + 0.07), [0.2, 0.0]),
                        (at(0.0, 0.52, v + 0.06), [0.0, 0.0]),
                    ],
                    make.limbs,
                    0.8,
                );
            }
        }
    }
}

const SAND: u32 = 0xf2d98f;
const SHADE: u32 = 0xd9b06c;
const BLACK: u32 = 0x24262c;

fn hide(p: &mut Page<'_>, dark: impl Fn(i32, i32) -> bool) {
    p.each(|x, y| {
        Some(if dark(x, y) {
            BLACK
        } else if (x * 7 + y * 11) % 17 == 0 {
            SHADE
        } else {
            SAND
        })
    });
}

/// Paints what they are made of, in the colours of the World Lore's own picture.
pub(crate) fn paint(on: &mut Draw<'_>) {
    on(Layer::Sight(Stuff::Spotted), &|p| {
        hide(p, |x, y| {
            [
                (5, 6, 3),
                (17, 3, 2),
                (26, 10, 3),
                (12, 16, 3),
                (22, 21, 2),
                (4, 25, 2),
                (14, 28, 3),
                (29, 27, 2),
            ]
            .iter()
            .any(|(u, v, r)| (x - u).pow(2) + (y - v).pow(2) <= r * r)
        });
    });
    on(Layer::Sight(Stuff::Striped), &|p| {
        hide(p, |x, y| (x + y / 6) % 8 < 3 && y % 16 < 13);
    });
    on(Layer::Sight(Stuff::SaynaFace), &|p| {
        hide(p, |_, _| false);
        for (x, y) in [(6, 8), (19, 8)] {
            p.block(x, y, x + 6, y + 9, 0x0b0b0e);
            p.block(x + 4, y + 1, x + 5, y + 3, 0xffffff);
        }
        p.block(14, 18, 17, 20, 0x3a2a26);
        p.block(12, 23, 19, 23, 0x8a5f3c);
        p.block(15, 21, 16, 23, 0x8a5f3c);
        p.block(14, 0, 17, 3, BLACK);
    });
    on(Layer::Sight(Stuff::SaynaEar), &|p| {
        p.each(|x, y| {
            let rim = !(6..=25).contains(&x) || y < 9;
            Some(if rim {
                BLACK
            } else if (x + y) % 9 == 0 {
                0xd98383
            } else {
                0xf0a29b
            })
        });
    });
    on(Layer::Sight(Stuff::SaynaEarBack), &|p| {
        p.each(|x, y| {
            Some(if (x * 5 + y * 3) % 13 == 0 {
                0x4a4d55
            } else {
                BLACK
            })
        });
    });
    on(Layer::Sight(Stuff::MudFace), &|p| {
        p.each(|x, y| {
            Some(if (x * 7 + y * 5) % 19 < 3 {
                0x7c5433
            } else {
                0x92653d
            })
        });
        for x in [6, 19] {
            p.block_of(x, 8, x + 6, 16, 0x4fe0e8, crate::GLOWS);
            p.block_of(x + 1, 9, x + 3, 11, 0xc8fbff, crate::GLOWS);
        }
        p.block(14, 19, 17, 21, 0x51341e);
        p.block(12, 24, 19, 24, 0x51341e);
    });
}
