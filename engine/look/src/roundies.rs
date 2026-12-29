//! How a White Roundie is built, after the World Lore's picture of one: a dark seal with a pale belly, an orange collar,
//! and striped tendrils that hang from it.

use crate::{
    Layer, Mesh,
    animals::{fur, swing},
    mesh::Own,
    sights::Stuff,
    textures::Draw,
};

const FUR: Layer = Layer::Sight(Stuff::RoundieFur);
const BELLY: Layer = Layer::Sight(Stuff::RoundieBelly);
const COLLAR: Layer = Layer::Sight(Stuff::RoundieCollar);
/// How much smaller the females are: 4.1 metres in the picture, and the males 4.6.
const FEMALE: f32 = 0.89;

impl Mesh {
    /// One that lies on its belly with its head up, or that swims. It is as long as in the picture, and with its head up it
    /// is as high as a person.
    pub(crate) fn roundie(
        &mut self,
        own: &Own,
        step: Option<f32>,
        [male, swims]: [bool; 2],
        near: bool,
    ) {
        let k = if male { 1.0 } else { FEMALE };
        // Where the water is, everything lies so much lower.
        let sunk = if swims { 0.95 } else { 0.0 };
        let nod = 0.05 * swing(step, 0.0);
        let at = |u: f32, y: f32, v: f32| own.spot(u * k, ((y - sunk) * k).max(0.0), v * k);
        let up = |low: f32, high: f32| [low, high].map(|y| ((y - sunk) * k).max(0.0));
        let half = |w: f32, d: f32| [w * k, d * k];
        if !swims {
            // The body gets thinner towards the tail: dark above, and pale below.
            for (v, w, d, low, high) in [(1.45, 0.3, 0.6, 0.3, 0.52), (0.7, 0.5, 0.58, 0.5, 0.88)] {
                let m = [0.0, v * k];
                self.oblong(own, m, half(w, d), up(0.0, low), BELLY, 1.2);
                self.oblong(own, m, half(w + 0.02, d + 0.02), up(low, high), FUR, 1.2);
            }
            // The two halves of the tail lie flat in the sand, and one of them beats a little.
            for side in [-1.0, 1.0] {
                let root = at(side * 0.12, 0.2, 1.95);
                let beat = if side > 0.0 { 2.0 * nod.max(0.0) } else { 0.0 };
                let end = at(side * 0.62, 0.14 + beat, 2.75);
                self.beam(root, end, 0.26 * k, BELLY);
                let tip = at(side * 0.95, 0.1 + 1.6 * beat, 2.95);
                self.beam(end, tip, 0.18 * k, FUR);
            }
        } else {
            // Only its back shows.
            self.oblong(
                own,
                [0.0, 0.75 * k],
                half(0.36, 0.8),
                up(0.95, 1.12),
                FUR,
                1.2,
            );
        }
        // The chest leans up to the collar.
        self.beam(at(0.0, 0.46, 0.2), at(0.0, 0.96, -0.6), 0.88 * k, BELLY);
        self.beam(at(0.0, 0.7, 0.5), at(0.0, 1.22, -0.38), 0.95 * k, FUR);
        self.beam(
            at(0.0, 1.1, -0.45),
            at(0.0, 1.34 + nod, -0.7),
            0.78 * k,
            COLLAR,
        );
        if !swims {
            // The end of the chest, which one would see into from behind.
            self.oblong(
                own,
                [0.0, 0.36 * k],
                half(0.45, 0.24),
                up(0.6, 1.12),
                FUR,
                1.2,
            );
        }
        // The head.
        let head = [0.0, -0.92 * k];
        let low = 1.24 + nod;
        self.oblong(own, head, half(0.38, 0.38), up(low, low + 0.66), FUR, 1.2);
        self.oblong(
            own,
            head,
            half(0.27, 0.28),
            up(low + 0.66, low + 0.78),
            FUR,
            1.2,
        );
        let face = [(-0.36, 0.02), (0.36, 0.02), (0.36, 0.66), (-0.36, 0.66)];
        let face = face.map(|(u, y)| {
            let turned = [u / 0.72 + 0.5, 1.0 - (y - 0.02) / 0.64];
            (at(u, low + y, -1.31), turned)
        });
        self.quad(face, Layer::Sight(Stuff::RoundieFace), 1.0);
        if !near {
            return;
        }
        for side in [-1.0, 1.0] {
            // The flippers hold it up, or paddle.
            if !swims {
                let elbow = at(side * 0.72, 0.42, -0.32);
                self.beam(at(side * 0.4, 0.85, -0.3), elbow, 0.3 * k, FUR);
                self.beam(elbow, at(side * 1.12, 0.1, 0.0), 0.2 * k, FUR);
            }
            for n in 0..5u8 {
                let n = f32::from(n);
                let sway = 0.05 * swing(step, n * 0.17);
                let root = at(side * 0.38, 1.3 - 0.07 * n, -0.72 + 0.12 * n);
                let bend = at(side * (0.66 + 0.05 * n), 0.98 - 0.08 * n, -0.7 + 0.2 * n);
                let end = at(
                    side * (0.74 + 0.08 * n) + sway,
                    (0.5 - 0.06 * n).max(0.06),
                    -0.74 + 0.27 * n + sway,
                );
                let tendril = Layer::Sight(Stuff::Tendril);
                self.beam(root, bend, 0.055 * k, tendril);
                self.beam(bend, end, 0.045 * k, tendril);
            }
        }
    }
}

/// Paints what they are made of, in the colours of the World Lore's own picture.
pub(crate) fn paint(on: &mut Draw<'_>) {
    on(FUR, &|p| fur(p, [0x5b5b60, 0x47474d, 0x707077], 7));
    on(BELLY, &|p| fur(p, [0xd9d5cd, 0xb8aa98, 0xefece6], 8));
    on(COLLAR, &|p| fur(p, [0xb56a35, 0x8a4c24, 0xd98d4e], 5));
    on(Layer::Sight(Stuff::Tendril), &|p| {
        p.each(|_, y| Some(if y % 8 < 5 { 0x34373c } else { 0xd98d4e }));
    });
    on(Layer::Sight(Stuff::RoundieFace), &|p| {
        fur(p, [0x5b5b60, 0x4e4e54, 0x68686e], 9);
        p.block(7, 10, 9, 13, 0x101014);
        p.block(22, 10, 24, 13, 0x101014);
        p.block(8, 10, 8, 10, 0xffffff);
        p.block(23, 10, 23, 10, 0xffffff);
        // A pale nose, a black tip to it, a smile and whiskers.
        p.block(10, 17, 21, 24, 0x7b7b82);
        p.block(14, 16, 17, 18, 0x101014);
        p.block(15, 19, 16, 22, 0x101014);
        for (x, y) in [(12, 21), (13, 22), (14, 23), (17, 23), (18, 22), (19, 21)] {
            p.block(x, y, x, y, 0x101014);
        }
        for y in [18, 21] {
            p.block(3, y, 8, y, 0xb9b9c0);
            p.block(23, y, 28, y, 0xb9b9c0);
        }
    });
}
