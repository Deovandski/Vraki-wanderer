//! What stands in the yards of `town`'s trades: stills, tables with mugs, redtree wood, jars of black honey, fish on
//! racks, and boards with notices.

use crate::mesh::{Mesh, Own};
use crate::sights::Stuff;
use crate::textures::{Draw, Layer};
use town::Thing;

const COPPER: Layer = Layer::Sight(Stuff::Copper);
const RED: Layer = Layer::Sight(Stuff::RedWood);
const RED_END: Layer = Layer::Sight(Stuff::RedRings);
const JAR: Layer = Layer::Sight(Stuff::Jar);
const MUG: Layer = Layer::Sight(Stuff::Mug);
const NOTICES: Layer = Layer::Sight(Stuff::Notices);

impl Mesh {
    /// A pot still of copper over a small oven, with its long neck bent to one side.
    pub(crate) fn still(&mut self, t: &Thing) {
        const SIDES: usize = 10;
        let (own, m, r) = (Own::of(t), [t.x, t.z], t.w * 0.42);
        let y = |part: f32| t.high * part;
        self.ring(m, [r * 0.9; 2], [0.0, y(0.2)], Layer::Brick, 0.5, SIDES);
        for (wide, up) in [
            ([0.86, 1.0], [0.2, 0.34]),
            ([1.0, 0.86], [0.34, 0.52]),
            ([0.86, 0.3], [0.52, 0.64]),
            ([0.3, 0.16], [0.64, 0.92]),
        ] {
            self.ring(m, wide.map(|w| w * r), up.map(y), COPPER, 0.4, SIDES);
        }
        let head = own.spot(0.0, y(0.93), 0.0);
        let bend = own.spot(t.w * 0.42, y(0.82), 0.0);
        self.beam(head, bend, 0.2, COPPER);
        self.beam(bend, own.spot(t.w * 0.46, y(0.3), 0.0), 0.16, COPPER);
        let cask = own.at(t.w * 0.46, 0.0);
        self.ring(cask, [0.3; 2], [0.0, y(0.3)], Layer::Boards, 0.5, 8);
    }

    /// A table with mugs on it.
    pub(crate) fn tasting(&mut self, t: &Thing) {
        let own = Own::of(t);
        let (w, d) = (t.w / 2.0, t.d / 2.0);
        let top = t.high * 0.86;
        let board = [(top - 0.1).max(0.0), top];
        self.oblong(&own, [0.0; 2], [w, d], board, Layer::Boards, 1.0);
        for (u, v) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let leg = [u * (w - 0.12), v * (d - 0.12)];
            self.oblong(&own, leg, [0.07, 0.07], [0.0, board[0]], Layer::Beam, 1.0);
        }
        let count = (t.w / 0.62) as u8;
        for n in 0..count {
            let u = (f32::from(n) + 0.5) / f32::from(count) * t.w - w;
            let m = own.at(u, if n % 2 == 0 { -d * 0.4 } else { d * 0.35 });
            self.ring(m, [0.13; 2], [top, top + 0.22], MUG, 0.2, 6);
            let foam = [top + 0.22, top + 0.3];
            self.ring(m, [0.14; 2], foam, Layer::Cloth, 0.2, 6);
            self.ring(m, [0.13, 0.01], [top + 0.3; 2], Layer::Cloth, 0.2, 6);
        }
    }

    /// Sawn boards in a neat stack, with gaps for the air.
    pub(crate) fn red_planks(&mut self, t: &Thing) {
        let own = Own::of(t);
        let half = [t.w / 2.0, t.d / 2.0];
        let rows = (t.high / 0.36).round().max(1.0) as u8;
        for n in 0..rows {
            let low = f32::from(n) * t.high / f32::from(rows);
            for u in [-0.8, 0.0, 0.8] {
                let up = [low, low + 0.1];
                self.oblong(
                    &own,
                    [u * half[0], 0.0],
                    [0.08, half[1]],
                    up,
                    Layer::Beam,
                    1.0,
                );
            }
            let up = [low + 0.1, low + t.high / f32::from(rows)];
            self.oblong(&own, [0.0; 2], half, up, RED, 1.0);
        }
    }

    /// Jars of black honey, in three rows on top of each other.
    pub(crate) fn jars(&mut self, t: &Thing) {
        const SIDES: usize = 8;
        let own = Own::of(t);
        let (r, high) = (t.w / 8.2, t.high / 3.0);
        for row in 0..3u8 {
            let (across, deep) = (4 - row, 3 - row);
            for a in 0..across {
                for b in 0..deep {
                    let u = (f32::from(a) - f32::from(across - 1) / 2.0) * r * 2.05;
                    let v = (f32::from(b) - f32::from(deep - 1) / 2.0) * r * 2.05;
                    let m = own.at(u, v);
                    let y = |part: f32| (f32::from(row) + part) * high;
                    self.ring(m, [r * 0.7, r], [y(0.0), y(0.45)], JAR, 0.4, SIDES);
                    self.ring(m, [r, r * 0.6], [y(0.45), y(0.8)], JAR, 0.4, SIDES);
                    let lid = Layer::Cloth;
                    self.ring(m, [r * 0.72; 2], [y(0.8), y(0.96)], lid, 0.4, SIDES);
                    self.ring(m, [r * 0.72, 0.01], [y(0.96); 2], lid, 0.4, SIDES);
                }
            }
        }
    }

    /// Fish on two lines between posts.
    pub(crate) fn fish_rack(&mut self, t: &Thing) {
        let own = Own::of(t);
        let w = t.w / 2.0;
        for u in [-w, 0.0, w] {
            self.oblong(&own, [u, 0.0], [0.1, 0.1], [0.0, t.high], Layer::Beam, 1.0);
        }
        let fish = Layer::Sight(Stuff::DryFish);
        for (low, high) in [(0.08, 0.5), (0.52, 0.96)] {
            let up = [t.high * low, t.high * high];
            let n = (t.w / 1.2).round();
            self.wall(own.at(w, 0.0), own.at(-w, 0.0), up, fish, [n, 1.0], 1.0);
        }
    }

    /// A board with sheets of paper on it, under a small roof.
    pub(crate) fn notices(&mut self, t: &Thing) {
        let own = Own::of(t);
        let (w, d) = (t.w / 2.0, t.d / 2.0);
        for side in [-1.0, 1.0] {
            let post = [side * (w - 0.1), 0.0];
            self.oblong(&own, post, [0.11, 0.11], [0.0, t.high], Layer::Beam, 1.0);
        }
        let up = [t.high * 0.3, t.high * 0.9];
        self.oblong(&own, [0.0; 2], [w - 0.2, 0.05], up, Layer::Boards, 1.0);
        let (a, b) = (own.at(w - 0.25, -0.08), own.at(-w + 0.25, -0.08));
        self.wall(a, b, up, NOTICES, [1.0, 1.0], 1.0);
        let roof = [t.high * 0.93, t.high];
        self.oblong(&own, [0.0; 2], [w + 0.1, d], roof, Layer::Boards, 1.0);
    }

    /// Trunks of redtree in a heap.
    pub(crate) fn red_timber(&mut self, t: &Thing) {
        self.trunks(t, RED, RED_END);
    }
}

pub(crate) fn paint(on: &mut Draw<'_>) {
    on(COPPER, &|p| {
        p.each(|x, y| {
            Some(match (x * 3 + y * 7) % 29 {
                0 => 0xffd9a8,
                _ if y % 16 == 0 => 0x8a4a2c,
                _ if (8..12).contains(&(x % 32)) => 0xf0a56a,
                1..=3 => 0xa85c36,
                _ => 0xc9753f,
            })
        });
    });
    // The wood of Tolerideme's redtrees, in the colours of their crowns.
    on(RED, &|p| {
        p.each(|x, y| {
            Some(match (y + (x / 9) * 3) % 8 {
                0 => 0x5d1a3c,
                3 if (x * 5 + y) % 7 < 4 => 0xc23a7a,
                5 if (x + y * 3) % 5 < 2 => 0x7c2450,
                _ => 0x9c2f64,
            })
        });
    });
    on(RED_END, &|p| {
        p.each(|x, y| {
            let far = (x as f32 - 15.5).hypot(y as f32 - 15.5);
            Some(if far > 14.5 {
                0x5d1a3c
            } else if (far as i32) % 4 == 0 {
                0xb5567f
            } else {
                0xe09ab8
            })
        });
    });
    on(JAR, &|p| {
        p.each(|x, y| {
            Some(match (x * 3 + y * 5) % 31 {
                0 => 0x7a5a2c,
                _ if (6..9).contains(&(x % 32)) => 0x6b4a1e,
                1..=4 => 0x140d08,
                _ => 0x2a1a0e,
            })
        });
    });
    on(MUG, &|p| {
        p.each(|x, y| Some(if (x + y) % 16 < 4 { 0xfee761 } else { 0xf0a030 }));
    });
    on(NOTICES, &|p| {
        p.block(0, 0, 31, 31, 0x8f563b);
        for (x, y, w, h, ink) in [
            (2, 3, 8, 12, 0x3a4466),
            (12, 2, 9, 9, 0xa22633),
            (23, 4, 7, 11, 0x3a4466),
            (3, 18, 9, 10, 0xa22633),
            (14, 13, 8, 14, 0x3a4466),
            (24, 18, 6, 10, 0x3a4466),
        ] {
            p.block(x, y, x + w - 1, y + h - 1, 0xf6ecd4);
            for line in (y + 2..y + h - 1).step_by(2) {
                p.block(x + 1, line, x + w - 3 + (line / 2) % 2, line, ink);
            }
            p.block(x + w / 2, y, x + w / 2, y, 0xe43b44);
        }
    });
}
