//! How Lonida Stadium and Sundeath's Trial Center are built, and the people in their seats.

use crate::Watching;
use crate::mesh::{Mesh, Own};
use crate::sights::Stuff;
use crate::textures::{Draw, Layer};
use town::{ARENA_NARROW as NARROW, ARENA_ROWS as ROWS, Guest, Thing};

const ARCHES: Layer = Layer::Sight(Stuff::Arches);

impl Mesh {
    pub(crate) fn seats(&mut self, t: &Thing) {
        let own = Own::of(t);
        let at = |side: f32, part: f32| {
            let half = t.w / 2.0 * (NARROW + (1.0 - NARROW) * part);
            own.at(side * half, (part - 0.5) * t.d)
        };
        for k in 0..ROWS {
            let (from, to) = (
                f32::from(k) / f32::from(ROWS),
                f32::from(k + 1) / f32::from(ROWS),
            );
            let up = [t.high * from, t.high * to];
            let wide = t.w * (NARROW + (1.0 - NARROW) * from) / 4.0;
            let (a, b) = (at(-1.0, from), at(1.0, from));
            // Every other row is darker, so that one can count them.
            let shade = if k % 2 == 0 { 0.72 } else { 0.92 };
            self.wall(a, b, up, Layer::Sandstone, [wide, 0.5], shade);
            let top = [(-1.0, from), (1.0, from), (1.0, to), (-1.0, to)].map(|(side, part)| {
                let p = at(side, part);
                ([p[0], up[1], p[1]], [side * wide / 2.0, part * 4.0])
            });
            self.quad(top, Layer::Sandstone, 1.0);
            for side in [-1.0, 1.0] {
                let (a, b) = (at(side, from), at(side, to));
                self.wall(a, b, [0.0, up[1]], Layer::Sandstone, [1.0, 1.0], 0.7);
            }
        }
        let (a, b) = (at(1.0, 1.0), at(-1.0, 1.0));
        self.wall(a, b, [0.0, t.high], Layer::Sandstone, [3.0, 2.0], 0.85);
    }

    /// Two rows of arches, one above the other.
    pub(crate) fn arcade(&mut self, t: &Thing) {
        const BAY: f32 = 4.4;
        const BAND: f32 = 0.7;
        let own = Own::of(t);
        let half = [t.w / 2.0, t.d / 2.0];
        let times = [(t.w / BAY).round().max(1.0), 2.0];
        let p = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .map(|(u, v)| own.at(u * half[0], v * half[1]));
        let top = (t.high - BAND).max(0.0);
        self.wall(p[0], p[1], [0.0, top], ARCHES, times, 1.0);
        self.wall(p[2], p[3], [0.0, top], ARCHES, times, 0.85);
        for (a, b) in [(p[1], p[2]), (p[3], p[0])] {
            self.wall(a, b, [0.0, top], Layer::Sandstone, [1.0, 5.0], 0.8);
        }
        let wide = [half[0] + 0.15, half[1] + 0.25];
        self.oblong(&own, [0.0; 2], wide, [top, t.high], Layer::Sandstone, 2.0);
    }

    /// Its pole begins in the wall, so only its upper part is there.
    pub(crate) fn flag(&mut self, t: &Thing, n: u8) {
        const LONG: f32 = 3.6;
        let own = Own::of(t);
        let foot = (t.high - 7.5).max(0.0);
        self.beam(
            own.spot(0.0, foot, 0.0),
            own.spot(0.0, t.high, 0.0),
            0.16,
            Layer::Beam,
        );
        // Three pieces, each with a wave of its own, and narrower than the one before.
        let edge = |k: u8| {
            let on = f32::from(k) / 3.0;
            let v = (on * 5.0).sin() * 0.35;
            let (high, low) = (t.high - 0.2 - on * 0.9, t.high - 2.5 + on * 0.7);
            [low.max(0.0), high.max(0.0)].map(|y| own.spot(on * LONG, y, v))
        };
        for k in 0..3 {
            let ([a, d], [b, c]) = (edge(k), edge(k + 1));
            let q = [
                (a, [0.2, 0.8]),
                (b, [0.8, 0.8]),
                (c, [0.8, 0.2]),
                (d, [0.2, 0.2]),
            ];
            self.quad(q, Layer::Quarter(n), [1.0, 0.82, 0.95][usize::from(k)]);
        }
    }

    /// Boards on a frame, with two steps before it.
    pub(crate) fn stage(&mut self, t: &Thing) {
        let own = Own::of(t);
        let half = [t.w / 2.0, t.d / 2.0];
        self.oblong(&own, [0.0; 2], half, [0.0, t.high], Layer::Boards, 3.0);
        let step = [1.4, 0.35];
        for (n, high) in [0.66, 0.33].into_iter().enumerate() {
            let m = [0.0, -half[1] - 0.35 - 0.7 * n as f32];
            self.oblong(&own, m, step, [0.0, t.high * high], Layer::Boards, 3.0);
        }
    }

    /// Whoever sits in the rows, or stands on the stage.
    pub fn watching(&mut self, guests: &[Guest], see: &Watching<'_>) {
        const NEAR: f32 = 1.2;
        /// How much of somebody who sits is above their seat.
        const OUT: f32 = 0.68;
        for g in guests {
            let p = g.person;
            let part = if g.sits { OUT } else { 1.0 };
            let high = p.build.high;
            if self.somebody(&p, g.up - (1.0 - part) * high, see) {
                continue;
            }
            let eye = see.camera.eye;
            let to = [p.at[0] - eye[0], p.at[1] - eye[2]];
            if to[0].hypot(to[1]) < NEAR {
                continue;
            }
            let back = to[0] * p.way[0] + to[1] * p.way[1] > 0.0;
            let first = self.corners.len();
            let layer = Layer::Person(p.look, p.step, back);
            self.hang(p.at, g.up, [high, high * part], layer);
            for c in &mut self.corners[first..] {
                c.uv[1] *= part;
            }
        }
    }
}

pub(crate) fn paint(on: &mut Draw<'_>) {
    on(ARCHES, &|p| {
        p.each(|x, y| {
            let (u, v) = (x as f32 - 15.5, y as f32 - 14.0);
            let inside = |half: f32| u.abs() < half && (v > 0.0 || u.hypot(v) < half);
            Some(if y < 3 {
                if y == 2 { 0xa87f50 } else { 0xf6d79a }
            } else if inside(8.0) {
                // The hall behind it.
                if v > 12.0 { 0x5a4030 } else { 0x2e2230 }
            } else if inside(10.0) {
                if (x + y) % 5 == 0 { 0xc79a6b } else { 0xf6d79a }
            } else if y % 8 == 0 || (x + (y / 8 % 2) * 8) % 16 == 0 {
                0xc79a6b
            } else {
                0xe4c078
            })
        });
    });
}
