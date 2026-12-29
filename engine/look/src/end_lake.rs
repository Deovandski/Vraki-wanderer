//! How Forway's sewer is built, after the World Lore's two pictures of it: a round pipe in a wall of old concrete, and what
//! runs out. And how Forway's guards look, who stand before it in the first one.

use crate::mesh::{Mesh, Own};
use crate::palette::DARK;
use crate::sights::Stuff;
use crate::textures::{Draw, Layer, Page};
use std::f32::consts::{FRAC_PI_2, TAU};
use town::Thing;

const CONCRETE: Layer = Layer::Sight(Stuff::Concrete);
const SLURRY: Layer = Layer::Sight(Stuff::Slurry);
/// How wide the pipe is, from its middle, inside and out, and how high its middle is.
const INSIDE: f32 = 2.9;
const OUTSIDE: f32 = 3.3;
const MIDDLE: f32 = 3.5;
/// How far it comes out of the wall.
const OUT: f32 = 0.9;
/// How deep the sewage in it is.
const DEEP: f32 = 0.55;

/// The corners of a circle, one after the other, as a side and a height.
fn round(r: f32, sides: u8) -> impl Iterator<Item = [(f32, f32); 2]> {
    let at = move |k: u8| {
        let (s, c) = (f32::from(k) / f32::from(sides) * TAU).sin_cos();
        (c * r, MIDDLE + s * r)
    };
    (0..sides).map(move |k| [at(k), at(k + 1)])
}

impl Mesh {
    pub(crate) fn outfall(&mut self, t: &Thing) {
        const SIDES: u8 = 24;
        const BAY: f32 = 7.0;
        let own = Own::of(t);
        let (w, d) = (t.w / 2.0, t.d / 2.0);
        let on = |(u, y): (f32, f32), v: f32| (own.spot(u, y, v), [u / BAY, -y / BAY]);
        // The front, from the pipe out to its four edges.
        let mut turns: Vec<f32> = (0..=SIDES)
            .map(|k| f32::from(k) / f32::from(SIDES) * TAU)
            .collect();
        for (u, y) in [(w, 0.0), (w, t.high), (-w, 0.0), (-w, t.high)] {
            turns.push((y - MIDDLE).atan2(u).rem_euclid(TAU));
        }
        turns.sort_by(f32::total_cmp);
        let edge = |a: f32| {
            let (s, c) = a.sin_cos();
            let aside = if c.abs() > 1e-4 {
                w / c.abs()
            } else {
                f32::MAX
            };
            let room = if s > 0.0 { t.high - MIDDLE } else { MIDDLE };
            let up = if s.abs() > 1e-4 {
                room / s.abs()
            } else {
                f32::MAX
            };
            let far = aside.min(up);
            (c * far, (MIDDLE + s * far).max(0.0))
        };
        let rim = |a: f32| (a.cos() * OUTSIDE, MIDDLE + a.sin() * OUTSIDE);
        for pair in turns.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let q = [
                on(rim(a), -d),
                on(rim(b), -d),
                on(edge(b), -d),
                on(edge(a), -d),
            ];
            self.quad(q, CONCRETE, 0.92);
        }
        let p = [(w, -d), (w, d), (-w, d), (-w, -d)].map(|(u, v)| own.at(u, v));
        for (k, shade) in [0.75, 0.85, 0.7].into_iter().enumerate() {
            let times = [if k == 1 { t.w } else { t.d } / BAY, t.high / BAY];
            self.wall(p[k], p[k + 1], [0.0, t.high], CONCRETE, times, shade);
        }
        // Its top stands out a little.
        self.oblong(
            &own,
            [0.0; 2],
            [w + 0.3, d + 0.3],
            [t.high, t.high + 0.6],
            CONCRETE,
            BAY,
        );
        // The pipe: its mouth, its outside, and its inside, that gets darker.
        let mouth = -d - OUT;
        for (inner, outer) in round(INSIDE, SIDES).zip(round(OUTSIDE, SIDES)) {
            let q = [
                on(inner[0], mouth),
                on(inner[1], mouth),
                on(outer[1], mouth),
                on(outer[0], mouth),
            ];
            self.quad(q, CONCRETE, 1.1);
            let tube = |[a, b]: [(f32, f32); 2], v0: f32, v1: f32| {
                [
                    (own.spot(a.0, a.1, v0), [0.0, 0.0]),
                    (own.spot(b.0, b.1, v0), [0.3, 0.0]),
                    (own.spot(b.0, b.1, v1), [0.3, 0.6]),
                    (own.spot(a.0, a.1, v1), [0.0, 0.6]),
                ]
            };
            let light = 0.72 + 0.28 * ((outer[0].1 - MIDDLE) / OUTSIDE);
            self.quad(tube(outer, mouth, -d), CONCRETE, light);
            for (n, shade) in [0.52, 0.34, 0.2, 0.1].into_iter().enumerate() {
                let v = |n: usize| mouth + (d - 0.1 - mouth) * n as f32 / 4.0;
                self.quad(tube(inner, v(n), v(n + 1)), CONCRETE, shade);
            }
            let (end, m) = (d - 0.1, (0.0, MIDDLE));
            let q = [on(inner[0], end), on(inner[1], end), on(m, end), on(m, end)];
            self.quad(q, CONCRETE, 0.05);
        }
        // A smaller one that hardly runs any more, and what it left on the wall.
        let small = (-w * 0.68, t.high * 0.76);
        for k in 0..8u8 {
            let at = |k: u8, r: f32| {
                let (s, c) = (f32::from(k) / 8.0 * TAU).sin_cos();
                (small.0 + c * r, small.1 + s * r)
            };
            let q = |r0: f32, r1: f32, v: f32| {
                [
                    on(at(k, r0), v),
                    on(at(k + 1, r0), v),
                    on(at(k + 1, r1), v),
                    on(at(k, r1), v),
                ]
            };
            self.quad(q(0.5, 0.72, -d - 0.05), CONCRETE, 1.1);
            self.quad(q(0.02, 0.5, -d - 0.04), CONCRETE, 0.08);
        }
        let drip = |u: f32, y: f32| on((small.0 + u, y), -d - 0.03);
        let q = [
            drip(-0.14, (small.1 - 4.6).max(0.0)),
            drip(0.12, (small.1 - 4.6).max(0.0)),
            drip(0.36, small.1),
            drip(-0.36, small.1),
        ];
        self.quad(q, CONCRETE, 0.5);
    }

    /// What runs out of it, at one moment: through the pipe, over its edge and down.
    pub(crate) fn slurry(&mut self, t: &Thing, seconds: f64) {
        /// Metres a second.
        const FAST: f64 = 2.6;
        const STEPS: u8 = 5;
        let own = Own::of(t);
        let half = (INSIDE * INSIDE - (INSIDE - DEEP) * (INSIDE - DEEP)).sqrt();
        let gone = (seconds * FAST / 4.0).rem_euclid(1.0) as f32;
        let (back, lip) = (t.d / 2.0 - 0.2, -t.d / 2.0 - OUT);
        let low = MIDDLE - INSIDE + DEEP;
        // Each with how far it is from the wall's middle, how high, how wide, and how far the sewage has come.
        let mut line = vec![(back, low, half, 0.0)];
        for k in 0..=STEPS {
            let part = f32::from(k) / f32::from(STEPS);
            let a = part * FRAC_PI_2;
            let (v, y) = (lip - 1.9 * a.sin(), low * a.cos() + 0.06);
            line.push((v, y, half * (1.0 + 0.25 * part), back - lip + 2.4 * part));
        }
        for (n, pair) in line.windows(2).enumerate() {
            let [(v0, y0, w0, s0), (v1, y1, w1, s1)] = [pair[0], pair[1]];
            let at =
                |u: f32, y: f32, v: f32, s: f32| (own.spot(u, y, v), [u / 3.0, s / 4.0 - gone]);
            let q = [
                at(-w0, y0, v0, s0),
                at(w0, y0, v0, s0),
                at(w1, y1, v1, s1),
                at(-w1, y1, v1, s1),
            ];
            self.quad(q, SLURRY, if n == 0 { 0.6 } else { 1.0 });
        }
    }

    /// It leans over the water in front of it.
    pub(crate) fn rod(&mut self, t: &Thing) {
        let own = Own::of(t);
        let tip = own.spot(0.0, t.high, -2.0);
        self.beam(own.spot(0.0, 0.0, 0.2), tip, 0.06, Layer::Beam);
        self.beam(tip, own.spot(0.0, 0.02, -4.6), 0.02, Layer::Cloth);
    }
}

/// One of Forway's guards: shiny armour, a face of metal, an orange cape and a crossbow.
pub(crate) fn guard(p: &mut Page<'_>, step: bool, back: bool) {
    const STEEL: u32 = 0xc0cbdc;
    const SHINE: u32 = 0xffffff;
    const EDGE: u32 = 0x6f7a92;
    const CAPE: u32 = 0xf07a22;
    const FOLD: u32 = 0xc2571a;
    const STOCK: u32 = 0x733e39;
    let (left, right) = if step { (31, 28) } else { (28, 31) };
    for (x, down) in [(12, left), (17, right)] {
        p.block(x, 20, x + 2, down, STEEL);
        p.block(x + 2, 20, x + 2, down, EDGE);
        p.block(x, 25, x + 2, 25, EDGE);
    }
    p.block(11, 9, 20, 20, STEEL);
    p.block(9, 10, 10, 19, STEEL);
    p.block(21, 10, 22, 19, STEEL);
    p.block(13, 1, 18, 8, STEEL);
    p.block(13, 0, 18, 0, EDGE);
    if back {
        p.block(10, 8, 21, 26, CAPE);
        for x in [12, 15, 19] {
            p.block(x, 10, x, 26, FOLD);
        }
        p.block(11, 8, 20, 9, FOLD);
        return;
    }
    // The face: two slits, and the grille under them.
    p.block(14, 4, 14, 4, DARK);
    p.block(17, 4, 17, 4, DARK);
    p.block(15, 1, 15, 8, SHINE);
    p.block(13, 6, 18, 6, EDGE);
    // The breast plate and the belt.
    p.block(12, 11, 13, 14, SHINE);
    p.block(15, 11, 15, 17, EDGE);
    p.block(11, 18, 20, 18, 0x3a3230);
    p.block(9, 14, 10, 14, EDGE);
    p.block(21, 14, 22, 14, EDGE);
    // The cape goes around the neck and hangs over one shoulder.
    p.block(11, 8, 21, 10, CAPE);
    p.block(12, 10, 20, 10, FOLD);
    p.block(20, 10, 23, 25, CAPE);
    p.block(21, 12, 21, 25, FOLD);
    // The crossbow, held upright.
    p.block(8, 5, 8, 21, STOCK);
    p.block(5, 6, 11, 6, STOCK);
    p.block(4, 7, 5, 8, STOCK);
    p.block(11, 7, 12, 8, STOCK);
    p.block(5, 9, 11, 9, 0xe8e0cf);
    p.block(8, 17, 9, 18, STEEL);
}

pub(crate) fn paint(on: &mut Draw<'_>) {
    on(CONCRETE, &|p| {
        p.each(|x, y| {
            // Two cracks, each as crooked as it likes.
            let crack = |x0: i32, y0: i32, long: i32| {
                let k = x - x0;
                (0..long).contains(&k) && y == y0 + (k * 7 % 5) / 2 + k / 3
            };
            Some(if crack(3, 6, 14) || crack(19, 17, 11) {
                0x5f564a
            } else {
                match (x * 11 + y * 7 + x * y).rem_euclid(37) {
                    0..=3 => 0x85796a,
                    4..=6 => 0xb0a48e,
                    7 => 0x8a7a55,
                    _ => 0x9c907c,
                }
            })
        });
    });
    on(SLURRY, &|p| {
        p.each(|x, y| {
            let along = (y + x * 5).rem_euclid(32);
            Some(match ((x * 7 + x / 3).rem_euclid(9), along) {
                (0 | 1, 0..=17) => 0xd08a3c,
                (2..=4, 9..=26) => 0x9a5c26,
                (5, 0..=10) => 0x7a4a20,
                _ => 0xb4702c,
            })
        });
    });
}
