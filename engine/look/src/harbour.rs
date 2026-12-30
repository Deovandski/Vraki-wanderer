//! How Sanbi's harbour and its factories are built: ships, rowboats, timber, greenhouses full of fish, vats, ice and nari
//! bombs.

use crate::mesh::{Mesh, Own};
use crate::sights::Stuff;
use crate::textures::{Draw, Layer};
use town::Thing;

const GLASS: Layer = Layer::Sight(Stuff::Glass);
const FISH: Layer = Layer::Sight(Stuff::DryFish);
const BASKET: Layer = Layer::Sight(Stuff::Basket);
const BOMBS: Layer = Layer::Sight(Stuff::NariBombs);
const ICE: Layer = Layer::Sight(Stuff::Ice);
const IRON: Layer = Layer::Sight(Stuff::Iron);

/// A hull: half as wide and half as long as it is, how high its keel lies, and its rail amidships.
struct Hull {
    half: f32,
    long: f32,
    keel: f32,
    rail: f32,
}

impl Hull {
    /// Its side at a part of its length, from -1 at the bow to 1 at the stern: from the keel up, how far out and how high.
    fn side(&self, t: f32) -> [(f32, f32); 4] {
        let wide = if t < -0.1 {
            (1.0 - ((-t - 0.1) / 0.9).powi(2)).max(0.0).sqrt()
        } else {
            1.0 - 0.32 * ((t + 0.1) / 1.1).powi(2)
        };
        let high = self.rail - self.keel;
        // The keel rises toward the bow, and the rail toward both ends.
        let low = self.keel + high * 0.35 * (-t - 0.55).max(0.0) / 0.45;
        let top = self.rail + high * 0.2 * t * t;
        let y = |part: f32| low + (top - low) * part;
        let w = self.half * wide;
        [
            (w * 0.12, y(0.0)),
            (w * 0.72, y(0.24)),
            (w * 0.96, y(0.6)),
            (w, y(1.0)),
        ]
    }
}

impl Mesh {
    /// Planks on a hull, between two of its lines and two parts of its length.
    fn planks(&mut self, own: &Own, h: &Hull, lines: [usize; 2], [from, to]: [f32; 2]) {
        const STEPS: u8 = 10;
        let at = |k: u8| from + (to - from) * f32::from(k) / f32::from(STEPS);
        for k in 0..STEPS {
            let (a, b) = (at(k), at(k + 1));
            let (one, other) = (h.side(a), h.side(b));
            for n in lines[0]..lines[1] {
                for side in [-1.0, 1.0] {
                    let p = |s: [(f32, f32); 4], n: usize, t: f32| {
                        let high = (h.rail - h.keel) * 0.4;
                        let uv = [t * h.long / 2.0, -s[n].1 / high.max(0.5)];
                        (own.spot(side * s[n].0, s[n].1.max(0.0), t * h.long), uv)
                    };
                    let shade = [0.66, 0.84, 1.0][n] * if side < 0.0 { 1.0 } else { 0.86 };
                    self.quad(
                        [
                            p(one, n, a),
                            p(other, n, b),
                            p(other, n + 1, b),
                            p(one, n + 1, a),
                        ],
                        Layer::Boards,
                        shade,
                    );
                }
            }
        }
    }

    /// The flat end of a hull.
    fn transom(&mut self, own: &Own, h: &Hull, lines: [usize; 2]) {
        let s = h.side(1.0);
        for n in lines[0]..lines[1] {
            let p = |side: f32, n: usize| {
                let (u, y) = s[n];
                (own.spot(side * u, y.max(0.0), h.long), [side * u / 2.0, -y])
            };
            let q = [p(-1.0, n), p(1.0, n), p(1.0, n + 1), p(-1.0, n + 1)];
            self.quad(q, Layer::Boards, 0.75);
        }
    }

    /// A deck, or the boards one sees inside a boat, at one height.
    fn deck(&mut self, own: &Own, h: &Hull, y: f32, inside: f32) {
        const STEPS: u8 = 10;
        let at = |k: u8| -0.98 + 1.98 * f32::from(k) / f32::from(STEPS);
        for k in 0..STEPS {
            let (a, b) = (at(k), at(k + 1));
            let p = |t: f32, side: f32| {
                let u = h.side(t)[2].0 * inside * side;
                (own.spot(u, y, t * h.long), [u / 2.0, t * h.long / 2.0])
            };
            let q = [p(a, -1.0), p(a, 1.0), p(b, 1.0), p(b, -1.0)];
            self.quad(q, Layer::Boards, 1.1);
        }
    }

    /// A ship that is being built: its bow looks at the land, its planks are half way up, and its ribs still show.
    pub(crate) fn stocks(&mut self, t: &Thing) {
        const RIBS: u8 = 15;
        let own = Own::of(t);
        let h = Hull {
            half: t.w * 0.44,
            long: t.d / 2.0,
            keel: 1.1,
            rail: t.high * 0.82,
        };
        for k in 0..6u8 {
            let v = (f32::from(k) / 5.0 * 1.6 - 0.74) * h.long;
            let foot = [1.3, 0.4];
            self.oblong(&own, [0.0, v], foot, [0.0, h.keel], Layer::Beam, 1.0);
        }
        self.planks(&own, &h, [0, 2], [-1.0, 1.0]);
        self.planks(&own, &h, [2, 3], [0.35, 1.0]);
        self.transom(&own, &h, [0, 3]);
        let ribs = (0..RIBS).map(|k| -0.94 + 1.9 * f32::from(k) / f32::from(RIBS - 1));
        for at in ribs {
            let s = h.side(at);
            for side in [-1.0, 1.0] {
                let p = |n: usize| own.spot(side * s[n].0 * 0.97, s[n].1, at * h.long);
                self.beam(p(1), p(2), 0.24, Layer::Beam);
                self.beam(p(2), p(3), 0.24, Layer::Beam);
            }
        }
        // The stem, and one long timber where the rail will be.
        let stem = |y: f32, v: f32| own.spot(0.0, y, v * h.long);
        let bow = h.side(-1.0);
        self.beam(stem(bow[0].1, -1.0), stem(t.high, -1.05), 0.4, Layer::Beam);
        self.beam(stem(h.keel, 1.0), stem(h.keel, -0.55), 0.4, Layer::Beam);
        self.beam(stem(h.keel, -0.55), stem(bow[0].1, -1.0), 0.4, Layer::Beam);
        // Props, so that it doesn't fall over.
        for at in [-0.5, -0.05, 0.4, 0.82] {
            let s = h.side(at)[2];
            for side in [-1.0, 1.0] {
                let foot = own.spot(side * (s.0 + 1.5), 0.0, at * h.long);
                let head = own.spot(side * s.0, s.1, at * h.long);
                self.beam(foot, head, 0.2, Layer::Boards);
            }
        }
    }

    /// A ship at the quay, with its sails furled.
    pub(crate) fn ship(&mut self, t: &Thing) {
        let own = Own::of(t);
        let h = Hull {
            half: t.w / 2.0,
            long: t.d / 2.0,
            keel: 0.0,
            rail: 3.4,
        };
        self.planks(&own, &h, [1, 3], [-1.0, 1.0]);
        self.transom(&own, &h, [1, 3]);
        self.deck(&own, &h, 2.3, 0.98);
        // A house at the stern.
        let up = [2.3, 4.7];
        let cabin = [t.w * 0.29, 2.6];
        self.oblong(&own, [0.0, h.long * 0.72], cabin, up, Layer::Stripes, 2.4);
        let lid = [cabin[0] + 0.2, cabin[1] + 0.2];
        self.oblong(
            &own,
            [0.0, h.long * 0.72],
            lid,
            [4.7, 4.9],
            Layer::Boards,
            2.0,
        );
        for (at, part) in [(-0.38, 1.0), (0.26, 0.84)] {
            let (v, top) = (at * h.long, t.high * part);
            let mast = |y: f32| own.spot(0.0, y, v);
            self.beam(mast(2.3), mast(top), 0.42, Layer::Beam);
            for (y, half) in [(0.5, 4.4), (0.78, 3.2)] {
                let y = top * y;
                let yard = |u: f32, y: f32| own.spot(u, y, v - 0.35);
                self.beam(yard(-half, y), yard(half, y), 0.22, Layer::Beam);
                self.beam(
                    yard(-half * 0.9, y + 0.3),
                    yard(half * 0.9, y + 0.3),
                    0.62,
                    Layer::Cloth,
                );
            }
            let s = h.side(at)[3];
            for side in [-1.0, 1.0] {
                for back in [0.4, 2.0] {
                    let foot = own.spot(side * s.0, s.1, v + back);
                    self.beam(foot, mast(top * 0.9), 0.07, Layer::Cloth);
                }
            }
        }
        // The bowsprit.
        let bow = h.side(-1.0)[3].1;
        let (from, to) = (
            own.spot(0.0, bow - 0.4, -h.long * 0.86),
            own.spot(0.0, bow + 1.7, -h.long - 3.0),
        );
        self.beam(from, to, 0.3, Layer::Beam);
    }

    /// An open boat with two benches, and its oars in it.
    pub(crate) fn rowboat(&mut self, t: &Thing) {
        let own = Own::of(t);
        let h = Hull {
            half: t.w / 2.0,
            long: t.d / 2.0,
            keel: 0.0,
            rail: t.high * 0.8,
        };
        self.planks(&own, &h, [0, 3], [-1.0, 1.0]);
        self.transom(&own, &h, [0, 3]);
        self.deck(&own, &h, t.high * 0.26, 0.9);
        for v in [-0.2, 0.42] {
            let half = h.side(v)[2].0;
            let up = [t.high * 0.5, t.high * 0.58];
            self.oblong(
                &own,
                [0.0, v * h.long],
                [half, 0.14],
                up,
                Layer::Boards,
                1.0,
            );
        }
        for side in [-1.0, 1.0] {
            let oar = |v: f32| own.spot(side * t.w * 0.2, t.high * 0.68, v * h.long);
            self.beam(oar(-0.6), oar(0.8), 0.08, Layer::Beam);
        }
    }

    /// A post that has stood in the water for long, with a rope around it.
    pub(crate) fn mooring(&mut self, t: &Thing) {
        let (m, r) = ([t.x, t.z], t.w / 2.0);
        let y = |part: f32| t.high * part;
        self.ring(m, [r, r * 0.9], [0.0, y(1.0)], Layer::OldBark, 0.5, 6);
        self.ring(m, [r * 0.9, 0.02], [y(1.0); 2], Layer::Boards, 0.5, 6);
        self.ring(
            m,
            [r * 1.25; 2],
            [y(0.62), y(0.74)],
            Layer::Sight(Stuff::Straw),
            0.5,
            6,
        );
    }

    /// Trunks in a heap, one row on the other.
    pub(crate) fn timber(&mut self, t: &Thing) {
        self.trunks(t, Layer::OldBark, Layer::Boards);
    }

    /// The same of one kind of bark, with another picture for their ends.
    pub(crate) fn trunks(&mut self, t: &Thing, bark: Layer, cut: Layer) {
        let own = Own::of(t);
        let r = t.w / 8.0;
        let step = r * 1.74;
        for row in 0..3u8 {
            let count = 4 - row;
            for k in 0..count {
                let u = (f32::from(k) - f32::from(count - 1) / 2.0) * r * 2.0;
                let y = r + f32::from(row) * step;
                // No two of them are of one length.
                let end = t.d / 2.0 * (1.0 - 0.05 * f32::from((k * 3 + row * 2) % 4));
                self.beam(own.spot(u, y, -end), own.spot(u, y, end), r * 1.9, bark);
                for (side, v) in [(-1.0, -end), (1.0, end)] {
                    let p = |a: f32, b: f32| {
                        let at = own.spot(u + a * r * 0.95, y + b * r * 0.95, v + side * 0.02);
                        (
                            [at[0], at[1].max(0.0), at[2]],
                            [a * 0.5 + 0.5, b * 0.5 + 0.5],
                        )
                    };
                    let q = [p(-1.0, -1.0), p(1.0, -1.0), p(1.0, 1.0), p(-1.0, 1.0)];
                    self.quad(q, cut, 1.15);
                }
            }
        }
    }

    /// A house of glass, with fish on lines from one end to the other.
    pub(crate) fn greenhouse(&mut self, t: &Thing) {
        const EAVES: f32 = 0.62;
        let own = Own::of(t);
        let (w, d) = (t.w / 2.0, t.d / 2.0);
        let low = t.high * EAVES;
        let bays = (t.d / 2.6).round().max(1.0);
        let rows = (t.d / 1.7) as u8;
        for k in 1..rows {
            let v = -d + t.d * f32::from(k) / f32::from(rows);
            for up in [[low * 0.1, low * 0.54], [low * 0.56, low]] {
                let (a, b) = (own.at(w * 0.86, v), own.at(-w * 0.86, v));
                self.wall(a, b, up, FISH, [(t.w / 2.4).round(), 1.0], 1.0);
            }
        }
        for side in [-1.0, 1.0] {
            let shade = if side < 0.0 { 1.0 } else { 0.9 };
            let (a, b) = (own.at(side * w, -d), own.at(side * w, d));
            self.wall(a, b, [0.0, low], GLASS, [bays, 1.0], shade);
            self.quad(
                [
                    (own.spot(side * w, low, -d), [0.0, 1.0]),
                    (own.spot(side * w, low, d), [bays, 1.0]),
                    (own.spot(0.0, t.high, d), [bays, 0.0]),
                    (own.spot(0.0, t.high, -d), [0.0, 0.0]),
                ],
                GLASS,
                1.1,
            );
            let end = side * d;
            let (a, b) = (own.at(w, end), own.at(-w, end));
            self.wall(a, b, [0.0, low], GLASS, [2.0, 1.0], shade);
            self.quad(
                [
                    (own.spot(w, low, end), [1.0, 1.0]),
                    (own.spot(-w, low, end), [0.0, 1.0]),
                    (own.spot(0.0, t.high, end), [0.5, 0.0]),
                    (own.spot(0.0, t.high, end), [0.5, 0.0]),
                ],
                GLASS,
                shade,
            );
        }
        // The door, and a sill all around.
        let door = [w * 0.26, 0.06];
        self.oblong(
            &own,
            [0.0, -d - 0.04],
            door,
            [0.0, low * 0.82],
            Layer::Boards,
            1.0,
        );
        for side in [-1.0, 1.0] {
            let sill = [0.0, 0.25];
            self.oblong(&own, [side * w, 0.0], [0.1, d], sill, Layer::Stone, 1.0);
            self.oblong(&own, [0.0, side * d], [w, 0.1], sill, Layer::Stone, 1.0);
        }
    }

    /// Baskets full of fish.
    pub(crate) fn baskets(&mut self, t: &Thing) {
        let own = Own::of(t);
        for (u, v, part) in [
            (-0.34, -0.2, 1.0),
            (0.0, -0.24, 0.9),
            (0.34, -0.16, 1.0),
            (-0.17, 0.26, 0.95),
            (0.2, 0.28, 1.0),
        ] {
            let (m, r, high) = (own.at(u * t.w, v * t.d), t.w * 0.15, t.high * part);
            self.ring(m, [r * 0.8, r], [0.0, high], BASKET, 1.0, 8);
            self.ring(m, [r, 0.02], [high * 0.92; 2], Layer::Fish, 0.4, 8);
        }
    }

    /// A round vat of staves, with hoops, a lid and a tap.
    pub(crate) fn vat(&mut self, t: &Thing) {
        const SIDES: usize = 12;
        let (own, m, r) = (Own::of(t), [t.x, t.z], t.w / 2.0);
        let y = |part: f32| t.high * part;
        self.ring(
            m,
            [r, r * 0.92],
            [0.0, y(0.88)],
            Layer::Boards,
            6.0 / SIDES as f32,
            SIDES,
        );
        for part in [0.1, 0.45, 0.8] {
            let r = r * (1.0 - 0.09 * part) + 0.05;
            self.ring(m, [r; 2], [y(part), y(part + 0.05)], IRON, 0.5, SIDES);
        }
        let lid = Layer::Boards;
        self.ring(m, [r * 0.96, r * 0.2], [y(0.88), y(1.0)], lid, 0.5, SIDES);
        self.ring(m, [r * 0.2, 0.02], [y(1.0); 2], IRON, 0.5, SIDES);
        let tap = [y(0.16), y(0.2)];
        self.oblong(&own, [0.0, -r - 0.2], [0.09, 0.3], tap, IRON, 1.0);
    }

    /// A block of ice that somebody has just made.
    pub(crate) fn ice(&mut self, t: &Thing) {
        let own = Own::of(t);
        let (w, d) = (t.w / 2.0, t.d / 2.0);
        for (u, v, wide, high) in [
            (0.0, 0.0, 0.62, 1.0),
            (-0.6, -0.3, 0.36, 0.62),
            (0.62, 0.2, 0.34, 0.74),
            (0.3, -0.62, 0.3, 0.4),
        ] {
            let m = own.at(u * w, v * d);
            let (r, top) = (w * wide, t.high * high);
            self.ring(m, [r, r * 0.74], [0.0, top * 0.72], ICE, 0.5, 6);
            self.ring(m, [r * 0.74, 0.03], [top * 0.72, top], ICE, 0.5, 6);
        }
    }

    /// Barrels: five that stand, and three on top of them.
    pub(crate) fn barrels(&mut self, t: &Thing) {
        const SIDES: usize = 8;
        let own = Own::of(t);
        let (r, high) = (t.w / 6.4, t.high / 2.0);
        for (u, v, low) in [
            (-1.0, -0.45, 0.0),
            (0.0, -0.5, 0.0),
            (1.0, -0.45, 0.0),
            (-0.5, 0.45, 0.0),
            (0.5, 0.45, 0.0),
            (-0.5, -0.2, 1.0),
            (0.5, -0.2, 1.0),
        ] {
            let m = own.at(u * r * 2.05, v * t.d * 0.55);
            let y = |part: f32| (low + part) * high;
            let wood = Layer::Boards;
            self.ring(m, [r * 0.82, r], [y(0.0), y(0.5)], wood, 0.5, SIDES);
            self.ring(m, [r, r * 0.82], [y(0.5), y(1.0)], wood, 0.5, SIDES);
            self.ring(m, [r * 0.82, 0.02], [y(0.98); 2], wood, 0.5, SIDES);
            for part in [0.2, 0.72] {
                let hoop = [y(part), y(part + 0.08)];
                self.ring(m, [r * 0.97; 2], hoop, IRON, 0.5, SIDES);
            }
        }
    }

    /// A crate of nari bombs, deep blue.
    pub(crate) fn nari_bombs(&mut self, t: &Thing) {
        let own = Own::of(t);
        let half = [t.w / 2.0, t.d / 2.0];
        let low = t.high * 0.55;
        self.oblong(&own, [0.0; 2], half, [0.0, low], Layer::Boards, 1.0);
        for a in 0..4u8 {
            for b in 0..2u8 {
                let r = t.w / 9.0;
                let u = (f32::from(a) - 1.5) * t.w * 0.235;
                let v = (f32::from(b) - 0.5) * t.d * 0.48;
                let m = own.at(u, v);
                let y = |part: f32| low + part * r;
                self.ring(m, [r * 0.8, r], [y(0.0), y(0.7)], BOMBS, 0.5, 7);
                self.ring(m, [r, r * 0.7], [y(0.7), y(1.4)], BOMBS, 0.5, 7);
                self.ring(m, [r * 0.7, 0.02], [y(1.4), y(1.8)], BOMBS, 0.5, 7);
            }
        }
    }
}

pub(crate) fn paint(on: &mut Draw<'_>) {
    // Panes in a white frame. One sees through them, but for where they shine.
    on(GLASS, &|p| {
        p.each(|x, y| {
            if x % 16 < 2 || y % 16 < 2 {
                return Some(if x % 16 == 1 || y % 16 == 1 {
                    0xa9b6bd
                } else {
                    0xf2f5f7
                });
            }
            let shine = (x % 16 + y % 16 * 2) % 30;
            match shine {
                9 => Some(0xdff4ff),
                _ if (x + y * 5) % 23 == 0 => Some(0x9fd4ec),
                _ => None,
            }
        });
    });
    // A line with three fish on it, their tails up.
    on(FISH, &|p| {
        p.block(0, 1, 31, 1, 0x733e39);
        for (n, x) in (0..).zip([5, 15, 25]) {
            let long = 25 + n % 2 * 3;
            for y in 2..long {
                let half = match y {
                    2..=4 => 3 - (y - 2),
                    5..=7 => 1,
                    _ => {
                        let t = (y - 8) as f32 / (long - 8) as f32;
                        ((t * std::f32::consts::PI).sin() * 4.4 + 0.6) as i32
                    }
                };
                p.block(x - half, y, x + half, y, 0x8fb4c8);
                p.block(x + half, y, x + half, y, 0x5a7f96);
                if y > 8 && y % 3 == 0 {
                    p.block(x - half, y, x, y, 0xdfe9f2);
                }
            }
            p.block(x - 1, long - 4, x - 1, long - 4, 0x181425);
        }
    });
    on(BASKET, &|p| {
        p.each(|x, y| {
            Some(match (x / 4 + y / 4) % 2 {
                _ if y < 3 => 0x8f563b,
                0 if y % 4 == 3 => 0xa8743f,
                0 => 0xd9a066,
                _ if x % 4 == 3 => 0x8f563b,
                _ => 0xc28f52,
            })
        });
    });
    on(BOMBS, &|p| {
        p.each(|x, y| {
            Some(match (x * 5 + y * 11) % 19 {
                0 => 0x4b6fe0,
                1..=3 => 0x1b2f86,
                _ if y < 7 => 0x3457c8,
                _ => 0x2340a4,
            })
        });
    });
    on(ICE, &|p| {
        p.each(|x, y| {
            Some(match (x + y * 2) % 17 {
                0 | 1 => 0xffffff,
                2..=5 => 0xd6f3ff,
                _ if (x * 3 + y) % 13 == 0 => 0x7cc6e8,
                _ => 0xa8def5,
            })
        });
    });
}
