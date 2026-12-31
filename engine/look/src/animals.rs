//! How the animals are built: from a few boxes each, so that one can walk around them.

use crate::{
    Layer, Mesh,
    mesh::Own,
    sights::Stuff,
    textures::{Draw, Page},
};
use town::{Animal, Beast, Roof, Thing};

/// Nearer than this, an animal would fill the picture, in metres.
const NEAR: f32 = 1.6;
/// Farther than this, nobody can tell a leg from another.
const LEGS_FAR: f32 = 90.0;
const SAYNA_FAR: f32 = 60.0;

/// Where a leg is in its step, from -1 at the back to 1 in front.
pub(crate) fn swing(step: Option<f32>, from: f32) -> f32 {
    step.map_or(0.0, |s| ((s + from) * std::f32::consts::TAU).sin())
}

impl Mesh {
    /// Adds the animals, for an eye at one spot.
    pub fn beasts(&mut self, beasts: &[Beast], eye: [f32; 2]) {
        for b in beasts {
            let far = (b.at[0] - eye[0]).hypot(b.at[1] - eye[1]);
            // One can step up to a Sayna or a Benti: they are no higher than an ankle or two.
            let small = matches!(b.animal, Animal::Sayna { .. } | Animal::Benti);
            let near = match b.animal {
                Animal::Egua => 0.0,
                _ if small => 0.35 * NEAR,
                _ => NEAR,
            };
            if far < near {
                continue;
            }
            let own = Own::facing(b.at, b.way);
            match b.animal {
                Animal::Egua => {
                    // From within the wagon one would see nothing but cloth. Beside it one sees it to the end.
                    let to = [eye[0] - b.at[0], eye[1] - b.at[1]];
                    let ahead = to[0] * b.way[0] + to[1] * b.way[1];
                    let aside = to[0] * b.way[1] - to[1] * b.way[0];
                    if ahead.abs() > 3.4 || aside.abs() > 1.25 {
                        self.wagon(&own, b.step.unwrap_or(0.0));
                        self.egua(&own, b.step, far < LEGS_FAR);
                    }
                }
                Animal::Brunto { male } => self.brunto(&own, b.step, male, far < LEGS_FAR),
                Animal::Roundie { male, swims } => {
                    // They are long, and people come close to them.
                    if far > 1.4 * NEAR {
                        self.roundie(&own, b.step, [male, swims], far < LEGS_FAR);
                    }
                }
                // So small that nobody sees it from farther away.
                Animal::Sayna { male } => {
                    if far < SAYNA_FAR {
                        self.sayna(&own, b.step, male, far < 0.4 * SAYNA_FAR);
                    }
                }
                Animal::Winga { pink } => self.winga(&own, b, pink),
                Animal::Benti => self.benti(&own, b, far),
                Animal::Wooly { male } => self.wooly(&own, b.step, male, far < LEGS_FAR),
            }
        }
    }

    /// Four legs under a body: where they stand, how thick and how high they are, and how far they swing.
    fn legs(
        &mut self,
        own: &Own,
        [u, front, back]: [f32; 3],
        [thick, high]: [f32; 2],
        step: Option<f32>,
        layer: Layer,
    ) {
        for (n, (side, v)) in [(-1.0, front), (1.0, front), (-1.0, back), (1.0, back)]
            .into_iter()
            .enumerate()
        {
            // The two that are across from each other go together.
            let to = swing(step, if n == 0 || n == 3 { 0.0 } else { 0.5 }) * 0.28;
            let hip = own.spot(side * u, high, v);
            let foot = own.spot(side * u, 0.0, v - to);
            self.beam(hip, foot, thick, layer);
        }
    }

    /// "Heavy horse with Hippopotamus characteristics to its head", about 2.15 metres high (Fauna.md).
    pub(crate) fn egua(&mut self, own: &Own, step: Option<f32>, near: bool) {
        const FRONT: f32 = -3.0;
        const BACK: f32 = -1.7;
        let hide = Layer::Sight(Stuff::EguaHide);
        let mane = Layer::Sight(Stuff::Mane);
        if near {
            self.legs(own, [0.27, FRONT, BACK], [0.26, 0.95], step, hide);
        }
        let middle = (FRONT + BACK) / 2.0;
        self.oblong(own, [0.0, middle], [0.42, 0.95], [0.75, 1.5], hide, 1.4);
        let nod = 0.04 * swing(step, 0.0);
        let neck = own.spot(0.0, 1.9 + nod, FRONT - 0.65);
        self.beam(own.spot(0.0, 1.2, FRONT + 0.1), neck, 0.5, hide);
        // A head that gets wider towards the nose.
        let y = 1.62 + nod;
        self.oblong(
            own,
            [0.0, FRONT - 0.8],
            [0.2, 0.3],
            [y, y + 0.42],
            hide,
            1.4,
        );
        let nose = [y - 0.08, y + 0.3];
        self.oblong(own, [0.0, FRONT - 1.2], [0.25, 0.2], nose, hide, 1.4);
        self.beam(
            own.spot(0.0, 1.5, FRONT + 0.3),
            own.spot(0.0, 2.1 + nod, FRONT - 0.55),
            0.3,
            mane,
        );
        for side in [-1.0, 1.0] {
            let ear = own.spot(side * 0.16, y + 0.4, FRONT - 0.65);
            self.beam(ear, [ear[0], y + 0.55, ear[2]], 0.1, hide);
            let eye = [side * 0.2, FRONT - 0.85];
            let up = [y + 0.24, y + 0.33];
            self.oblong(own, eye, [0.02, 0.05], up, Layer::BlackStone, 1.0);
            // The shafts of the wagon.
            let shaft = own.spot(side * 0.5, 1.0, FRONT - 0.2);
            self.beam(own.spot(side * 0.5, 0.85, 0.2), shaft, 0.08, Layer::Beam);
        }
        self.beam(
            own.spot(0.0, 1.4, BACK + 0.35),
            own.spot(0.0, 0.6, BACK + 0.6),
            0.16,
            mane,
        );
    }

    /// A square picture of a wheel, turned about its middle.
    pub(crate) fn wheel(&mut self, own: &Own, [u, v]: [f32; 2], r: f32, angle: f32) {
        let corner = |k: u8| {
            let a = angle + (f32::from(k) + 0.5) * std::f32::consts::FRAC_PI_2;
            let far = r * std::f32::consts::SQRT_2;
            let (s, c) = a.sin_cos();
            own.spot(u, (r + s * far).max(-0.2), v + c * far)
        };
        let uv = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        let wheel = Layer::Sight(Stuff::CartWheel);
        self.quad(
            [0, 1, 2, 3].map(|k| (corner(k), uv[usize::from(k)])),
            wheel,
            0.95,
        );
    }

    /// Half a round of cloth over goods, from the front to the back.
    pub(crate) fn cover(&mut self, own: &Own, [front, back]: [f32; 2], half: f32, low: f32) {
        let cloth = Layer::Sight(Stuff::Cover);
        let arc: Vec<(f32, f32)> = (0..=6u8)
            .map(|k| (f32::from(k) / 6.0 * std::f32::consts::PI).sin_cos())
            .map(|(s, c)| (c * half, low + 1.35 * s.max(0.0).powf(0.7)))
            .collect();
        for (k, two) in arc.windows(2).enumerate() {
            let ((u0, y0), (u1, y1)) = (two[0], two[1]);
            let shade = [0.82, 0.92, 1.0, 1.0, 0.86, 0.72][k];
            self.quad(
                [
                    (own.spot(u0, y0, front), [0.0, 1.0]),
                    (own.spot(u0, y0, back), [2.0, 1.0]),
                    (own.spot(u1, y1, back), [2.0, 0.0]),
                    (own.spot(u1, y1, front), [0.0, 0.0]),
                ],
                cloth,
                shade,
            );
            // Its ends: open and dark in front, closed at the back.
            for (v, layer) in [(front + 0.05, Layer::Beam), (back - 0.02, cloth)] {
                self.quad(
                    [
                        (own.spot(u0, low, v), [0.0, 1.0]),
                        (own.spot(u1, low, v), [0.2, 1.0]),
                        (own.spot(u1, y1, v), [0.2, 0.0]),
                        (own.spot(u0, y0, v), [0.0, 0.0]),
                    ],
                    layer,
                    0.8,
                );
            }
        }
    }

    /// A covered wagon with a trader on its bench, as the Atlas draws them on its map.
    pub(crate) fn wagon(&mut self, own: &Own, step: f32) {
        const FRONT: f32 = 0.2;
        const BACK: f32 = 3.0;
        const HALF: f32 = 0.85;
        let middle = (FRONT + BACK) / 2.0;
        let deep = (BACK - FRONT) / 2.0;
        self.oblong(
            own,
            [0.0, middle],
            [HALF, deep],
            [0.75, 1.3],
            Layer::Boards,
            1.4,
        );
        self.cover(own, [FRONT + 0.5, BACK], HALF + 0.05, 1.3);
        // Wheels that turn.
        let r = 0.55;
        // The step is 1.8 metres of the way.
        let angle = -step * 1.8 / r;
        for side in [-1.0, 1.0] {
            for v in [FRONT + 0.55, BACK - 0.55] {
                self.wheel(own, [side * (HALF + 0.08), v], r, angle);
            }
        }
        // The trader: a coat, a head and a wide hat.
        let bench = FRONT + 0.2;
        self.oblong(
            own,
            [0.0, bench],
            [0.24, 0.16],
            [1.3, 1.95],
            Layer::Quarter(2),
            1.0,
        );
        self.oblong(
            own,
            [0.0, bench],
            [0.12, 0.12],
            [1.95, 2.2],
            Layer::Clay,
            1.0,
        );
        self.oblong(
            own,
            [0.0, bench],
            [0.26, 0.26],
            [2.18, 2.24],
            Layer::Sight(Stuff::Mane),
            1.0,
        );
        self.oblong(
            own,
            [0.0, bench],
            [0.14, 0.14],
            [2.24, 2.4],
            Layer::Sight(Stuff::Mane),
            1.0,
        );
    }

    /// "A Winga about 49 cm tall"; the pink ones 80 (Fauna.md).
    fn winga(&mut self, own: &Own, b: &Beast, pink: bool) {
        let (size, stuff) = if pink {
            (1.6, Stuff::PinkWing)
        } else {
            (1.0, Stuff::BlueWing)
        };
        let wing = Layer::Sight(stuff);
        let at = |u: f32, y: f32, v: f32| own.spot(u * size, b.high + y * size, v * size);
        self.beam(at(0.0, 0.0, 0.22), at(0.0, 0.06, -0.22), 0.2 * size, wing);
        self.beam(
            at(0.0, 0.1, -0.2),
            at(0.0, 0.12, -0.36),
            0.16 * size,
            Layer::WhiteWall,
        );
        let beak = at(0.0, 0.04, -0.46);
        self.beam(at(0.0, 0.1, -0.36), beak, 0.07 * size, Layer::BlackStone);
        self.quad(
            [
                (at(-0.08, 0.0, 0.2), [0.0, 0.0]),
                (at(0.08, 0.0, 0.2), [0.3, 0.0]),
                (at(0.12, -0.04, 0.75), [0.3, 1.0]),
                (at(-0.12, -0.04, 0.75), [0.0, 1.0]),
            ],
            wing,
            0.9,
        );
        let up = 0.34 * swing(b.step, 0.0) + 0.06;
        for side in [-1.0, 1.0] {
            self.quad(
                [
                    (at(side * 0.06, 0.08, -0.18), [0.0, 0.0]),
                    (at(side * 0.7, up, -0.08), [1.0, 0.0]),
                    (at(side * 0.62, up, 0.2), [1.0, 1.0]),
                    (at(side * 0.06, 0.04, 0.2), [0.0, 1.0]),
                ],
                wing,
                1.0,
            );
        }
    }

    /// "The male's horns reach about 3 m up, the female's about 2.4 m" (Fauna.md).
    fn wooly(&mut self, own: &Own, step: Option<f32>, male: bool, near: bool) {
        let k = if male { 1.0 } else { 0.8 };
        let wool = Layer::Sight(Stuff::Wool);
        if near {
            let legs = [0.42 * k, -0.75 * k, 0.75 * k];
            self.legs(own, legs, [0.36 * k, 1.0 * k], step, wool);
        }
        // The fleece: a wide box, and a smaller one on it, so that its back is round.
        let body = [0.72 * k, 1.25 * k];
        self.oblong(own, [0.0; 2], body, [0.7 * k, 1.75 * k], wool, 1.2);
        let back = [0.5 * k, 1.05 * k];
        self.oblong(own, [0.0; 2], back, [1.75 * k, 2.0 * k], wool, 1.2);
        // One that stands still has its nose in the grass.
        let (y, v) = if step.is_some() {
            (1.5, -1.55)
        } else {
            (0.75, -1.65)
        };
        let head = [0.0, v * k];
        self.beam(
            own.spot(0.0, 1.5 * k, -k),
            own.spot(0.0, (y + 0.3) * k, v * k),
            0.7 * k,
            wool,
        );
        let up = [y * k, (y + 0.62) * k];
        self.oblong(own, head, [0.3 * k, 0.34 * k], up, wool, 1.2);
        let nose = [0.0, (v - 0.36) * k];
        let low = [(y + 0.02) * k, (y + 0.24) * k];
        self.oblong(own, nose, [0.2 * k, 0.06 * k], low, Layer::Stone, 1.0);
        for side in [-1.0, 1.0] {
            let horn = |u: f32, up: f32| own.spot(side * u * k, (y + up) * k, v * k);
            let [a, b, c] = [horn(0.28, 0.55), horn(0.7, 0.75), horn(0.85, 1.4)];
            self.beam(a, b, 0.17 * k, Layer::Sandstone);
            self.beam(b, c, 0.12 * k, Layer::Sandstone);
        }
        self.beam(
            own.spot(0.0, 1.7 * k, 1.2 * k),
            own.spot(0.0, 2.1 * k, 1.45 * k),
            0.2 * k,
            wool,
        );
    }

    /// Boards under a roof of straw, with a wide door.
    pub(crate) fn barn(&mut self, t: &Thing) {
        const EAVES: f32 = 0.5;
        let own = Own::of(t);
        let (w, d) = (t.w / 2.0, t.d / 2.0);
        let low = t.high * EAVES;
        self.oblong(&own, [0.0; 2], [w, d], [0.0, low], Layer::Boards, 2.6);
        let straw = Layer::Roof(Roof::Straw);
        let times = t.w / 4.0;
        for (side, shade) in [(-1.0, 1.0), (1.0, 0.82)] {
            self.quad(
                [
                    (own.spot(-w - 0.5, low - 0.3, side * (d + 0.6)), [0.0, 2.0]),
                    (own.spot(w + 0.5, low - 0.3, side * (d + 0.6)), [times, 2.0]),
                    (own.spot(w + 0.5, t.high, 0.0), [times, 0.0]),
                    (own.spot(-w - 0.5, t.high, 0.0), [0.0, 0.0]),
                ],
                straw,
                shade,
            );
            self.quad(
                [
                    (own.spot(side * w, low, -d), [0.0, 1.5]),
                    (own.spot(side * w, low, d), [t.d / 2.6, 1.5]),
                    (own.spot(side * w, t.high - 0.1, 0.02), [t.d / 5.2, 0.0]),
                    (own.spot(side * w, t.high - 0.1, -0.02), [t.d / 5.2, 0.0]),
                ],
                Layer::Boards,
                0.8,
            );
        }
        let door = Layer::Sight(Stuff::BarnDoor);
        let (a, b) = (own.at(-2.2, -d - 0.05), own.at(2.2, -d - 0.05));
        self.wall(a, b, [0.0, low * 0.86], door, [2.0, 1.0], 1.0);
    }

    /// Two rails between posts.
    pub(crate) fn fence(&mut self, t: &Thing) {
        let own = Own::of(t);
        let w = t.w / 2.0;
        for u in [-w, 0.0] {
            self.oblong(
                &own,
                [u, 0.0],
                [0.09, 0.09],
                [0.0, t.high],
                Layer::Beam,
                1.0,
            );
        }
        for y in [t.high * 0.45, t.high * 0.85] {
            self.beam(
                own.spot(-w, y, 0.0),
                own.spot(w, y, 0.0),
                0.12,
                Layer::Boards,
            );
        }
    }

    /// Rakuja: a vine with yellow fruits, here on wires between posts.
    pub(crate) fn vines(&mut self, t: &Thing) {
        const BAY: f32 = 2.6;
        let own = Own::of(t);
        let d = t.d / 2.0;
        let bays = (t.d / BAY).round().max(1.0);
        for k in 0..=bays as u8 {
            let v = -d + t.d * f32::from(k) / bays;
            self.oblong(
                &own,
                [0.0, v],
                [0.08, 0.08],
                [0.0, t.high + 0.15],
                Layer::Beam,
                1.0,
            );
        }
        let vine = Layer::Sight(Stuff::Vine);
        for (u, shade) in [(-0.16, 1.0), (0.16, 0.86)] {
            let (a, b) = (own.at(u, -d), own.at(u, d));
            self.wall(a, b, [0.15, t.high], vine, [bays, 1.0], shade);
        }
    }
}

/// Fur in three colours, with locks this long.
pub(crate) fn fur(p: &mut Page<'_>, [base, dark, light]: [u32; 3], long: i32) {
    p.each(|x, y| {
        let lock = (x * 7 + (y / long) * 11).rem_euclid(13);
        Some(match (lock, y % long) {
            (0 | 5, 1..) => dark,
            (2 | 9, 0..=1) => light,
            _ => base,
        })
    });
}

/// Paints what they are made of.
pub(crate) fn paint(on: &mut Draw<'_>) {
    // The colours of the World Lore's own drawings.
    on(Layer::Sight(Stuff::EguaHide), &|p| {
        fur(p, [0x7d4526, 0x5c3520, 0x945630], 6);
        for (x, y, r) in [
            (6, 7, 3),
            (19, 4, 2),
            (26, 15, 4),
            (11, 20, 4),
            (22, 27, 3),
            (3, 28, 2),
        ] {
            p.block(x - r, y - r / 2, x + r, y + r / 2, 0x55525a);
            p.block(x - r / 2, y - r, x + r / 2, y + r, 0x55525a);
        }
    });
    on(Layer::Sight(Stuff::Mane), &|p| {
        fur(p, [0xc87a3c, 0x8f4f26, 0xe09a55], 9)
    });
    on(Layer::Sight(Stuff::Wool), &|p| {
        fur(p, [0xa8582a, 0x83401f, 0xc4743a], 5)
    });
    on(Layer::Sight(Stuff::Cover), &|p| {
        p.each(|x, y| {
            Some(match (x % 16, y) {
                (0, _) => 0xb09a70,
                (1, _) | (_, 30..) => 0xd2c09a,
                _ if (x * 5 + y * 3) % 23 == 0 => 0xe2d4b2,
                _ => 0xefe3c6,
            })
        });
    });
    on(Layer::Sight(Stuff::CartWheel), &|p| {
        p.each(|x, y| {
            let (u, v) = (x as f32 - 15.5, y as f32 - 15.5);
            let far = u.hypot(v);
            let spoke = u.abs() < 1.2 || v.abs() < 1.2 || ((u.abs() - v.abs()).abs() < 1.6);
            match far {
                f if f > 15.8 => None,
                f if f > 12.0 => Some(0x4a311b),
                f if f < 3.5 => Some(0x4a311b),
                _ => spoke.then_some(0xb98a52),
            }
        });
    });
    let feathers = |p: &mut Page<'_>, rows: [u32; 4]| {
        p.each(|x, y| {
            let row = (y / 8) as usize;
            let tip = y > 27 && x % 4 == 3;
            let dark = x % 4 == 0 && y % 8 > 2;
            (!tip).then_some(if dark {
                (rows[row] >> 1) & 0x7f7f7f
            } else {
                rows[row]
            })
        });
    };
    on(Layer::Sight(Stuff::BlueWing), &|p| {
        feathers(p, [0x1f4fd0, 0xf2c62e, 0xd8443c, 0x2f6fe0])
    });
    on(Layer::Sight(Stuff::PinkWing), &|p| {
        feathers(p, [0xd85ad8, 0xf29cf0, 0xc8343c, 0xe0503c])
    });
    on(Layer::Sight(Stuff::BarnDoor), &|p| {
        p.block(0, 0, 31, 31, 0x7a3b2a);
        for i in 0..32 {
            p.block(i - 1, i, i + 1, i, 0xd2c09a);
            p.block(30 - i, i, 32 - i, i, 0xd2c09a);
        }
        for (x0, y0, x1, y1) in [
            (0, 0, 31, 2),
            (0, 29, 31, 31),
            (0, 0, 2, 31),
            (29, 0, 31, 31),
        ] {
            p.block(x0, y0, x1, y1, 0xefe3c6);
        }
    });
    on(Layer::Sight(Stuff::Vine), &|p| {
        p.each(|x, y| {
            if y % 13 == 5 {
                return Some(0x5c6b3a);
            }
            let wave = ((x as f32 * 0.55).sin() * 2.5 + (x as f32 * 0.21).cos() * 3.0) as i32;
            let leaf = (x * 7 + y * 11 + wave) % 17;
            let thick = if y < 22 + wave { 12 } else { 4 };
            (leaf < thick).then_some(match leaf {
                0 | 4 => 0x6fae4a,
                1 | 7 => 0x2f6a34,
                _ => 0x468a3e,
            })
        });
        for (x, y) in [(4, 9), (12, 16), (19, 7), (26, 14), (8, 23), (23, 22)] {
            p.block(x, y, x + 2, y + 3, 0xf2b632);
            p.block(x, y, x, y + 1, 0xfee761);
        }
    });
}
