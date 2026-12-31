//! How a Benti is built: a ball of blue feathers with black wool around it.
//!
//! "A puffy black and blue bird like it looks nearly perfect round with a small beak (it has weird shaped feathers like
//! it's normal feathers inside but outside it has this wool like thing coming out" (Deovandski, 2026-12-31). The rest is
//! this engine's idea, until the Atlas has a model: a blue face that the wool leaves free, a golden beak, and grey feet.

use crate::{Layer, Mesh, animals::swing, mesh::Own, sights::Stuff, textures::Draw};
use std::f32::consts::{PI, TAU};
use town::{BENTI, Beast};

/// Nearer than this one sees its locks and its eyes, in metres.
const CLOSE: f32 = 16.0;
/// Farther away than this nobody makes one out. Before that it gets smaller, so that none is gone at once.
const SEEN: f32 = 75.0;

impl Mesh {
    /// A ball, `n` pieces around and half as many up. Without `face`, it is open in front, a little over its middle.
    fn ball(
        &mut self,
        own: &Own,
        [y, r]: [f32; 2],
        n: u8,
        layer: Layer,
        [times, up]: [f32; 2],
        face: bool,
    ) {
        let rings = n / 2;
        let at = |k: u8, j: u8| {
            let (a, b) = (
                f32::from(k) / f32::from(n) * TAU,
                f32::from(j) / f32::from(rings) * PI,
            );
            let flat = b.sin() * r;
            let uv = [
                f32::from(k) / f32::from(n) * times,
                f32::from(j) / f32::from(rings) * up,
            ];
            // It begins at the back, so that its seam is there.
            let (s, c) = a.sin_cos();
            (own.spot(s * flat, y + b.cos() * r, c * flat), uv)
        };
        for j in 0..rings {
            // The sky lights its back, and the ground its belly.
            let shade = 1.0 - 0.42 * (f32::from(j) + 0.5) / f32::from(rings);
            for k in 0..n {
                let ahead = (f32::from(k) + 0.5) / f32::from(n) - 0.5;
                let height = (f32::from(j) + 0.5) / f32::from(rings);
                if !face && ahead.abs() < 0.13 && (0.25..0.6).contains(&height) {
                    continue;
                }
                let q = [at(k, j), at(k + 1, j), at(k + 1, j + 1), at(k, j + 1)];
                self.quad(q, layer, shade);
            }
        }
    }

    /// One Benti, so far from the eye.
    pub(crate) fn benti(&mut self, own: &Own, b: &Beast, far: f32) {
        let feathers = Layer::Sight(Stuff::BentiFeathers);
        let wool = Layer::Sight(Stuff::BentiWool);
        let lock = Layer::Sight(Stuff::BentiLock);
        if far > SEEN {
            return;
        }
        let r = BENTI / 2.0 * ((SEEN - far) / 15.0).min(1.0);
        // A ball on two short feet. In the air it pulls them in.
        let leg = if b.step.is_some() { 0.0 } else { 0.03 };
        let y = b.high + leg + 0.86 * r;
        if far > CLOSE {
            self.ball(own, [y, 0.8 * r], 6, feathers, [1.0, 1.0], true);
            self.ball(own, [y, 0.95 * r], 6, wool, [2.0, 1.0], false);
            return;
        }
        self.ball(own, [y, 0.8 * r], 10, feathers, [3.0, 1.5], true);
        self.ball(own, [y, 0.87 * r], 12, wool, [6.0, 3.0], false);
        // The wool comes out in locks all around, each of two crossed pieces, so that one sees it from everywhere.
        const LOCKS: u8 = 40;
        for k in 0..LOCKS {
            // As even as the seeds of a sunflower.
            let part = (f32::from(k) + 0.5) / f32::from(LOCKS);
            let (up, a) = (1.0 - 2.0 * part, f32::from(k) * 2.399_963);
            let flat = (1.0 - up * up).sqrt();
            let out = [a.sin() * flat, up, a.cos() * flat];
            // Its face stays free, and it sits on its belly.
            if (out[2] < -0.6 && (-0.45..0.66).contains(&up)) || up < -0.7 {
                continue;
            }
            let long = 1.06 + 0.04 * f32::from(k % 3);
            let around = [a.cos(), 0.0, -a.sin()];
            let over = [-a.sin() * up, flat, -a.cos() * up];
            for side in [around, over] {
                let on = |f: f32, s: f32| {
                    // Somewhat bent down, as wool hangs.
                    let sink = 0.4 * (f - 0.7).max(0.0);
                    let [u, v, w] = [0, 1, 2].map(|k| (out[k] * f + side[k] * 0.27 * s) * r);
                    own.spot(u, y + v - sink * r, w)
                };
                self.quad(
                    [
                        (on(0.7, -1.0), [0.0, 1.0]),
                        (on(0.7, 1.0), [1.0, 1.0]),
                        (on(long, 1.0), [1.0, 0.0]),
                        (on(long, -1.0), [0.0, 0.0]),
                    ],
                    lock,
                    0.8 + 0.2 * up,
                );
            }
        }
        // One colour, without a pattern.
        let plain = |p: [[f32; 3]; 4]| p.map(|q| (q, [0.5, 0.5]));
        // A beak, small and golden, of an upper and a lower half.
        let gold = Layer::Sight(Stuff::Gold);
        let tip = own.spot(0.0, y + 0.04 * r, -1.08 * r);
        let root = |u: f32, up: f32| own.spot(u * r, y + up * r, -0.76 * r);
        let [left, right] = [root(-0.13, 0.1), root(0.13, 0.1)];
        for (end, shade) in [(root(0.0, 0.24), 1.0), (root(0.0, 0.0), 0.7)] {
            self.quad(plain([left, end, tip, tip]), gold, shade);
            self.quad(plain([end, right, tip, tip]), gold, 0.92 * shade);
        }
        for side in [-1.0, 1.0] {
            // An eye that lies on its face, and looks ahead and a little to its side.
            let eye = |u: f32, up: f32, v: f32| own.spot(side * u * r, y + up * r, v * r);
            self.quad(
                [
                    (eye(0.16, 0.56, -0.7), [0.0, 0.0]),
                    (eye(0.5, 0.56, -0.54), [1.0, 0.0]),
                    (eye(0.52, 0.2, -0.65), [1.0, 1.0]),
                    (eye(0.18, 0.2, -0.82), [0.0, 1.0]),
                ],
                Layer::Sight(Stuff::BentiEye),
                1.0,
            );
            if leg > 0.0 {
                let foot = own.spot(side * 0.3 * r, b.high + 0.004, -0.15 * r);
                let hip = own.spot(side * 0.26 * r, y - 0.6 * r, 0.0);
                self.beam(hip, foot, 0.012, Layer::Stone);
                for toe in [-0.14, 0.0, 0.14] {
                    let end = own.spot((side * 0.32 + toe) * r, b.high + 0.004, -0.46 * r);
                    self.beam(foot, end, 0.01, Layer::Stone);
                }
            }
            // Its wings: out in the air, and folded where it sits.
            let wing = |[u, up, v]: [f32; 3]| own.spot(side * u * r, y + up * r, v * r);
            let ends = if b.step.is_some() {
                let up = 0.9 * swing(b.step, 0.0);
                [
                    [0.6, 0.3, -0.3],
                    [2.2, 0.15 + up, -0.25],
                    [1.9, up, 0.65],
                    [0.62, 0.1, 0.7],
                ]
            } else {
                [
                    [0.84, 0.3, -0.3],
                    [0.86, 0.2, 0.45],
                    [0.72, -0.42, 0.95],
                    [0.98, -0.3, 0.0],
                ]
            };
            let uv = [[0.0, 0.0], [0.6, 0.0], [0.6, 1.0], [0.0, 1.0]];
            self.quad([0, 1, 2, 3].map(|k| (wing(ends[k]), uv[k])), feathers, 0.92);
        }
        // A short tail that looks out of the wool.
        self.quad(
            [
                (own.spot(-0.2 * r, y - 0.1 * r, 0.7 * r), [0.0, 0.0]),
                (own.spot(0.2 * r, y - 0.1 * r, 0.7 * r), [0.4, 0.0]),
                (own.spot(0.28 * r, y + 0.02 * r, 1.5 * r), [0.4, 1.0]),
                (own.spot(-0.28 * r, y + 0.02 * r, 1.5 * r), [0.0, 1.0]),
            ],
            feathers,
            0.9,
        );
    }
}

/// Paints what they are made of.
pub(crate) fn paint(on: &mut Draw<'_>) {
    const BLACK: [u32; 3] = [0x15161f, 0x222538, 0x31407a];
    // Feathers that lie over each other like the tiles of a roof.
    on(Layer::Sight(Stuff::BentiFeathers), &|p| {
        p.each(|x, y| {
            let row = y / 4;
            let along = (x + (row % 2) * 4).rem_euclid(8);
            let low = y % 4;
            let edge = match low {
                3 => (2..=5).contains(&along),
                2 => along == 1 || along == 6,
                _ => along == 0 || along == 7,
            };
            Some(if edge {
                0x163a8c
            } else if low == 0 && (3..=4).contains(&along) {
                0x6fb4ff
            } else {
                0x2f72e4
            })
        });
    });
    // An eye: black, in a white ring, with the sky in it.
    on(Layer::Sight(Stuff::BentiEye), &|p| {
        p.each(|x, y| {
            let far = (x as f32 - 15.5).hypot(y as f32 - 15.5);
            let sky = (x as f32 - 11.0).hypot(y as f32 - 10.5) < 3.2;
            match far {
                f if f > 15.5 => None,
                f if f > 11.5 => Some(0xf4f6fa),
                _ if sky => Some(0xffffff),
                _ => Some(0x0b0c12),
            }
        });
    });
    // Curls, with gaps between them.
    on(Layer::Sight(Stuff::BentiWool), &|p| {
        p.each(|x, y| {
            let row = y / 8;
            let (u, v) = (
                (x + row % 2 * 5).rem_euclid(11) as f32 - 5.0,
                y.rem_euclid(8) as f32 - 3.5,
            );
            match u.hypot(v) {
                f if f > 4.4 => None,
                f if f > 3.0 => Some(BLACK[0]),
                f if f > 1.6 => Some(BLACK[1]),
                _ => Some(BLACK[2]),
            }
        });
    });
    // A lock: a soft, round end, with a few hairs that stand out of it.
    on(Layer::Sight(Stuff::BentiLock), &|p| {
        p.each(|x, y| {
            let (u, v) = (x as f32 - 15.5, y as f32 - 16.0);
            let round = if v < 0.0 {
                u.hypot(v)
            } else {
                u.abs() + 0.25 * v
            };
            let edge = 12.0 + 2.6 * (u.atan2(-v) * 5.0).sin();
            (round < edge).then_some(match (round / edge, (x + 2 * y) % 7) {
                (f, _) if f > 0.82 => BLACK[2],
                (_, 0) => BLACK[2],
                (f, _) if f > 0.5 => BLACK[1],
                _ => BLACK[0],
            })
        });
    });
}
