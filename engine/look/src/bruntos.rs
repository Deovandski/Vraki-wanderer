//! How a Brunto is built, alive and as a statue, and what a Lonllow looks like: both after the World Lore's pictures.

use crate::{
    Layer, Mesh,
    animals::{fur, swing},
    mesh::Own,
    sights::Stuff,
    textures::{Draw, Page},
};
use town::Thing;

/// How high a male is, in metres: up to the chin of the person beside him in the picture.
const TALL: f32 = 1.56;
/// The females are smaller.
const FEMALE: f32 = 0.9;
/// What the statue stands on.
const PLINTH: f32 = 1.4;

/// What one is made of, and how large.
struct Make {
    fur: Layer,
    ruff: Layer,
    skin: Layer,
    eyes: Layer,
    /// How many times as large as a male.
    size: f32,
    /// How high its feet are.
    low: f32,
    /// How many metres one picture covers.
    bay: f32,
}

impl Mesh {
    /// "Bruntos" of the World Lore's Beasts.md: red brown, with a pale mane, and with pink hands, feet and face.
    pub(crate) fn brunto(&mut self, own: &Own, step: Option<f32>, male: bool, near: bool) {
        let make = Make {
            fur: Layer::Sight(Stuff::Russet),
            ruff: Layer::Sight(Stuff::Ruff),
            skin: Layer::Sight(Stuff::PinkSkin),
            eyes: Layer::BlackStone,
            size: if male { 1.0 } else { FEMALE },
            low: 0.0,
            bay: 0.6,
        };
        self.ape(own, &make, step, near);
        let to = 0.16 * swing(step, 0.0);
        for side in [-1.0, 1.0] {
            // An arm goes with the leg on the other side.
            let v = side * to;
            let arm = [[0.34, 1.13, 0.0], [0.42, 0.82, 0.03], [0.4, 0.5, v]];
            self.arm(own, &make, side, arm);
        }
    }

    /// Everything but the arms.
    fn ape(&mut self, own: &Own, make: &Make, step: Option<f32>, near: bool) {
        let k = make.size;
        let at = |u: f32, y: f32, v: f32| own.spot(u * k, make.low + y * k, v * k);
        let mut part = |m: [f32; 2], half: [f32; 2], up: [f32; 2], layer: Layer| {
            let up = up.map(|y| make.low + y * k);
            self.oblong(
                own,
                m.map(|v| v * k),
                half.map(|v| v * k),
                up,
                layer,
                make.bay,
            );
        };
        part([0.0, 0.0], [0.22, 0.15], [0.6, 1.05], make.fur);
        part([0.0, 0.0], [0.31, 0.17], [0.94, 1.2], make.fur);
        // The mane goes around the head, and down over the chest.
        part([0.0, 0.02], [0.2, 0.18], [1.06, 1.49], make.ruff);
        part([0.0, 0.03], [0.12, 0.11], [1.49, TALL], make.ruff);
        part([0.0, -0.17], [0.15, 0.03], [0.82, 1.14], make.ruff);
        part([0.0, -0.17], [0.11, 0.02], [1.17, 1.42], make.skin);
        part([0.0, -0.21], [0.075, 0.03], [1.18, 1.27], make.skin);
        let feet = [-1.0, 1.0].map(|side| -0.22 * side * swing(step, 0.0));
        for (side, to) in [-1.0, 1.0].into_iter().zip(feet) {
            if near {
                let eye = [side * 0.05, -0.195];
                part(eye, [0.018, 0.008], [1.32, 1.36], make.eyes);
            }
            part(
                [side * 0.18, to - 0.05],
                [0.09, 0.17],
                [0.0, 0.08],
                make.skin,
            );
        }
        for (side, to) in [-1.0, 1.0].into_iter().zip(feet) {
            let hip = at(side * 0.13, 0.72, 0.0);
            self.beam(hip, at(side * 0.18, 0.04, to), 0.2 * k, make.fur);
        }
    }

    /// An arm, from the shoulder over the elbow to the wrist, and a hand that goes on from there.
    fn arm(&mut self, own: &Own, make: &Make, side: f32, joints: [[f32; 3]; 3]) {
        let k = make.size;
        let [a, b, c] = joints.map(|[u, y, v]| own.spot(side * u * k, make.low + y * k, v * k));
        let hand = [0, 1, 2].map(|i| c[i] + (c[i] - b[i]) * 0.42);
        self.beam(a, b, 0.17 * k, make.fur);
        self.beam(b, c, 0.14 * k, make.fur);
        self.beam(c, hand, 0.11 * k, make.skin);
    }

    /// "The Bruntos who taught us to plant Lonllows [...] 20 meters tall and made out of wood" (City.md): it holds one that
    /// it has just put into the ground.
    pub(crate) fn great_brunto(&mut self, t: &Thing) {
        let own = Own::of(t);
        let half = t.w / 2.0;
        self.oblong(
            &own,
            [0.0; 2],
            [half, half],
            [0.0, PLINTH],
            Layer::Stone,
            2.0,
        );
        let make = Make {
            fur: Layer::Sight(Stuff::Carved),
            ruff: Layer::Sight(Stuff::CarvedRuff),
            skin: Layer::Beam,
            eyes: Layer::BlackStone,
            size: (t.high - PLINTH) / TALL,
            low: PLINTH,
            bay: 2.4,
        };
        self.ape(&own, &make, None, true);
        let k = make.size;
        self.arm(
            &own,
            &make,
            -1.0,
            [[0.34, 1.13, 0.0], [0.42, 0.82, 0.03], [0.4, 0.5, -0.02]],
        );
        self.arm(
            &own,
            &make,
            1.0,
            [[0.34, 1.13, 0.0], [0.46, 0.86, 0.0], [0.42, 0.8, -0.2]],
        );
        let at = |u: f32, y: f32, v: f32| own.spot(u * k, PLINTH + y * k, v * k);
        const STEM: [f32; 2] = [0.4, -0.31];
        const TOP: f32 = 1.2;
        self.beam(
            at(STEM[0], 0.0, STEM[1]),
            at(STEM[0], TOP, STEM[1]),
            0.07 * k,
            make.ruff,
        );
        // Its leaves rise a little, and then hang down.
        for n in 0..6u8 {
            let (s, c) = (f32::from(n) * std::f32::consts::TAU / 6.0 + 0.3).sin_cos();
            let spot = |far: f32, y: f32, wide: f32| {
                let (u, v) = (STEM[0] + c * far - s * wide, STEM[1] + s * far + c * wide);
                at(u, TOP + y, v)
            };
            for (from, to, along) in [
                ([0.0, 0.0], [0.17, 0.12], 0.5),
                ([0.17, 0.12], [0.33, 0.02], 1.0),
            ] {
                self.quad(
                    [
                        (spot(from[0], from[1], -0.06), [0.0, 1.5 - along]),
                        (spot(from[0], from[1], 0.06), [1.0, 1.5 - along]),
                        (spot(to[0], to[1], 0.06), [1.0, 1.0 - along]),
                        (spot(to[0], to[1], -0.06), [0.0, 1.0 - along]),
                    ],
                    Layer::Sight(Stuff::CarvedLeaf),
                    if n % 2 == 0 { 1.0 } else { 0.84 },
                );
            }
        }
    }
}

/// Paints what they are made of.
pub(crate) fn paint(on: &mut Draw<'_>) {
    for (stuff, colours, long) in [
        (Stuff::Russet, [0x8a3f1c, 0x6b2e14, 0xa85a2a], 7),
        (Stuff::Ruff, [0xd9c48f, 0xb59d66, 0xeadcb0], 6),
        (Stuff::Carved, [0x8a5a34, 0x5e3a20, 0xa87443], 11),
        (Stuff::CarvedRuff, [0xa8763f, 0x74492a, 0xc49355], 16),
    ] {
        on(Layer::Sight(stuff), &|p| fur(p, colours, long));
    }
    on(Layer::Sight(Stuff::PinkSkin), &|p| {
        p.each(|x, y| {
            Some(if (x * 5 + y * 9) % 19 < 2 {
                0xd2989e
            } else {
                0xe8b4b8
            })
        });
    });
    on(Layer::Sight(Stuff::CarvedLeaf), &|p| {
        p.each(|x, y| {
            // Narrow at both ends.
            let wide = 15.5
                * (((y as f32 + 1.0) / 33.0) * std::f32::consts::PI)
                    .sin()
                    .powf(0.6);
            let far = (x as f32 - 15.5).abs();
            (far < wide).then_some(match far as i32 {
                0 => 0x5e3a20,
                _ if (y + far as i32) % 6 == 0 => 0x74492a,
                _ => 0xb98a52,
            })
        });
    });
}

/// A Lonllow: a palm with wide leaves, and two bunches of blue fruits below them.
pub(crate) fn lonllow(p: &mut Page<'_>) {
    for y in 12..32 {
        let half = 1 + (y - 10) / 9;
        p.block(15 - half, y, 15 + half, y, 0x6f9a45);
        p.block(15 - half, y, 15 - half, y, 0x8fb85a);
        p.block(15 + half, y, 15 + half, y, 0x4c6e34);
        if y % 5 == 1 {
            p.block(15 - half, y, 15 + half, y, 0x4c6e34);
        }
    }
    // Each leaf as far as it reaches, how much it rises and how much it hangs.
    for (far, rise, hang) in [
        (-15, 5, 9),
        (15, 6, 10),
        (-14, 9, 5),
        (14, 10, 5),
        (-9, 12, 3),
        (8, 13, 3),
        (-11, 2, 11),
        (11, 2, 12),
    ] {
        let steps = 24;
        for n in 0..=steps {
            let on = n as f32 / steps as f32;
            let x = 15.0 + far as f32 * on;
            let y = 12.0 - rise as f32 * (on * 2.4).min(1.0) * (2.0 - (on * 2.4).min(1.0)) * 0.95
                + hang as f32 * on * on * on;
            let thick = (2.6 * (on * std::f32::consts::PI).sin()).max(0.4) as i32;
            let (x, y) = (x as i32, y as i32);
            p.block(x, y, x, y + thick, 0x3e8948);
            p.block(x, y, x, y, 0x7ac05a);
            if n % 5 == 3 {
                p.block(x, y + 1, x, y + thick, 0x2f6a34);
            }
        }
    }
    for (x, y) in [(11, 14), (18, 14)] {
        p.block(x, y, x + 2, y + 5, 0x5a93c0);
        p.block(x, y, x, y + 4, 0x9cc8ea);
        p.block(x + 1, y + 2, x + 1, y + 2, 0x2f5f8a);
        p.block(x + 2, y + 4, x + 2, y + 4, 0x2f5f8a);
        p.block(x + 1, y + 6, x + 1, y + 6, 0x8fd8f0);
    }
}
