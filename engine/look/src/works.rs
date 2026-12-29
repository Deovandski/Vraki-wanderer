//! How Waterfall's Finger Cake Factory and Tolerideme's 300kg Club are dressed: cogs that turn, trays of cakes, and a scale
//! for whoever wants to come in.

use crate::mesh::{Mesh, Own};
use crate::sights::Stuff;
use crate::textures::{Draw, Layer, Page};
use std::f32::consts::TAU;
use town::Thing;

const SIGN: Layer = Layer::Sight(Stuff::CakeSign);
const TRAYS: Layer = Layer::Sight(Stuff::Trays);
const DIAL: Layer = Layer::Sight(Stuff::Dial);
const IRON: Layer = Layer::Sight(Stuff::Iron);
const HEAVY: Layer = Layer::Sight(Stuff::Heavy);

impl Mesh {
    /// Its axle. The cog itself turns: see [`Mesh::turning_cog`].
    pub(crate) fn cog(&mut self, t: &Thing) {
        let own = Own::of(t);
        let y = (t.high - t.w / 2.0).max(0.0);
        let half = t.w * 0.07;
        let up = [(y - half).max(0.0), y + half];
        self.oblong(&own, [0.0; 2], [half, t.d], up, IRON, 1.0);
    }

    /// A cog of wood on the front of a house, at one moment. The more teeth it has, the slower it turns.
    pub(crate) fn turning_cog(&mut self, t: &Thing, teeth: u8, seconds: f64) {
        /// Teeth that go by in a second.
        const PACE: f64 = 1.4;
        const HUB: f32 = 0.1;
        const ROOT: f32 = 0.84;
        /// Where a tooth begins: a little inside, so that no light comes through.
        const FOOT: f32 = 0.82;
        let own = Own::of(t);
        let r = t.w / 2.0;
        let middle = t.high - r;
        let n = f64::from(teeth);
        // The one with 18 teeth is between the two others: it turns the other way, and its teeth go into their gaps.
        let way = if teeth > 14 { -1.0 } else { 1.0 };
        let gone =
            way * (seconds * PACE / n).rem_euclid(1.0) + if teeth > 14 { 0.9 / n } else { 0.0 };
        let on = |k: f32, far: f32, v: f32| {
            let (s, c) = ((gone as f32 + k / f32::from(teeth)) * TAU).sin_cos();
            let p = own.spot(c * r * far, (middle + s * r * far).max(0.0), v);
            (p, [0.5 + c * far, 0.5 + s * far])
        };
        let (front, back) = (-t.d / 2.0, t.d / 2.0);
        for k in 0..teeth {
            let k = f32::from(k);
            let ring = [
                on(k, HUB, front),
                on(k + 1.0, HUB, front),
                on(k + 1.0, ROOT, front),
                on(k, ROOT, front),
            ];
            // Spokes: every second piece lies deeper, in the shade.
            let shade = if (k as u8).is_multiple_of(2) {
                1.0
            } else {
                0.82
            };
            self.quad(ring, Layer::Boards, shade);
            let (a, b, c, d) = (k + 0.05, k + 0.55, k + 0.45, k + 0.15);
            let tooth = [
                on(a, FOOT, front),
                on(b, FOOT, front),
                on(c, 1.0, front),
                on(d, 1.0, front),
            ];
            self.quad(tooth, Layer::Boards, 0.95);
            for (p, q, shade) in [
                ((a, ROOT), (d, 1.0), 0.6),
                ((d, 1.0), (c, 1.0), 0.75),
                ((c, 1.0), (b, ROOT), 0.6),
                ((b, ROOT), (k + 1.05, ROOT), 0.6),
            ] {
                let side = [
                    on(p.0, p.1, front),
                    on(q.0, q.1, front),
                    on(q.0, q.1, back),
                    on(p.0, p.1, back),
                ];
                self.quad(side, Layer::Boards, shade);
            }
        }
    }

    pub(crate) fn smokestack(&mut self, t: &Thing) {
        const SIDES: usize = 10;
        let (m, r) = ([t.x, t.z], t.w / 2.0);
        self.ring(m, [r, r * 0.72], [0.0, t.high], Layer::Stone, 3.0, SIDES);
        let top = [(t.high - 0.7).max(0.0), t.high];
        self.ring(m, [r * 0.92; 2], top, Layer::Stone, 1.0, SIDES);
        self.ring(
            m,
            [r * 0.92, r * 0.5],
            [t.high; 2],
            Layer::Stone,
            1.0,
            SIDES,
        );
    }

    /// A board over the door.
    pub(crate) fn cake_sign(&mut self, t: &Thing) {
        let own = Own::of(t);
        let half = t.w / 2.0;
        let up = [(t.high - t.w).max(0.0), t.high];
        self.oblong(
            &own,
            [0.0, 0.05],
            [half + 0.15, 0.1],
            [(up[0] - 0.15).max(0.0), up[1] + 0.15],
            Layer::Beam,
            2.0,
        );
        let (a, b) = (own.at(half, -0.1), own.at(-half, -0.1));
        self.wall(a, b, up, SIGN, [1.0, 1.0], 1.0);
    }

    /// A long table that leans toward the street, with eight trays on it: one for every kind.
    pub(crate) fn cakes(&mut self, t: &Thing) {
        let own = Own::of(t);
        let (w, d) = (t.w / 2.0, t.d / 2.0);
        let (low, high) = (t.high * 0.66, t.high);
        for part in 0..2u8 {
            let (u0, u1) = (f32::from(part) * w - w, f32::from(part) * w);
            self.quad(
                [
                    (own.spot(u0, low, -d), [1.0, 1.0]),
                    (own.spot(u1, low, -d), [0.0, 1.0]),
                    (own.spot(u1, high, d), [0.0, 0.0]),
                    (own.spot(u0, high, d), [1.0, 0.0]),
                ],
                TRAYS,
                1.0,
            );
        }
        self.oblong(
            &own,
            [0.0, -d + 0.06],
            [w, 0.06],
            [(low - 0.25).max(0.0), low],
            Layer::Boards,
            1.0,
        );
        self.oblong(
            &own,
            [0.0, d - 0.06],
            [w, 0.06],
            [(low - 0.25).max(0.0), high],
            Layer::Boards,
            1.0,
        );
        for (u, v) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let m = [u * (w - 0.08), v * (d - 0.08)];
            self.oblong(&own, m, [0.08, 0.08], [0.0, low], Layer::Beam, 2.0);
        }
    }

    /// Sacks of flour, in two rows.
    pub(crate) fn sacks(&mut self, t: &Thing) {
        let own = Own::of(t);
        let (cloth, high) = (Layer::Sight(Stuff::Cover), t.high * 0.62);
        for (u, v, low) in [
            (-0.3, -0.2, 0.0),
            (0.05, -0.24, 0.0),
            (0.34, -0.18, 0.0),
            (-0.14, 0.22, 0.0),
            (0.22, 0.24, 0.0),
            (0.02, 0.0, 0.6),
        ] {
            let m = own.at(u * t.w, v * t.d);
            let (r, low) = (t.w * 0.17, low * high);
            let y = |part: f32| low + part * high;
            self.ring(m, [r * 0.85, r], [y(0.0), y(0.35)], cloth, 1.0, 7);
            self.ring(m, [r, r * 0.8], [y(0.35), y(0.8)], cloth, 1.0, 7);
            self.ring(m, [r * 0.8, r * 0.2], [y(0.8), y(0.9)], cloth, 1.0, 7);
            self.ring(m, [r * 0.2, r * 0.42], [y(0.9), y(1.05)], cloth, 1.0, 7);
        }
    }

    pub(crate) fn scale_plate(&mut self, t: &Thing) {
        let own = Own::of(t);
        self.oblong(
            &own,
            [0.0; 2],
            [t.w / 2.0, t.d / 2.0],
            [0.0, t.high],
            IRON,
            1.3,
        );
    }

    /// A post with the dial on top. Its hand is far from where it has to be.
    pub(crate) fn scale_dial(&mut self, t: &Thing) {
        let own = Own::of(t);
        let (r, d) = (t.w / 2.0, t.d / 2.0);
        let foot = (t.high - t.w).max(0.0);
        self.oblong(&own, [0.0; 2], [0.22, d], [0.0, foot], IRON, 1.3);
        let up = [foot.max(0.0), t.high];
        self.oblong(&own, [0.0; 2], [r, d], up, IRON, 1.3);
        let out = -d - 0.02;
        self.wall(own.at(r, out), own.at(-r, out), up, DIAL, [1.0, 1.0], 1.0);
    }

    /// A weight with a handle, higher than the door's lock.
    pub(crate) fn weight(&mut self, t: &Thing) {
        let own = Own::of(t);
        let (w, d, top) = (t.w / 2.0, t.d / 2.0, t.high * 0.7);
        let low = [(-w, -d), (w, -d), (w, d), (-w, d)];
        for k in 0..4 {
            let (a, b) = (low[k], low[(k + 1) % 4]);
            let q = [
                (own.spot(a.0, 0.0, a.1), [1.0, 1.0]),
                (own.spot(b.0, 0.0, b.1), [0.0, 1.0]),
                (own.spot(b.0 * 0.72, top, b.1 * 0.72), [0.0, 0.0]),
                (own.spot(a.0 * 0.72, top, a.1 * 0.72), [1.0, 0.0]),
            ];
            let layer = if k == 0 { HEAVY } else { IRON };
            self.quad(q, layer, [1.0, 0.8, 0.85, 0.75][k]);
        }
        let lid = low.map(|(u, v)| (own.spot(u * 0.72, top, v * 0.72), [u, v]));
        self.quad(lid, IRON, 1.1);
        for side in [-1.0, 1.0] {
            let m = [side * w * 0.4, 0.0];
            self.oblong(&own, m, [0.09, 0.09], [top, t.high], IRON, 1.0);
        }
        let bar = [t.high - 0.18, t.high];
        self.oblong(&own, [0.0; 2], [w * 0.4 + 0.09, 0.09], bar, IRON, 1.0);
    }
}

/// The digits 3, 0 and 0, three texels wide and five high each.
fn three_hundred(p: &mut Page<'_>, left: i32, top: i32, times: i32, rgb: u32) {
    const THREE: [u8; 5] = [0b111, 0b001, 0b111, 0b001, 0b111];
    const NOUGHT: [u8; 5] = [0b111, 0b101, 0b101, 0b101, 0b111];
    for (n, digit) in (0..).zip([THREE, NOUGHT, NOUGHT]) {
        for (y, row) in (0..).zip(digit) {
            for x in 0..3 {
                if row >> (2 - x) & 1 == 1 {
                    let (x, y) = (left + (n * 4 + x) * times, top + y * times);
                    p.block(x, y, x + times - 1, y + times - 1, rgb);
                }
            }
        }
    }
}

/// A finger: a round tip with a nail, and two joints. `long` texels from its foot at the bottom up to its tip.
fn finger(p: &mut Page<'_>, x: i32, foot: i32, long: i32, [cake, dark, nail]: [u32; 3]) {
    let tip = foot - long;
    p.block(x, tip + 1, x + 2, foot, cake);
    p.block(x, tip, x + 1, tip, cake);
    p.block(x + 2, tip + 1, x + 2, foot, dark);
    p.block(x, tip + 1, x + 1, tip + 2, nail);
    p.block(x, tip + long / 2, x + 1, tip + long / 2, dark);
}

pub(crate) fn paint(on: &mut Draw<'_>) {
    on(IRON, &|p| {
        p.each(|x, y| {
            Some(match (x * 7 + y * 13) % 23 {
                0 => 0x5a6988,
                1 | 2 => 0x2f374d,
                _ if y == 0 => 0x6b7a99,
                _ => 0x3a4466,
            })
        });
    });
    on(HEAVY, &|p| {
        p.block(0, 0, 31, 31, 0x3a4466);
        p.block(0, 0, 31, 0, 0x6b7a99);
        p.block(3, 8, 28, 24, 0x2f374d);
        three_hundred(p, 5, 11, 2, 0xf6ecd4);
    });
    // A face with marks from the left over the top to the right. The last ones are red: from there on one may come in.
    on(DIAL, &|p| {
        p.each(|x, y| {
            let (u, v) = (x as f32 - 15.5, y as f32 - 15.5);
            let far = u.hypot(v);
            // 0 at the lower left, 1 at the lower right.
            let turn = (u.atan2(-v) + 2.3) / 4.6;
            Some(if far > 15.6 {
                0x3a4466
            } else if far > 14.0 {
                0xb86f50
            } else if (0.0..=1.0).contains(&turn) && (10.5..13.2).contains(&far) {
                if turn > 0.78 {
                    0xe43b44
                } else if (turn * 18.0).fract() < 0.34 {
                    0x181425
                } else {
                    0xf6ecd4
                }
            } else {
                0xf6ecd4
            })
        });
        three_hundred(p, 10, 21, 1, 0xe43b44);
        // The hand, at not even a third of it.
        for k in 0..9 {
            let x = 15 - k;
            p.block(x, 15 - k / 5, x + 1, 16 - k / 5, 0x181425);
        }
        p.block(14, 14, 17, 17, 0x181425);
    });
    on(SIGN, &|p| {
        p.block(0, 0, 31, 31, 0xf6ecd4);
        for (a, b, c, d) in [
            (0, 0, 31, 1),
            (0, 30, 31, 31),
            (0, 0, 1, 31),
            (30, 0, 31, 31),
        ] {
            p.block(a, b, c, d, 0xb55088);
        }
        for (x, long) in [(5, 11), (10, 15), (15, 17), (20, 15), (25, 10)] {
            finger(p, x, 23, long, [0xe8b796, 0xc28569, 0xf6757a]);
        }
        p.block(3, 24, 28, 26, 0x8b9bb4);
        p.block(6, 27, 25, 27, 0x5a6988);
    });
    // Eight kinds are known by name (City.md): Domar, with Gyut, with Lonllow, with Purplebread, with fishmeal and
    // Tastyleaf, with black honey, with Rakuja and Gyut, and Cadioca. Their colours are this engine's.
    on(TRAYS, &|p| {
        const KINDS: [[u32; 3]; 8] = [
            [0xe4a672, 0xb86f50, 0xf6ecd4],
            [0xead4aa, 0xc28569, 0xffffff],
            [0xfee761, 0xd9a032, 0xf6ecd4],
            [0x9a5fb0, 0x68386c, 0xe8c8f0],
            [0x63c74d, 0x3e8948, 0xc0cbdc],
            [0x4a3038, 0x181425, 0xfeae34],
            [0xe43b44, 0x9e2835, 0xffd9d0],
            [0xf6ecd4, 0xd2bb98, 0xf77622],
        ];
        p.block(0, 0, 31, 31, 0x733e39);
        for (n, kind) in (0..).zip(KINDS) {
            let (x, y) = (n % 4 * 8, n / 4 * 16);
            p.block(x, y + 1, x + 6, y + 14, 0xc0cbdc);
            for k in 0..2 {
                finger(p, x + k * 4, y + 13, 10, kind);
            }
        }
    });
}
