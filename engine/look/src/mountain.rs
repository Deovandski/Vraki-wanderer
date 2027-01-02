//! The mountain that Sundeath lies in, from the outside: its front, the holes in it, and what stands before it.

use crate::{
    Layer, Mesh,
    mesh::Own,
    sights::Stuff,
    textures::{Draw, Page},
};
use std::f32::consts::PI;
use town::{LEAN, SLOPE, Thing, ridge};

const ROCK: Layer = Layer::Sight(Stuff::SandRock);
const MUD: Layer = Layer::Sight(Stuff::Mud);
/// How many metres of rock one repeat of its texture shows.
const BAY: f32 = 17.0;

/// Something between 0 and 1 that belongs to a pair of numbers.
fn own(a: i32, b: i32) -> f32 {
    let n = (a as f32 * 12.989 + b as f32 * 78.233).sin() * 43758.547;
    n - n.floor()
}

impl Mesh {
    /// A piece of its front, in columns and rows that go on in the next piece.
    pub(crate) fn slope(&mut self, t: &Thing, n: i8) {
        const COLUMNS: i32 = 2;
        const ROWS: [f32; 8] = [0.0, 0.05, 0.14, 0.27, 0.43, 0.61, 0.8, 1.0];
        /// How far behind its edge its top reaches, and how much higher than that it is there.
        const TOP: [[f32; 2]; 2] = [[28.0, 0.5], [36.0, -5.0]];
        let me = Own::of(t);
        let first = i32::from(n) * COLUMNS;
        let step = SLOPE / COLUMNS as f32;
        // The front stands `t.d` before its middle.
        let spot = |i: i32, j: usize| {
            let u = (first + i) as f32 * step;
            let y = ROWS[j] * ridge(u);
            // Ribs that run down from the peak, and are widest at the foot.
            let rib = 5.0 * (u / 23.0).sin() + 3.0 * (u / 9.0 + 2.0).sin();
            let rough = rib * (1.0 - ROWS[j]) * ROWS[j] * 2.6 + 4.0 * own(first + i, j as i32);
            let back = LEAN * y - if j == 0 { 0.0 } else { rough };
            let at = me.spot(i as f32 * step - SLOPE / 2.0, y, back.max(-1.4));
            (at, [u / BAY, -(y * 1.12) / BAY], rib)
        };
        for i in 0..COLUMNS {
            for j in 0..ROWS.len() - 1 {
                let q = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)].map(|(i, j)| spot(i, j));
                // The light comes from the left, as on the Atlas's picture.
                let turned = (q[1].2 - q[0].2) / step;
                let shade = 0.9 + 0.35 * turned + 0.12 * own(first + i + 91, j as i32 + 17);
                let q = q.map(|(at, uv, _)| (at, uv));
                self.quad(q, ROCK, shade.clamp(0.6, 1.1));
            }
            // Its top goes on over the steep part of the land behind it, and down into that.
            let behind = |i: i32, [far, up]: [f32; 2]| {
                let u = (first + i) as f32 * step;
                let at = [i as f32 * step - SLOPE / 2.0, ridge(u) + up];
                let back = LEAN * ridge(u) + far;
                (me.spot(at[0], at[1], back), [u / BAY, -back / BAY])
            };
            let edge = |i: i32, k: usize| match k {
                0 => {
                    let (at, uv, _) = spot(i, ROWS.len() - 1);
                    (at, uv)
                }
                _ => behind(i, TOP[k - 1]),
            };
            for k in 0..TOP.len() {
                let q = [(i, k), (i + 1, k), (i + 1, k + 1), (i, k + 1)];
                self.quad(q.map(|(i, k)| edge(i, k)), ROCK, 1.05);
            }
        }
    }

    /// A hole: a spur of rock with a dark way into it, and lamps along that.
    pub(crate) fn hole(&mut self, t: &Thing) {
        const SIDES: usize = 14;
        let me = Own::of(t);
        let (r, high, front) = (t.w / 2.0, t.high, -t.d / 2.0);
        // A point of an arch that is so many times as large as the hole.
        let arch = |k: usize, size: f32, v: f32| {
            let a = PI * k as f32 / SIDES as f32;
            let bump = 1.0 + 0.09 * (k as f32 * 2.3).sin();
            let (u, y) = (
                -a.cos() * r * size * bump,
                a.sin().max(0.0) * high * size * bump,
            );
            me.spot(u, y, v)
        };
        // From the outside in: how large, how far in, how light, and of what.
        let rings = [
            (1.75, t.d, 0.92, ROCK),
            (1.32, front + 2.0, 0.8, ROCK),
            (1.1, front - 0.6, 0.66, ROCK),
            (0.94, front + 0.6, 0.46, ROCK),
            (0.8, front + 5.0, 0.3, ROCK),
            (0.62, front + 12.0, 0.17, ROCK),
            (0.42, front + 15.0, 0.08, ROCK),
        ];
        for (n, pair) in rings.windows(2).enumerate() {
            let ((s0, v0, ..), (s1, v1, shade, layer)) = (pair[0], pair[1]);
            for k in 0..SIDES {
                let uv = |k: usize, v: f32| [k as f32 * 0.35 + n as f32 * 0.37, v];
                let long = (r * (s0 - s1)).hypot(v1 - v0) / BAY * 1.6;
                let q = [
                    (arch(k, s0, v0), uv(k, 0.0)),
                    (arch(k + 1, s0, v0), uv(k + 1, 0.0)),
                    (arch(k + 1, s1, v1), uv(k + 1, long)),
                    (arch(k, s1, v1), uv(k, long)),
                ];
                let turned = 0.12 * (PI * (k as f32 + 0.5) / SIDES as f32).cos();
                self.quad(q, layer, shade * (1.0 + turned));
            }
        }
        // Its floor and its end.
        let last = front + 15.0;
        let floor = [(-0.94, front), (0.94, front), (0.42, last), (-0.42, last)];
        let floor = floor.map(|(u, v)| (me.spot(u * r, 0.06, v), [u, v / BAY]));
        self.quad(floor, ROCK, 0.42);
        let (a, b) = (me.at(-0.46 * r, last), me.at(0.46 * r, last));
        self.wall(a, b, [0.0, 0.46 * high], ROCK, [0.4, 0.4], 0.03);
        // The lamps on both sides of the way, smaller and smaller.
        for (size, v) in [(0.72, 1.5), (0.58, 6.0), (0.44, 10.5)] {
            for hand in [-1.0, 1.0] {
                let m = [hand * size * r, front + v];
                self.oblong(&me, m, [0.12; 2], [0.0, 2.8], Layer::Beam, 1.0);
                self.oblong(&me, m, [0.34; 2], [2.8, 3.7], Layer::LampGlass, 1.0);
            }
        }
    }

    /// What is over the way through the wall, and its two red wings, that stand open.
    pub(crate) fn open_gate(&mut self, t: &Thing) {
        let me = Own::of(t);
        let (w, d) = (t.w / 2.0, t.d / 2.0);
        let low = (t.high - 4.0).max(0.1);
        let beam = [low, t.high + 1.0];
        self.oblong(&me, [0.0, 0.0], [w + 1.0, d + 0.4], beam, Layer::Stone, 4.0);
        let sign = [(t.high - 3.0).max(0.1), t.high];
        self.oblong(
            &me,
            [0.0, -d - 0.6],
            [3.0, 0.3],
            sign,
            Layer::LampGlass,
            3.0,
        );
        // From inside one sees the lower side of it.
        self.lid(&me, [w, d], low, Layer::Stone, 0.5);
        let half = w - 6.0;
        for hand in [-1.0, 1.0] {
            let (a, b) = (
                me.at(hand * half, d),
                me.at(hand * (half - 1.6), d + half * 0.98),
            );
            self.wall(a, b, [0.0, low], Layer::RedDoor, [0.5, 1.0], 0.85);
        }
    }

    pub(crate) fn gate_post(&mut self, t: &Thing) {
        let me = Own::of(t);
        let (w, d) = (t.w / 2.0, t.d / 2.0);
        self.oblong(&me, [0.0; 2], [w, d], [0.0, t.high], Layer::Stone, 4.0);
        let foot = [w + 0.4, d + 0.4];
        self.oblong(&me, [0.0; 2], foot, [0.0, 2.0], Layer::Stone, 2.0);
    }

    /// A long, low wall of the mountain's own stone.
    pub(crate) fn mud_wall(&mut self, t: &Thing) {
        let me = Own::of(t);
        let (w, d) = (t.w / 2.0, t.d / 2.0);
        self.oblong(&me, [0.0; 2], [w, d], [0.0, t.high], Layer::Sandstone, 3.0);
        let cap = [t.high, t.high + 0.9];
        self.oblong(&me, [0.0; 2], [w, d + 0.35], cap, MUD, 3.0);
        self.lid(&me, [w, d + 0.35], cap[1], MUD, 1.0);
    }

    fn lid(&mut self, me: &Own, [w, d]: [f32; 2], y: f32, layer: Layer, shade: f32) {
        let q = [(-w, -d), (w, -d), (w, d), (-w, d)];
        let q = q.map(|(u, v)| (me.spot(u, y, v), [u / 4.0, v / 4.0]));
        self.quad(q, layer, shade);
    }

    /// The house at the end of it: two rows of windows, and a door in the middle.
    pub(crate) fn guardhouse(&mut self, t: &Thing) {
        let me = Own::of(t);
        let (w, d) = (t.w / 2.0, t.d / 2.0);
        self.oblong(&me, [0.0; 2], [w, d], [0.0, t.high], Layer::Sandstone, 3.0);
        let cap = [t.high, t.high + 1.2];
        self.oblong(&me, [0.0; 2], [w + 0.4, d + 0.4], cap, MUD, 3.0);
        self.lid(&me, [w + 0.4, d + 0.4], cap[1], MUD, 1.0);
        let door = [[0.0, -d], [0.0, d]];
        for m in door {
            let up = [0.0, 4.2];
            self.oblong(&me, m, [1.5, 0.12], up, Layer::Boards, 1.4);
        }
        for k in [-2.0, -1.0, 1.0, 2.0f32] {
            for v in [-d, d] {
                let m = [k * w * 0.39, v];
                let up = t.high * 0.62;
                self.oblong(&me, m, [0.95, 0.1], [up, up + 2.2], Layer::Beam, 1.0);
                self.oblong(
                    &me,
                    m,
                    [0.55, 0.18],
                    [up + 0.4, up + 1.8],
                    Layer::LampGlass,
                    1.0,
                );
            }
        }
    }

    /// A beast on a plinth, as the Atlas draws it: four legs, a long neck and a square head. It looks to its front.
    pub(crate) fn mud_beast(&mut self, t: &Thing) {
        let me = Own::of(t);
        let k = t.high / 11.0;
        let mut part = |m: [f32; 2], half: [f32; 2], up: [f32; 2], layer: Layer, bay: f32| {
            let up = up.map(|y| y * k);
            self.oblong(&me, m.map(|v| v * k), half.map(|v| v * k), up, layer, bay);
        };
        part([0.0, 0.0], [2.5, 4.7], [0.0, 1.3], Layer::Sandstone, 2.0);
        part([0.0, 0.0], [2.2, 4.4], [1.3, 1.7], MUD, 2.0);
        for (u, v) in [(-1.15, -2.4), (1.15, -2.4), (-1.15, 2.6), (1.15, 2.6)] {
            part([u, v], [0.52, 0.62], [1.7, 4.2], MUD, 2.0);
        }
        part([0.0, 0.15], [1.65, 3.4], [4.0, 6.7], MUD, 2.6);
        part([0.0, 0.1], [1.2, 2.6], [6.7, 7.1], MUD, 2.6);
        part([0.0, -2.6], [0.85, 0.95], [6.2, 10.0], MUD, 2.2);
        part([0.0, -3.4], [1.1, 1.75], [8.6, 10.7], MUD, 2.0);
        part([0.0, -5.0], [0.75, 0.4], [8.6, 9.7], MUD, 2.0);
        part([0.0, 3.75], [0.28, 0.4], [3.4, 6.3], MUD, 1.5);
        for hand in [-1.0, 1.0] {
            part([hand * 0.75, -2.3], [0.25, 0.3], [10.7, 11.5], MUD, 1.5);
            let eye = Layer::Sight(Stuff::Fost);
            part([hand * 1.12, -4.1], [0.08, 0.3], [9.6, 10.15], eye, 1.0);
            part([hand * 0.6, -5.16], [0.22, 0.08], [9.75, 10.2], eye, 1.0);
        }
    }

    pub(crate) fn cactus(&mut self, t: &Thing) {
        let me = Own::of(t);
        let k = t.high / 3.4;
        let layer = Layer::Sight(Stuff::Cactus);
        self.ring(me.m, [0.34 * k; 2], [0.0, t.high - 0.2], layer, 1.0, 7);
        self.ring(
            me.m,
            [0.34 * k, 0.06],
            [t.high - 0.2, t.high],
            layer,
            0.3,
            7,
        );
        for (hand, low, up) in [(-1.0, 1.2, 1.35), (1.0, 1.7, 1.1)] {
            let (elbow, tip) = (
                me.spot(hand * 0.95 * k, low * k, 0.0),
                me.spot(hand * 0.95 * k, (low + up) * k, 0.0),
            );
            let from = me.spot(0.0, low * k, 0.0);
            self.beam(from, elbow, 0.4 * k, layer);
            self.beam(elbow, tip, 0.42 * k, layer);
        }
    }
}

/// Paints what they are made of.
pub(crate) fn paint(on: &mut Draw<'_>) {
    on(ROCK, &|p| {
        p.each(|x, y| {
            // Layers that the wind has worn, no two of them alike.
            let wave =
                2.6 * (x as f32 / 32.0 * 2.0 * PI).sin() + 1.4 * (x as f32 / 32.0 * 6.0 * PI).sin();
            Some(match (y + wave as i32).rem_euclid(32) {
                0 | 1 | 17 => 0xc98f48,
                2 | 18 | 9 => 0xdca658,
                12 | 25 if x % 11 < 7 => 0xc98f48,
                5..=7 | 21..=23 => 0xf0c97c,
                n if (x * 7 + n * 5) % 43 == 0 => 0xb07a3c,
                _ => 0xe8b96a,
            })
        });
    });
    on(MUD, &|p| {
        p.each(|x, y| {
            Some(if (x * 5 + y * 11) % 37 == 0 {
                0x7c5434
            } else if (x * 3 + y * 7) % 29 < 3 {
                0xa9774c
            } else if y % 16 == 15 {
                0x865c3a
            } else {
                0x9a6e46
            })
        });
    });
    on(Layer::Sight(Stuff::Fost), &|p: &mut Page<'_>| {
        p.block_of(0, 0, 31, 31, 0x4fe0e8, crate::GLOWS);
        p.block_of(5, 5, 14, 14, 0xc8fbff, crate::GLOWS);
    });
    on(Layer::Sight(Stuff::Cactus), &|p| {
        p.each(|x, y| {
            Some(match x % 8 {
                0 => 0x2a6e3c,
                4 if y % 6 == 2 => 0xeaf0b0,
                1 | 2 => 0x63b35a,
                _ => 0x3f8f4a,
            })
        });
    });
}
