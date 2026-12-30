//! What grows and hangs in Freeish: Gyut, Siguash and Greenbread as the World Lore draws them (Flora.md), fields of
//! Carbey, and what its hunters and its guilds have before their doors.

use crate::mesh::{Mesh, Own};
use crate::sights::Stuff;
use crate::textures::{Draw, Layer, Page};
use town::{Crop, Thing};

const CARBEY: Layer = Layer::Sight(Stuff::Carbey);
const FRUIT: Layer = Layer::Sight(Stuff::GyutSkin);
const RIND: Layer = Layer::Sight(Stuff::Rind);
const HIDE: Layer = Layer::Sight(Stuff::Hide);
const HEARTS: Layer = Layer::Sight(Stuff::Hearts);

impl Mesh {
    pub(crate) fn plant(&mut self, t: &Thing, crop: Crop) {
        let stuff = match crop {
            Crop::Gyut => Stuff::GyutBush,
            Crop::Siguash => Stuff::SiguashBush,
            Crop::Greenbread => Stuff::GreenbreadTree,
        };
        self.hang([t.x, t.z], 0.0, [t.w, t.high], Layer::Sight(stuff));
    }

    /// Row behind row, as deep as the field.
    pub(crate) fn carbey(&mut self, t: &Thing) {
        const APART: f32 = 1.15;
        let own = Own::of(t);
        let (w, d) = (t.w / 2.0, t.d / 2.0);
        let rows = (t.d / APART) as u8;
        for k in 0..=rows {
            let v = -d + t.d * f32::from(k) / f32::from(rows);
            // Not every row is of one height.
            let high = t.high * (0.9 + 0.1 * f32::from(k * 7 % 4) / 3.0);
            // Nor does one see through the gaps of all of them at once.
            let u = f32::from(k * 5 % 7) * 0.09;
            let (a, b) = (own.at(w - u, v), own.at(-w + 0.6 - u, v));
            let shade = 0.88 + 0.12 * f32::from(k % 2);
            self.wall(a, b, [0.0, high], CARBEY, [(t.w / 1.8).round(), 1.0], shade);
        }
        for side in [-1.0, 1.0] {
            let (a, b) = (own.at(side * (w - 0.3), -d), own.at(side * (w - 0.3), d));
            self.wall(
                a,
                b,
                [0.0, t.high],
                CARBEY,
                [(t.d / 1.8).round(), 1.0],
                0.94,
            );
        }
    }

    /// The one that made a village's name: two halves, as every Gyut has, on a bed of beams.
    pub(crate) fn great_gyut(&mut self, t: &Thing) {
        const SIDES: usize = 12;
        const STEPS: u8 = 6;
        let own = Own::of(t);
        for v in [-0.3, 0.3] {
            let half = [t.w * 0.46, 0.2];
            self.oblong(&own, [0.0, v * t.d], half, [0.0, 0.4], Layer::Beam, 1.0);
        }
        let r = t.w * 0.29;
        let high = t.high - 0.8;
        for side in [-1.0, 1.0] {
            let m = own.at(side * t.w * 0.2, 0.0);
            for k in 0..STEPS {
                let at = |k: u8| {
                    let (s, c) = (std::f32::consts::PI * f32::from(k) / f32::from(STEPS)).sin_cos();
                    (r * s.max(0.02), 0.35 + high * (0.5 - 0.5 * c))
                };
                let ((r0, y0), (r1, y1)) = (at(k), at(k + 1));
                self.ring(m, [r0, r1], [y0, y1], FRUIT, 0.4, SIDES);
            }
            let stem = own.spot(side * t.w * 0.18, high + 0.3, 0.0);
            self.beam(stem, own.spot(0.0, t.high, 0.0), 0.16, Layer::OldBark);
        }
    }

    /// A Greenbread on the ground. "Fruits are the size of humans."
    pub(crate) fn greenbread(&mut self, t: &Thing) {
        const STEPS: u8 = 5;
        let (m, r) = ([t.x, t.z], t.w / 2.0);
        for k in 0..STEPS {
            let at = |k: u8| {
                let part = 0.12 + 0.88 * f32::from(k) / f32::from(STEPS);
                let s = (std::f32::consts::PI * part).sin().max(0.03);
                (r * s.sqrt(), t.high * f32::from(k) / f32::from(STEPS))
            };
            let ((r0, y0), (r1, y1)) = (at(k), at(k + 1));
            self.ring(m, [r0, r1], [y0, y1], RIND, 0.4, 9);
        }
    }

    /// A crate of what a farm has picked.
    pub(crate) fn crate_of(&mut self, t: &Thing, crop: Crop) {
        let own = Own::of(t);
        let half = [t.w / 2.0, t.d / 2.0];
        let low = t.high * 0.82;
        self.oblong(&own, [0.0; 2], half, [0.0, low], Layer::Boards, 1.0);
        let fruit = if crop == Crop::Gyut { FRUIT } else { RIND };
        let heap = [half[0] - 0.12, half[1] - 0.12];
        self.oblong(&own, [0.0; 2], heap, [low * 0.9, t.high * 0.94], fruit, 0.5);
        let top = heap.map(|v| v * 0.6);
        self.oblong(&own, [0.0; 2], top, [t.high * 0.9, t.high], fruit, 0.5);
    }

    /// A hide that dries in its frame.
    pub(crate) fn hides(&mut self, t: &Thing) {
        let own = Own::of(t);
        let w = t.w / 2.0;
        for part in [-1.0, 1.0] {
            let m = part * w / 2.0;
            let half = w * 0.44;
            for side in [-1.0, 1.0] {
                let foot = own.spot(m + side * half, 0.0, 0.25);
                let head = own.spot(m + side * half, t.high, -0.1);
                self.beam(foot, head, 0.14, Layer::Beam);
            }
            for y in [0.16, 0.96] {
                let bar = |side: f32| own.spot(m + side * (half + 0.15), t.high * y, 0.0);
                self.beam(bar(-1.0), bar(1.0), 0.12, Layer::Beam);
            }
            let (a, b) = (own.at(m + half, 0.0), own.at(m - half, 0.0));
            let up = [t.high * 0.18, t.high * 0.95];
            self.wall(a, b, up, HIDE, [1.0, 1.0], 1.0);
        }
    }

    /// A banner on its pole, for the guild that is named after the two hearts of a Bagarisa.
    pub(crate) fn hearts(&mut self, t: &Thing) {
        let own = Own::of(t);
        let w = t.w / 2.0;
        self.oblong(
            &own,
            [0.0, 0.1],
            [0.11, 0.11],
            [0.0, t.high],
            Layer::Beam,
            1.0,
        );
        let bar = [t.high * 0.95, t.high * 0.98];
        self.oblong(&own, [0.0; 2], [w, 0.07], bar, Layer::Beam, 1.0);
        let up = [t.high * 0.4, t.high * 0.95];
        let (a, b) = (own.at(w * 0.92, -0.05), own.at(-w * 0.92, -0.05));
        self.wall(a, b, up, HEARTS, [1.0, 1.0], 1.0);
    }

    /// The name of a village that two villages have, in large letters.
    pub(crate) fn farm_sign(&mut self, t: &Thing) {
        let own = Own::of(t);
        let w = t.w / 2.0;
        for side in [-1.0, 1.0] {
            let post = [side * (w - 0.2), 0.12];
            self.oblong(&own, post, [0.14, 0.12], [0.0, t.high], Layer::Beam, 1.0);
        }
        let up = [t.high * 0.6, t.high * 0.98];
        self.oblong(&own, [0.0; 2], [w, 0.06], up, Layer::Boards, 1.0);
        for (stuff, from, to) in [
            (Stuff::NameLeft, w - 0.06, 0.0),
            (Stuff::NameRight, 0.0, -w + 0.06),
        ] {
            let (a, b) = (own.at(from, -0.09), own.at(to, -0.09));
            let up = [up[0] + 0.06, up[1] - 0.06];
            self.wall(a, b, up, Layer::Sight(stuff), [1.0, 1.0], 1.0);
        }
    }
}

/// A crown of leaves in three colours: where its middle is, and how far it reaches to the side and up.
fn leaves(p: &mut Page<'_>, [mx, my]: [f32; 2], [w, h]: [f32; 2], [base, dark, light]: [u32; 3]) {
    p.each(|x, y| {
        let (u, v) = ((x as f32 - mx) / w, (y as f32 - my) / h);
        // A rim with bumps.
        let bumps = 0.1 * ((v.atan2(u) * 7.0).sin() + (v.atan2(u) * 11.0 + 1.0).cos() * 0.6);
        if u.hypot(v) > 1.0 - bumps.abs() {
            return None;
        }
        let spot = (x * 7 + y * 13 + (x / 3) * (y / 3)).rem_euclid(11);
        Some(match spot {
            0 | 1 if v < 0.2 => light,
            2..=4 => dark,
            _ if v > 0.45 => dark,
            _ => base,
        })
    });
}

/// Five letters of five by seven texels each, `from` a texel on.
fn five_letters(p: &mut Page<'_>, word: &str, from: i32) {
    p.block(0, 0, 31, 31, 0xf6ecd4);
    for (n, letter) in (0..).zip(word.chars()) {
        let rows: [u8; 7] = match letter {
            'A' => [0x0e, 0x11, 0x11, 0x1f, 0x11, 0x11, 0x11],
            'B' => [0x1e, 0x11, 0x11, 0x1e, 0x11, 0x11, 0x1e],
            'C' => [0x0e, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0e],
            'D' => [0x1e, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1e],
            'E' => [0x1f, 0x10, 0x10, 0x1e, 0x10, 0x10, 0x1f],
            'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1f],
            'N' => [0x11, 0x19, 0x15, 0x15, 0x13, 0x11, 0x11],
            'R' => [0x1e, 0x11, 0x11, 0x1e, 0x14, 0x12, 0x11],
            _ => [0x11, 0x11, 0x0a, 0x04, 0x04, 0x04, 0x04],
        };
        for (y, row) in (0..).zip(rows) {
            for x in 0..5 {
                if row >> (4 - x) & 1 == 1 {
                    // Three texels high for one of the letter's: the board is wider than it is high.
                    let (x, y) = (from + n * 6 + x, 5 + y * 3);
                    p.block(x, y, x, y + 2, 0x733e39);
                }
            }
        }
    }
}

pub(crate) fn paint(on: &mut Draw<'_>) {
    // "~5cm" for a berry of Gyut, and "~13cm" for one of Siguash: a texel is larger, so each is one.
    on(Layer::Sight(Stuff::GyutBush), &|p| {
        p.block(14, 22, 17, 31, 0x733e39);
        p.block(10, 22, 13, 24, 0x733e39);
        p.block(18, 21, 22, 23, 0x733e39);
        leaves(
            p,
            [15.5, 12.5],
            [16.0, 12.5],
            [0x3e8948, 0x265c42, 0x63c74d],
        );
        for (x, y) in [
            (5, 10),
            (9, 5),
            (13, 8),
            (18, 4),
            (22, 9),
            (26, 12),
            (7, 16),
            (12, 14),
            (17, 13),
            (21, 17),
            (15, 19),
            (25, 6),
            (10, 20),
        ] {
            p.block(x, y, x + 1, y, 0xe43b44);
            p.block(x, y + 1, x, y + 1, 0xa22633);
        }
    });
    on(Layer::Sight(Stuff::SiguashBush), &|p| {
        p.block(13, 20, 18, 31, 0x7a6a5a);
        p.block(11, 28, 20, 31, 0x7a6a5a);
        p.block(8, 17, 12, 20, 0x7a6a5a);
        p.block(19, 17, 23, 20, 0x7a6a5a);
        leaves(
            p,
            [15.5, 11.0],
            [15.5, 11.5],
            [0x5fae4a, 0x3e8948, 0xa8e06a],
        );
        // Its berries sit along the branches.
        for k in (0..9).filter(|k| k % 4 != 2) {
            for (x, y) in [(12 - k / 2, 19 - k), (19 + k / 2, 19 - k), (6 + k * 2, 20)] {
                p.block(x, y, x, y, if k % 3 == 0 { 0xe8766a } else { 0xc0392f });
                p.block(x + 1, y, x + 1, y, 0x9e2f28);
            }
        }
    });
    on(Layer::Sight(Stuff::GreenbreadTree), &|p| {
        leaves(
            p,
            [15.5, 11.5],
            [16.0, 12.0],
            [0x2f6b45, 0x1d4030, 0x63a85a],
        );
        p.block(14, 13, 17, 27, 0x9a7350);
        p.block(17, 13, 17, 27, 0x7a5638);
        for k in 0..5 {
            p.block(13 - k, 13 - k / 2, 13 - k, 14 - k / 2, 0x9a7350);
            p.block(18 + k, 13 - k / 2, 18 + k, 14 - k / 2, 0x7a5638);
        }
        // Roots that stand on their toes.
        for (x, top) in [(10, 29), (12, 27), (15, 26), (18, 27), (21, 29)] {
            p.block(x, top, x, 31, 0x7a5638);
        }
        for (x, y) in [(8, 17), (20, 19), (24, 16), (11, 21)] {
            p.block(x, y, x + 1, y + 2, 0x7ed957);
            p.block(x + 1, y + 2, x + 1, y + 2, 0x4c9a45);
        }
    });
    on(CARBEY, &|p| {
        for n in 0..11 {
            let x = n * 3 + (n * 5) % 2;
            let top = (n * 7) % 5;
            p.block(
                x,
                top + 9,
                x,
                31,
                if n % 2 == 0 { 0xb98a4a } else { 0x8f7a3a },
            );
            // An ear, with its grains to both sides.
            for y in top..top + 10 {
                p.block(x, y, x, y, 0xb5734a);
                let side = if y % 2 == 0 { -1 } else { 1 };
                p.block(x + side, y, x + side, y, 0xf0c078);
            }
            p.block(x + 1, 22 + n % 4, x + 1, 24 + n % 4, 0x9aa04a);
        }
    });
    on(FRUIT, &|p| {
        p.each(|x, y| {
            Some(match (x * 5 + y * 3) % 23 {
                0 => 0xf0806a,
                1..=4 => 0x8a1c26,
                _ => 0xb52a34,
            })
        });
    });
    on(RIND, &|p| {
        p.each(|x, y| {
            Some(match (x % 4, y % 4) {
                (0, 0) => 0xb6f08a,
                (3, _) | (_, 3) => 0x4c9a45,
                _ => 0x7ed957,
            })
        });
    });
    on(HIDE, &|p| {
        p.each(|x, y| {
            let (u, v) = ((x as f32 - 15.5).abs(), (y as f32 - 15.5).abs());
            // Four legs, and a waist between them.
            let wide = 10.5 + if v > 8.0 { (v - 8.0) * 0.6 } else { 0.0 };
            (u < wide && !(v > 11.0 && u < 5.0)).then_some(match (x * 3 + y * 7) % 17 {
                0 | 1 => 0x8f563b,
                2..=4 => 0xd2a679,
                _ => 0xb9865a,
            })
        });
    });
    on(HEARTS, &|p| {
        p.block(0, 0, 31, 31, 0x3a4466);
        p.block(1, 0, 1, 31, 0xfeae34);
        p.block(30, 0, 30, 31, 0xfeae34);
        for (mx, my) in [(11.0, 11.0), (20.0, 20.0)] {
            p.each(|x, y| {
                let (u, v) = ((x as f32 - mx) / 6.4, -(y as f32 - my) / 6.4);
                let heart = (u * u + v * v - 0.62).powi(3) - u * u * v.powi(3) * 1.4;
                (heart < 0.0).then_some(if u < -0.2 && v > 0.2 {
                    0xf6757a
                } else {
                    0xe43b44
                })
            });
        }
    });
    on(Layer::Sight(Stuff::NameLeft), &|p| {
        five_letters(p, "CARBE", 2)
    });
    on(Layer::Sight(Stuff::NameRight), &|p| {
        five_letters(p, "YLAND", 1)
    });
}
