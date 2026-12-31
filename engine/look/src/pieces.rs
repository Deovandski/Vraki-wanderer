//! What a piece of furniture looks like. The Atlas has a word for it, its size and the colour it mostly has
//! (`models/places/`); how its legs, its lid or its cushions stand is up to whoever draws it.
//!
//! Everything is built in shares of the size, so that a table of six metres and one of a metre are both tables. A front
//! is at `-d`, where the thing looks.

use crate::Layer;
use crate::mesh::{Mesh, Own};
use crate::novels;
use atlas::Colour;
use town::{Furniture, FurnitureKind as Kind, Piece, Thing};

/// The light of a fost stone (`models/houses.json`), and that of a fire.
pub(crate) const FOST: [u8; 3] = [0xf4, 0xfb, 0xff];
pub(crate) const EMBERS: [u8; 3] = [0xf2, 0x8c, 0x38];
pub(crate) const DARK: [u8; 3] = [0x2a, 0x26, 0x2e];
pub(crate) const WHITE: [u8; 3] = [0xe8, 0xec, 0xec];
pub(crate) const METAL: [u8; 3] = [0x8b, 0x95, 0xa3];
pub(crate) const WOOD: [u8; 3] = [0x7a, 0x4a, 0x2c];

/// A colour, darker or lighter.
pub(crate) fn by(colour: [u8; 3], much: f32) -> [u8; 3] {
    colour.map(|v| (f32::from(v) * much).clamp(0.0, 255.0) as u8)
}

/// Builds one piece from blocks: the middle, half of the size, and from where to where it goes up.
pub(crate) struct Bench<'a> {
    mesh: &'a mut Mesh,
    own: Own,
}

impl Bench<'_> {
    pub(crate) fn block(&mut self, m: [f32; 2], half: [f32; 2], up: [f32; 2], colour: [u8; 3]) {
        self.of(Layer::Grain, m, half, up, colour);
    }

    pub(crate) fn light(&mut self, m: [f32; 2], half: [f32; 2], up: [f32; 2], colour: [u8; 3]) {
        self.of(Layer::Glow, m, half, up, colour);
    }

    fn of(&mut self, layer: Layer, m: [f32; 2], half: [f32; 2], up: [f32; 2], colour: [u8; 3]) {
        let own = &self.own;
        self.mesh.painted(Colour(colour), |mesh| {
            mesh.oblong(own, m, half, up, layer, 1.6);
        });
    }

    /// An upright plane that looks to the front: its middle and half of its width, from where to where it goes up, and how
    /// far back it is. For what lies flat on a front, where a block would have sides that nobody sees.
    pub(crate) fn front(&mut self, [u, half]: [f32; 2], up: [f32; 2], v: f32, colour: [u8; 3]) {
        let [a, z] = [u - half, u + half].map(|u| self.own.at(u, v));
        self.mesh.painted(Colour(colour), |mesh| {
            mesh.wall(a, z, up, Layer::Grain, [0.5, 0.5], 1.0);
        });
    }

    /// A picture in dots on such a plane: half of its width, its foot and its top, how far back it is, and how many dots
    /// it has across and down. Dots of one colour beside each other are one piece.
    pub(crate) fn dots(
        &mut self,
        [w, low, high]: [f32; 3],
        v: f32,
        [across, down]: [usize; 2],
        of: impl Fn(usize, usize) -> Option<[u8; 3]>,
    ) {
        let (wide, tall) = (2.0 * w / across as f32, (high - low) / down as f32);
        for y in 0..down {
            let mut x = 0;
            while x < across {
                let from = x;
                let colour = of(x, y);
                while x < across && of(x, y) == colour {
                    x += 1;
                }
                if let Some(colour) = colour {
                    // Who looks at a front has its right side at -w.
                    let u = w - (from + x) as f32 / 2.0 * wide;
                    let top = high - y as f32 * tall;
                    let half = (x - from) as f32 / 2.0 * wide;
                    self.front([u, half], [top - tall, top], v, colour);
                }
            }
        }
    }

    /// The side of something round, around the middle.
    pub(crate) fn disc(&mut self, r: f32, up: [f32; 2], colour: [u8; 3]) {
        let m = self.own.at(0.0, 0.0);
        self.mesh.painted(Colour(colour), |mesh| {
            mesh.ring(m, [r, r], up, Layer::Grain, 1.0, 12);
        });
    }

    /// Something round and flat that one sees from below.
    pub(crate) fn plate(&mut self, r: f32, y: f32, colour: [u8; 3], shines: bool) {
        let spot = |k: usize| {
            let (s, c) = (k as f32 / 12.0 * std::f32::consts::TAU).sin_cos();
            (
                self.own.spot(c * r, y, s * r),
                [0.5 + c * 0.5, 0.5 + s * 0.5],
            )
        };
        let quads = [0, 3, 6, 9].map(|k| [spot(k), spot(k + 1), spot(k + 2), spot(k + 3)]);
        let middle = [0, 3, 6, 9].map(spot);
        let layer = if shines { Layer::Glow } else { Layer::Grain };
        self.mesh.painted(Colour(colour), |mesh| {
            for q in quads.into_iter().chain([middle]) {
                mesh.quad(q, layer, 1.0);
            }
        });
    }

    /// The same that one sees from above.
    pub(crate) fn lid(&mut self, r: f32, y: f32, colour: [u8; 3]) {
        let spot = |k: usize| {
            let (s, c) = (k as f32 / 12.0 * std::f32::consts::TAU).sin_cos();
            let at = [0.5 + c * 0.5, 0.5 + s * 0.5];
            (self.own.spot(c * r, y, s * r), at)
        };
        let quads = [0, 3, 6, 9].map(|k| [spot(k + 3), spot(k + 2), spot(k + 1), spot(k)]);
        let middle = [9, 6, 3, 0].map(spot);
        self.mesh.painted(Colour(colour), |mesh| {
            for q in quads.into_iter().chain([middle]) {
                mesh.quad(q, Layer::Grain, 1.0);
            }
        });
    }

    /// Four legs, under the corners of something.
    pub(crate) fn legs(&mut self, [w, d]: [f32; 2], high: f32, thick: f32, colour: [u8; 3]) {
        for (u, v) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let m = [u * (w - thick), v * (d - thick)];
            self.block(m, [thick; 2], [0.0, high], colour);
        }
    }
}

impl Mesh {
    pub(crate) fn piece(&mut self, t: &Thing, p: Piece) {
        let from = self.corners.len();
        // These have pictures of their own, which say more than a colour does.
        let drawn = match p.kind {
            Kind::Barrel => Some(Furniture::Barrel),
            Kind::Bathtub => Some(Furniture::Tub),
            Kind::Blackboard => None,
            _ => None,
        };
        if let Some(own) = drawn {
            self.furniture(t, own);
        } else {
            let bench = Bench {
                mesh: self,
                own: Own::of(t),
            };
            build(bench, t, p);
        }
        for v in &mut self.corners[from..] {
            v.at[1] += p.up;
        }
    }
}

fn build(mut b: Bench<'_>, t: &Thing, p: Piece) {
    let (w, d, high) = (t.w / 2.0, t.d / 2.0, t.high);
    let c = p.colour;
    let (dark, pale) = (by(c, 0.72), by(c, 1.2));
    if p.look == town::Look::Rod {
        b.block([0.0; 2], [0.012; 2], [0.0, high], c);
        return;
    }
    if novels::drawn(&mut b, t, p.look, c) {
        return;
    }
    match p.kind {
        Kind::Table | Kind::Worktop | Kind::Desk => {
            let top = high - 0.07;
            b.block([0.0; 2], [w, d], [top, high], c);
            match p.kind {
                Kind::Table => b.legs([w - 0.04, d - 0.04], top, 0.045, dark),
                Kind::Worktop => {
                    b.block([0.0; 2], [w - 0.04, d - 0.04], [0.0, top], dark);
                    let doors = (t.w / 0.7).round().max(1.0) as i32;
                    for n in 1..doors {
                        let u = n as f32 / doors as f32 * t.w - w;
                        b.block([u, 0.03 - d], [0.015, 0.02], [0.1, top - 0.05], by(c, 0.5));
                    }
                }
                _ => {
                    // Drawers at both ends, and a panel to the visitor's side.
                    for u in [-1.0, 1.0] {
                        let m = [u * (w - 0.24), 0.03];
                        b.block(m, [0.2, d - 0.05], [0.0, top], dark);
                    }
                    b.block([0.0, 0.05 - d], [w - 0.05, 0.02], [0.12, top], dark);
                }
            }
        }
        Kind::Chair => {
            let seat = (high * 0.45).min(0.5);
            b.block([0.0; 2], [w, d], [seat - 0.07, seat], pale);
            b.legs([w, d], seat - 0.07, 0.03, c);
            b.block([0.0, d - 0.03], [w, 0.03], [seat, high], c);
        }
        Kind::Stool | Kind::Bench => {
            b.block([0.0; 2], [w, d], [high - 0.08, high], c);
            b.legs([w, d], high - 0.08, 0.03, dark);
        }
        Kind::Couch => {
            let seat = high * 0.48;
            let arm = 0.13;
            b.block([0.0, -0.02], [w - arm, d - 0.04], [0.08, seat], pale);
            b.block([0.0, d - 0.1], [w, 0.1], [0.0, high], c);
            for u in [-1.0, 1.0] {
                let m = [u * (w - arm / 2.0), 0.0];
                b.block(m, [arm / 2.0, d], [0.0, seat + 0.18], c);
            }
        }
        Kind::Bed => {
            b.block([0.0; 2], [w, d], [0.0, high * 0.55], WOOD);
            let sheet = [w - 0.04, d - 0.04];
            b.block([0.0; 2], sheet, [high * 0.55, high], c);
            let up = [high, high + 0.1];
            b.block([0.0, d - 0.28], [w * 0.8, 0.2], up, WHITE);
        }
        Kind::Shelf | Kind::Bookshelf => {
            // A back, two sides and boards, with something on every one of them.
            b.block([0.0, d - 0.02], [w, 0.02], [0.0, high], dark);
            for u in [-1.0, 1.0] {
                b.block([u * (w - 0.03), 0.0], [0.03, d], [0.0, high], c);
            }
            let boards = (high / 0.45).round().max(2.0);
            let step = high / boards;
            for n in 0..=boards as i32 {
                let y = (n as f32 * step - 0.04).max(0.0);
                b.block([0.0; 2], [w - 0.05, d], [y, y + 0.04], c);
            }
            let books = p.kind == Kind::Bookshelf;
            let wide = if books { 0.11 } else { 0.34 };
            let count = ((t.w - 0.2) / wide).floor() as usize;
            let covers = [
                [0xa8, 0x44, 0x3f],
                [0x3f, 0x78, 0xa8],
                [0xd9, 0xa4, 0x41],
                [0x5a, 0x8a, 0x4c],
                [0x7a, 0x4a, 0x7c],
                WHITE,
            ];
            for n in 0..boards as usize {
                for k in 0..count {
                    let pick = (k * 7 + n * 11) % 13;
                    if pick > if books { 11 } else { 8 } {
                        continue;
                    }
                    let u = (k as f32 + 0.5) * wide - count as f32 * wide / 2.0;
                    let y = n as f32 * step;
                    let tall = step * (0.5 + 0.05 * (pick % 6) as f32);
                    let half = [wide * 0.42, d * 0.7];
                    b.block([u, 0.0], half, [y, y + tall], covers[pick % 6]);
                }
            }
        }
        Kind::Cabinet | Kind::Wardrobe => {
            b.block([0.0; 2], [w, d], [0.0, high], c);
            let doors = (t.w / 0.6).round().max(2.0) as i32;
            for n in 0..doors {
                let u = (n as f32 + 0.5) / doors as f32 * t.w - w;
                let half = [w / doors as f32 - 0.03, 0.015];
                b.block([u, -d], half, [0.08, high - 0.08], pale);
                let side = if n % 2 == 0 { 1.0 } else { -1.0 };
                let knob = [u + side * (half[0] - 0.06), -d - 0.02];
                b.block(knob, [0.02, 0.02], [high * 0.5, high * 0.5 + 0.08], METAL);
            }
        }
        Kind::Counter => {
            b.block([0.0; 2], [w - 0.06, d - 0.06], [0.0, high - 0.08], c);
            b.block([0.0; 2], [w, d], [high - 0.08, high], dark);
        }
        Kind::Crate | Kind::Chest => {
            b.block([0.0; 2], [w - 0.02, d - 0.02], [0.0, high], c);
            for y in [0.0, high - 0.09] {
                b.block([0.0; 2], [w, d], [y, y + 0.09], dark);
            }
            if p.kind == Kind::Chest {
                b.block([0.0, -d], [0.05, 0.03], [high * 0.55, high * 0.75], METAL);
            }
        }
        Kind::Basket => {
            let r = w.min(d);
            b.disc(r, [0.0, high], c);
            b.disc(r * 0.92, [high * 0.3, high * 0.38], dark);
            b.lid(r, high, dark);
            // Towels.
            b.block([0.0; 2], [r * 0.6, r * 0.5], [high, high + 0.05], WHITE);
        }
        Kind::Cauldron => {
            let r = w.min(d);
            let foot = high * 0.18;
            b.legs([r * 0.6, r * 0.6], foot, 0.03, dark);
            b.disc(r * 0.8, [foot, high * 0.45], c);
            b.disc(r, [high * 0.4, high * 0.86], c);
            b.lid(r, high * 0.86, dark);
            b.disc(r * 0.9, [high * 0.86, high], pale);
            b.lid(r * 0.86, high * 0.9, [0x5f, 0x8f, 0xb8]);
        }
        Kind::Easel => {
            let legs = [[-w * 0.8, -d * 0.4], [w * 0.8, -d * 0.4], [0.0, d * 0.9]];
            for m in legs {
                b.block(m, [0.02, 0.02], [0.0, high * 0.96], c);
            }
            b.block([0.0, -d * 0.5], [w, 0.04], [high * 0.4, high * 0.43], c);
            let sheet = [high * 0.43, high * 0.94];
            b.block([0.0, -d * 0.5], [w * 0.85, 0.015], sheet, WHITE);
            let blot = [high * 0.55, high * 0.75];
            b.block(
                [-w * 0.2, -d * 0.5 - 0.01],
                [w * 0.35, 0.01],
                blot,
                [0x7f, 0xb4, 0xc8],
            );
        }
        Kind::Paper => {
            b.block([0.0; 2], [w, d], [0.032, 0.036], c);
            for (n, colour) in [[0xa8, 0x44, 0x3f], [0x3f, 0x78, 0xa8], [0x5a, 0x8a, 0x4c]]
                .into_iter()
                .enumerate()
            {
                let v = d * (0.5 * n as f32 - 0.5);
                b.block([0.0, v], [w * 0.55, d * 0.09], [0.036, 0.039], colour);
            }
        }
        Kind::Platform => b.block([0.0; 2], [w, d], [0.0, high], c),
        Kind::Rug => {
            b.block([0.0; 2], [w, d], [0.035, 0.045], dark);
            b.block([0.0; 2], [w - 0.18, d - 0.18], [0.04, 0.05], c);
            b.block([0.0; 2], [w * 0.4, d * 0.4], [0.045, 0.055], pale);
        }
        Kind::Fireplace => {
            // A mantel around the fire, and the chimney over it.
            let mouth = [w * 0.55, high * 0.62];
            for u in [-1.0, 1.0] {
                let side = (w - mouth[0]) / 2.0;
                b.block([u * (w - side), 0.0], [side, d], [0.0, high], c);
            }
            b.block([0.0; 2], [mouth[0], d], [mouth[1], high], c);
            b.block([0.0, d - 0.04], [mouth[0], 0.04], [0.0, mouth[1]], DARK);
            b.block(
                [0.0, -0.05],
                [w + 0.08, d + 0.05],
                [high, high + 0.08],
                dark,
            );
            b.block([0.0, 0.0], [mouth[0] * 0.8, 0.07], [0.0, 0.12], WOOD);
            b.light(
                [0.0, 0.04],
                [mouth[0] * 0.55, 0.05],
                [0.12, mouth[1] * 0.6],
                EMBERS,
            );
        }
        // One that stands on a table, with a pan's place on it.
        Kind::Oven if high < 0.8 => {
            b.block([0.0; 2], [w, d], [0.0, high * 0.9], c);
            b.block([0.0; 2], [w * 0.7, d * 0.7], [high * 0.9, high], DARK);
            let mouth = [high * 0.2, high * 0.5];
            b.light([0.0, -d - 0.005], [w * 0.5, 0.01], mouth, EMBERS);
        }
        Kind::Oven => {
            b.block([0.0; 2], [w, d], [0.0, high], c);
            let mouth = [0.5_f32.min(w * 0.6), 0.02];
            b.block([0.0, -d], mouth, [0.75, 1.35], DARK);
            b.light(
                [0.0, -d - 0.015],
                [mouth[0] * 0.7, 0.02],
                [0.8, 0.98],
                EMBERS,
            );
            b.block([0.0, -d], [mouth[0] + 0.08, 0.05], [1.35, 1.45], dark);
            b.block([0.0, -d], [mouth[0], 0.02], [0.1, 0.55], DARK);
        }
        Kind::Sink => {
            let bowl = high * 0.8;
            b.block([0.0, 0.05], [w * 0.5, d * 0.6], [0.0, bowl], by(c, 0.9));
            b.block([0.0; 2], [w, d], [bowl, high], c);
            let water = [0x6f, 0xb7, 0xd6];
            b.block(
                [0.0, -0.04],
                [w * 0.75, d * 0.6],
                [high, high + 0.01],
                water,
            );
            b.block([0.0, d - 0.05], [0.03, 0.03], [high, high + 0.25], METAL);
            b.block(
                [0.0, d - 0.12],
                [0.03, 0.1],
                [high + 0.22, high + 0.27],
                METAL,
            );
        }
        Kind::Toilet => {
            b.block([0.0, -0.06], [w * 0.65, d - 0.08], [0.0, high * 0.85], c);
            b.block(
                [0.0, -0.06],
                [w * 0.75, d - 0.06],
                [high * 0.85, high],
                WOOD,
            );
            b.block([0.0, d - 0.08], [w, 0.08], [0.0, high + 0.35], c);
        }
        Kind::Chandelier => {
            let rod = match p.look {
                town::Look::LongRod(long) => f32::from(long) / 10.0,
                _ => 0.6,
            };
            novels::round_lamp(&mut b, w.min(d), high, rod);
        }
        Kind::Lamp => {
            b.block([0.0; 2], [w, d], [0.0, 0.06], c);
            b.block([0.0; 2], [0.035, 0.035], [0.06, high * 0.72], c);
            b.light(
                [0.0; 2],
                [w * 0.8, d * 0.8],
                [high * 0.72, high * 0.95],
                FOST,
            );
            b.block([0.0; 2], [w, d], [high * 0.95, high], dark);
        }
        Kind::Rack => {
            b.block([0.0, d - 0.02], [w, 0.02], [high - 0.1, high], c);
            let count = (t.w / 0.22).floor().max(2.0) as usize;
            for k in 0..count {
                let u = (k as f32 + 0.5) / count as f32 * t.w - w;
                let long = high * (0.35 + 0.12 * (k * 5 % 4) as f32);
                let top = high - 0.1;
                let colour = if k % 3 == 0 { WOOD } else { METAL };
                b.block([u, 0.0], [0.02, 0.015], [top - long * 0.5, top], colour);
                let end = [top - long, top - long * 0.5];
                b.block([u, 0.0], [0.07, 0.02], end, colour);
            }
        }
        Kind::Dartboard => novels::dart_cloth(&mut b, [w, d], high),
        Kind::Blackboard | Kind::Painting => {
            let frame = if p.kind == Kind::Blackboard {
                WOOD
            } else {
                [0xc9, 0xa1, 0x5a]
            };
            b.block([0.0; 2], [w, d], [0.0, high], frame);
            let rim = 0.07;
            let inner = [rim, high - rim];
            b.block([0.0, -0.015], [w - rim, d], inner, c);
            if p.kind == Kind::Blackboard {
                for n in 0..4 {
                    let y = high * (0.75 - 0.15 * n as f32);
                    let half = [w * (0.55 - 0.07 * (n * 3 % 4) as f32), d];
                    b.block([-w * 0.1, -0.022], half, [y, y + 0.03], WHITE);
                }
            } else {
                // Land under a sky, seen from across a room.
                let sky = [high * 0.55, high - rim];
                b.block([0.0, -0.02], [w - rim, d], sky, [0x7f, 0xb4, 0xc8]);
                let hill = [high * 0.35, high * 0.62];
                b.block([w * 0.3, -0.026], [w * 0.4, d], hill, [0x5a, 0x8a, 0x4c]);
            }
        }
        Kind::Door => {
            b.block([0.0; 2], [w, d], [0.0, high], dark);
            b.block([0.0, -0.02], [w - 0.09, d], [0.0, high - 0.09], c);
            let knob = [w * 0.6, -d - 0.03];
            b.block(knob, [0.05, 0.03], [high * 0.45, high * 0.52], DARK);
        }
        Kind::Mannequin => novels::uniform(&mut b, [w, d], high, c),
        Kind::Statue => {
            let part = |y: f32| y * high;
            b.block([0.0; 2], [w * 0.7, d * 0.8], [0.0, 0.05], WOOD);
            b.block([0.0; 2], [0.03, 0.03], [0.05, part(0.35)], WOOD);
            b.block([0.0; 2], [w * 0.75, d * 0.75], [part(0.18), part(0.56)], c);
            b.block(
                [0.0; 2],
                [w * 0.55, d * 0.6],
                [part(0.56), part(0.82)],
                pale,
            );
            for u in [-1.0, 1.0] {
                b.block(
                    [u * w * 0.75, 0.0],
                    [w * 0.16, d * 0.4],
                    [part(0.5), part(0.82)],
                    c,
                );
            }
            b.block([0.0; 2], [0.09, 0.1], [part(0.86), high], c);
        }
        Kind::Barrel | Kind::Bathtub | Kind::Other => {
            b.block([0.0; 2], [w, d], [0.0, high], c);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use town::{Look, Stand};

    #[test]
    fn every_kind_of_furniture_keeps_to_its_size() {
        for kind in Kind::ALL {
            let piece = Piece {
                kind: *kind,
                colour: WOOD,
                look: Look::Plain,
                up: 1.0,
                over: false,
            };
            // A barrel is round.
            let d = if *kind == Kind::Barrel { 2.0 } else { 1.0 };
            let thing = Thing {
                stand: Stand::Piece(piece),
                x: 0.0,
                z: 0.0,
                w: 2.0,
                d,
                turn: 0.0,
                high: 1.5,
                source: 0,
                lot: None,
            };
            // A lamp hangs from the ceiling.
            let top = if *kind == Kind::Chandelier { 4.1 } else { 3.1 };
            let mut mesh = Mesh::default();
            mesh.stand(&thing);
            assert!(mesh.triangles() > 0, "{kind:?} is drawn");
            for c in &mesh.corners {
                let [x, y, z] = c.at;
                assert!(
                    x.abs() < 1.2 && z.abs() < d / 2.0 + 0.3,
                    "{kind:?} is no wider than it is: {x}, {z}"
                );
                assert!(y > 0.9 && y < top, "{kind:?} is no higher than it is: {y}");
            }
        }
    }
}
