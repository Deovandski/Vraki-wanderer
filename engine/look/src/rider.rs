//! What one sees of oneself: the hands in front, the feet when one looks down, and the Big Winga that one rides.
//!
//! Whoever walks here is Deovandski, in the yellow robe with the blue pattern that the pixel Deo of his website wears.
//! Only the colours are from there (`src/components/reusable/pixel-deo/sprite.ts` in Deovandski/deovandski).

use crate::mesh::paint_of;
use crate::{Camera, Layer, Mesh, Vertex};
use std::f32::consts::TAU;

const SKIN: u32 = 0xf0c8a8;
const ROBE: u32 = 0xf5c518;
const PATTERN: u32 = 0x2f5fbf;
const HEM: u32 = 0xffffff;
const BOOTS: u32 = 0xd99a08;

/// The feathers of a Big Winga, after its picture in the World Lore.
const BLUE: u32 = 0x2c50cc;
const SKY_BLUE: u32 = 0x3a7ad8;
const DEEP_BLUE: u32 = 0x24389a;
const RED: u32 = 0xc84a35;
const YELLOW: u32 = 0xf2e08a;
const CREST: u32 = 0xe8604c;
const BEAK: u32 = 0x3c3a40;
const BLACK: u32 = 0x18161c;
const FACE: u32 = 0xf4f4f4;
const LEGS: u32 = 0xc08a50;
const STRAP: u32 = 0x7a4a2c;
const SEAT: u32 = 0x34383e;

/// Somebody, as they see themselves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Myself {
    /// How often both feet have made a step.
    pub steps: f32,
    /// How fast one goes, from 0 (standing) to 1.
    pub pace: f32,
    /// What one rides, if one does.
    pub ridden: Option<Ridden>,
}

/// A Big Winga under its rider.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ridden {
    /// Which way it points: 0 is north, clockwise, in radians.
    pub heading: f32,
    /// How often its wings have beaten.
    pub beat: f32,
    /// How hard they beat, from 0 to 1.
    pub effort: f32,
    /// How far they are spread, from 0 (folded) to 1.
    pub spread: f32,
}

/// Three numbers: to the right, up and ahead.
type Spot = [f32; 3];

/// Where something is that moves with the eyes: its own directions, and how large it is made.
struct Frame {
    eye: [f32; 3],
    ahead: [f32; 2],
    /// How much a metre ahead lifts it: the camera slides its picture up and down, and what one holds goes with it.
    lean: f32,
    size: f32,
}

impl Frame {
    fn new(eye: [f32; 3], yaw: f32, lean: f32, size: f32) -> Frame {
        let (s, c) = yaw.sin_cos();
        Frame {
            eye,
            ahead: [s, -c],
            lean,
            size,
        }
    }

    fn at(&self, [r, u, f]: Spot) -> [f32; 3] {
        let [r, u, f] = [r, u, f].map(|v| v * self.size);
        let [a, b] = self.ahead;
        [
            self.eye[0] + a * f - b * r,
            self.eye[1] + u + self.lean * f,
            self.eye[2] + b * f + a * r,
        ]
    }
}

fn less([a, b, c]: Spot, [x, y, z]: Spot) -> Spot {
    [a - x, b - y, c - z]
}

fn cross([a, b, c]: Spot, [x, y, z]: Spot) -> Spot {
    [b * z - c * y, c * x - a * z, a * y - b * x]
}

fn unit(v: Spot) -> Spot {
    let long = v[0].hypot(v[1]).hypot(v[2]).max(1e-6);
    v.map(|k| k / long)
}

fn mix(a: Spot, b: Spot, t: f32) -> Spot {
    [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t)
}

/// What is being built, and where.
struct Builder<'a> {
    mesh: &'a mut Mesh,
    frame: Frame,
}

impl Builder<'_> {
    /// A flat piece of one colour. One sees it from both sides, and it is brighter the more it lies.
    fn piece(&mut self, q: [Spot; 4], colour: u32) {
        let way = unit(cross(less(q[2], q[0]), less(q[3], q[1])));
        let shade = 0.74 + 0.26 * way[1].abs();
        let paint = paint_of([(colour >> 16) as u8, (colour >> 8) as u8, colour as u8]);
        for k in [0, 1, 2, 0, 2, 3] {
            self.mesh.corners.push(Vertex {
                at: self.frame.at(q[k]),
                uv: [q[k][0] + q[k][1], q[k][2]].map(|v| v * 0.6),
                side: 0.0,
                layer: Layer::Grain.index() as u8,
                shade,
                paint,
            });
        }
    }

    /// Something long from one spot to another, as thick as it says at each end: sideways, and the other way.
    fn limb(&mut self, a: Spot, b: Spot, thick: [[f32; 2]; 2], colour: u32) {
        let way = unit(less(b, a));
        let hint = if way[1].abs() > 0.95 {
            [0.0, 0.0, 1.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let side = unit(cross(way, hint));
        let up = cross(side, way);
        let ring = |m: Spot, [w, h]: [f32; 2]| {
            [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                .map(|(i, j)| [0, 1, 2].map(|k| m[k] + side[k] * i * w / 2.0 + up[k] * j * h / 2.0))
        };
        let (p, q) = (ring(a, thick[0]), ring(b, thick[1]));
        for k in 0..4 {
            let l = (k + 1) % 4;
            self.piece([p[k], p[l], q[l], q[k]], colour);
        }
        self.piece(p, colour);
        self.piece(q, colour);
    }

    /// Something round, by its rings from the back to the front: how far ahead, how high, half its width, half its
    /// height, and its colour as far as the next one.
    fn round(&mut self, rings: &[([f32; 4], u32)]) {
        const SIDES: usize = 10;
        let spot = |[f, u, w, h]: [f32; 4], k: usize| {
            let (s, c) = (k as f32 / SIDES as f32 * TAU).sin_cos();
            [s * w, u + c * h, f]
        };
        // Every ring has rows of feathers that end in points.
        const ROWS: usize = 3;
        for pair in rings.windows(2) {
            let ((a, colour), (b, _)) = (pair[0], pair[1]);
            let part = |n: usize, k: usize| {
                // Where two rings meet, no row may leave a gap.
                let point = if k % 2 == 1 && n > 0 && n < ROWS {
                    0.45
                } else {
                    0.0
                };
                let t = (n as f32 + point) / ROWS as f32;
                [0, 1, 2, 3].map(|i| a[i] + (b[i] - a[i]) * t)
            };
            let dark = |v: u32| v - v / 8;
            let other =
                dark(colour >> 16) << 16 | dark(colour >> 8 & 255) << 8 | dark(colour & 255);
            for n in 0..ROWS {
                for k in 0..SIDES {
                    let q = [(n, k), (n, k + 1), (n + 1, k + 1), (n + 1, k)];
                    let row = if n % 2 == 0 { colour } else { other };
                    self.piece(q.map(|(n, k)| spot(part(n, k), k)), row);
                }
            }
        }
    }

    /// An arm in the yellow sleeve, with its hand.
    fn arm(&mut self, elbow: Spot, hand: Spot, thick: f32) {
        let wrist = mix(elbow, hand, 0.82);
        self.limb(elbow, wrist, [[thick * 1.25; 2], [thick * 1.05; 2]], ROBE);
        // The blue of the pattern: a band around the sleeve, and its seam.
        for (t, wide, colour) in [(0.35, 1.22, PATTERN), (0.93, 1.12, HEM)] {
            let (a, b) = (mix(elbow, wrist, t), mix(elbow, wrist, t + 0.07));
            self.limb(a, b, [[thick * wide; 2]; 2], colour);
        }
        let end = mix(elbow, hand, 1.04);
        self.limb(wrist, end, [[thick * 0.7, thick * 0.6]; 2], SKIN);
        // The thumb, on the inner side.
        let inside = if hand[0] > 0.0 { -1.0 } else { 1.0 };
        let thumb = |t: f32| {
            let p = mix(elbow, hand, t);
            [p[0] + inside * thick * 0.42, p[1] + thick * 0.18, p[2]]
        };
        self.limb(thumb(0.9), thumb(1.05), [[thick * 0.25; 2]; 2], SKIN);
    }

    /// The hands of somebody on foot, low in the corners of what they see.
    fn hands(&mut self, me: &Myself, shape: f32) {
        // Half of what one sees from side to side, at one metre. On a narrow screen the hands come closer.
        let wide = Camera::HALF * shape.min(2.1);
        for side in [-1.0, 1.0] {
            let swing = (me.steps * TAU).sin() * side * me.pace;
            let hand = [
                side * wide * 0.56,
                -0.262 + 0.05 * swing.abs(),
                0.86 + 0.1 * swing,
            ];
            let elbow = [side * (wide * 0.52 + 0.1), -0.46, 0.44];
            self.arm(elbow, hand, 0.13);
        }
    }

    /// The hem of the robe and the boots under it.
    fn feet(&mut self, me: &Myself) {
        const HIP: f32 = -0.62;
        const LOW: f32 = -1.02;
        let sway = 0.03 * (me.steps * TAU).sin() * me.pace;
        let around = |k: usize, u: f32, r: f32, f: f32| {
            let a = (k as f32 / 6.0 - 0.5) * 2.6;
            [a.sin() * r + sway * (HIP - u), u, f + a.cos() * r * 0.8]
        };
        for k in 0..6 {
            let band = |[u, r]: [f32; 2], [v, s]: [f32; 2]| {
                [
                    around(k, u, r, 0.3),
                    around(k + 1, u, r, 0.3),
                    around(k + 1, v, s, 0.3),
                    around(k, v, s, 0.3),
                ]
            };
            self.piece(band([HIP, 0.24], [LOW + 0.09, 0.41]), ROBE);
            self.piece(
                band([LOW + 0.09, 0.41], [LOW, 0.43]),
                if k % 2 == 0 { HEM } else { PATTERN },
            );
        }
        for side in [-1.0, 1.0] {
            let step = me.steps * TAU + if side > 0.0 { 0.0 } else { TAU / 2.0 };
            let f = 0.74 + 0.27 * step.sin() * me.pace;
            let u = -1.3 + 0.1 * step.cos().max(0.0) * me.pace;
            let r = side * 0.15;
            self.limb(
                [r, LOW, 0.55],
                [r, u + 0.08, f - 0.05],
                [[0.13; 2]; 2],
                ROBE,
            );
            self.limb(
                [r, u, f - 0.12],
                [r, u, f + 0.24],
                [[0.17, 0.14], [0.15, 0.1]],
                BOOTS,
            );
        }
    }

    /// The rider's lap, legs and hands on the reins, seen from their own eyes.
    fn rider(&mut self) {
        let hold = [0.17, -0.335, 0.9];
        for side in [-1.0, 1.0] {
            let at = |[r, u, f]: Spot| [side * r, u, f];
            let (hip, knee, foot) = ([0.2, -0.78, 0.1], [0.5, -0.82, 0.78], [0.74, -1.32, 0.98]);
            self.limb(at(hip), at(knee), [[0.34, 0.26], [0.3, 0.24]], ROBE);
            self.limb(at(knee), at(foot), [[0.3, 0.26], [0.32, 0.28]], ROBE);
            let hem = mix(knee, foot, 0.86);
            self.limb(at(hem), at(foot), [[0.35, 0.31]; 2], HEM);
            self.limb(
                at([0.74, -1.4, 0.94]),
                at([0.76, -1.42, 1.3]),
                [[0.17, 0.15], [0.15, 0.1]],
                BOOTS,
            );
            self.arm(at([0.42, -0.62, 0.36]), at(hold), 0.105);
            // The rein, from the hand to the beak.
            self.limb(
                at([0.15, -0.35, 0.94]),
                at([0.36, -0.78, 2.35]),
                [[0.035; 2]; 2],
                STRAP,
            );
        }
        self.limb(
            [-0.19, -0.345, 0.92],
            [0.19, -0.345, 0.92],
            [[0.035; 2]; 2],
            STRAP,
        );
        // The seat has a back, as the guard's in the picture.
        self.limb(
            [0.0, -1.0, -0.3],
            [0.0, -0.42, -0.5],
            [[0.62, 0.09]; 2],
            SEAT,
        );
    }

    /// The Big Winga: everything but its wings.
    fn bird(&mut self, w: &Ridden) {
        self.round(&[
            ([-2.0, -1.2, 0.02, 0.02], DEEP_BLUE),
            ([-1.5, -1.22, 0.34, 0.24], BLUE),
            ([-0.7, -1.32, 0.56, 0.44], BLUE),
            ([0.3, -1.38, 0.66, 0.5], SKY_BLUE),
            ([0.95, -1.28, 0.56, 0.5], BLUE),
            ([1.45, -1.02, 0.4, 0.42], BLUE),
            ([1.75, -0.86, 0.35, 0.38], SKY_BLUE),
            ([2.1, -0.76, 0.37, 0.37], SKY_BLUE),
            ([2.4, -0.78, 0.33, 0.34], SKY_BLUE),
            ([2.62, -0.84, 0.2, 0.24], SKY_BLUE),
            ([2.66, -0.86, 0.02, 0.02], SKY_BLUE),
        ]);
        // The beak goes down at its end.
        self.limb(
            [0.0, -0.8, 2.5],
            [0.0, -0.9, 2.86],
            [[0.3, 0.36], [0.2, 0.28]],
            BEAK,
        );
        self.limb(
            [0.0, -0.9, 2.86],
            [0.0, -1.2, 2.98],
            [[0.2, 0.26], [0.05, 0.05]],
            BEAK,
        );
        for side in [-1.0, 1.0] {
            // The white face with its black marks, and the eye.
            let face = |r: f32, u: f32, f: f32| [side * r, u, f];
            self.piece(
                [
                    face(0.385, -0.62, 1.98),
                    face(0.365, -0.6, 2.38),
                    face(0.36, -0.98, 2.42),
                    face(0.39, -0.98, 2.04),
                ],
                FACE,
            );
            self.limb(
                face(0.36, -0.7, 2.16),
                face(0.4, -0.7, 2.16),
                [[0.1; 2]; 2],
                BLACK,
            );
            self.limb(
                face(0.385, -0.86, 2.08),
                face(0.375, -0.84, 2.36),
                [[0.03; 2]; 2],
                BLACK,
            );
            // Its legs: under it on the ground, and behind it in the air.
            let down = 1.0 - w.spread;
            let claw = mix([side * 0.3, -1.72, -1.2], [side * 0.3, -2.26, 0.35], down);
            let hip = [side * 0.3, -1.7, -0.1];
            self.limb(hip, claw, [[0.24; 2], [0.1; 2]], YELLOW);
            for toe in [-0.12, 0.0, 0.12] {
                let tip = [
                    claw[0] + toe,
                    claw[1] - 0.02 - 0.1 * w.spread,
                    claw[2] + if w.spread < 0.5 { 0.3 } else { -0.25 },
                ];
                self.limb(claw, tip, [[0.07; 2], [0.04; 2]], LEGS);
            }
        }
        // The crest lies back in the wind.
        let up = 0.16 * (1.0 - w.spread);
        let crest: [(f32, f32, f32); 4] = [
            (2.3, -0.44, 0.05),
            (2.02, -0.32 + up, 0.11),
            (1.7, -0.27 + 2.0 * up, 0.1),
            (1.4, -0.3 + 3.0 * up, 0.01),
        ];
        for pair in crest.windows(2) {
            let ((f, u, w), (g, v, x)) = (pair[0], pair[1]);
            self.piece([[-w, u, f], [w, u, f], [x, v, g], [-x, v, g]], CREST);
            self.piece(
                [[0.0, u, f], [0.0, u - w, f], [0.0, v - x, g], [0.0, v, g]],
                RED,
            );
        }
        // The long feathers of the tail.
        let open = 0.5 + 0.5 * w.spread;
        for n in -3i32..=3 {
            let a = n as f32 * 0.11 * open;
            let long = 2.9 - 0.18 * n.unsigned_abs() as f32;
            let tip = |r: f32| {
                [
                    a.sin() * long + r,
                    -1.24 - 0.12 * long,
                    -1.4 - a.cos() * long,
                ]
            };
            let root = n as f32 * 0.09;
            let colour = if n % 2 == 0 { YELLOW } else { SKY_BLUE };
            let back = [[root - 0.08, -1.2, -1.4], [root + 0.08, -1.2, -1.4]];
            self.piece([back[0], back[1], tip(0.13), tip(-0.13)], colour);
        }
    }

    /// One wing: feathers in rows, each with its own colours, on an arm that bends as it beats.
    fn wing(&mut self, w: &Ridden, side: f32) {
        /// How long it is, and in how many feathers.
        const LONG: f32 = 3.4;
        const FEATHERS: usize = 11;
        // The rows from the front to the back: how far that one begins, and its colour. As in the picture, blue ends in
        // yellow and red, again and again.
        const ROWS: [(f32, u32); 9] = [
            (0.0, SKY_BLUE),
            (0.17, RED),
            (0.25, BLUE),
            (0.42, YELLOW),
            (0.5, RED),
            (0.6, BLUE),
            (0.78, YELLOW),
            (0.87, RED),
            (1.0, RED),
        ];
        let part = |n: usize| n as f32 / (2 * FEATHERS) as f32;
        // The arm: a wave that runs out to the tip.
        let mut arm = [[0.5, -1.08, 0.0]; 2 * FEATHERS + 1];
        for n in 1..arm.len() {
            let s = part(n);
            let angle = 0.14 + (0.3 + 0.5 * w.effort) * (w.beat * TAU - 1.25 * s).sin() - 0.12 * s;
            let step = LONG / (2 * FEATHERS) as f32;
            arm[n] = [
                arm[n - 1][0] + angle.cos() * step,
                arm[n - 1][1] + angle.sin() * step,
                0.0,
            ];
        }
        let spot = |n: usize, v: f32| -> Spot {
            let s = part(n);
            // The front edge goes ahead to the wrist and back to the tip.
            let front =
                1.7 + 0.75 * (s * 2.6).min(1.0) - 1.5 * ((s - 0.45).max(0.0) / 0.55).powf(1.4);
            // Every other corner lies between two feathers.
            let tip = if n % 2 == 1 { 0.18 + 0.3 * s } else { 0.0 };
            let deep = 2.05 - 0.5 * s + tip;
            let open = [side * arm[n][0], arm[n][1] - 0.1 * v * v, front - deep * v];
            // Folded, it lies along the side of the body.
            let shut = [
                side * (0.64 - 0.1 * s),
                -1.0 - 0.75 * v * (1.0 - 0.5 * s),
                1.0 - 2.9 * s - 0.5 * v,
            ];
            mix(shut, open, w.spread)
        };
        for n in 0..2 * FEATHERS {
            for pair in ROWS.windows(2) {
                let ((from, colour), (to, _)) = (pair[0], pair[1]);
                // The rows end in points too.
                let edge = |v: f32, n: usize| {
                    if v > 0.0 && v < 1.0 && n % 2 == 1 {
                        v + 0.045
                    } else {
                        v
                    }
                };
                self.piece(
                    [
                        spot(n, edge(from, n)),
                        spot(n + 1, edge(from, n + 1)),
                        spot(n + 1, edge(to, n + 1)),
                        spot(n, edge(to, n)),
                    ],
                    colour,
                );
            }
        }
    }
}

impl Mesh {
    /// Adds what one sees of oneself through this camera.
    pub fn myself(&mut self, me: &Myself, camera: &Camera) {
        let mut build = |yaw: f32, lean: f32, size: f32, what: &dyn Fn(&mut Builder<'_>)| {
            let frame = Frame::new(camera.eye, yaw, lean, size);
            what(&mut Builder { mesh: self, frame });
        };
        if let Some(w) = &me.ridden {
            build(w.heading, 0.0, 1.0, &|b| {
                b.bird(w);
                b.wing(w, -1.0);
                b.wing(w, 1.0);
                b.rider();
            });
            return;
        }
        // Small and close to the eyes, which looks the same as large and farther away, but reaches into no wall.
        const SIZE: f32 = 0.34;
        build(camera.yaw, camera.pitch * Camera::HALF, SIZE, &|b| {
            b.hands(me, camera.shape);
        });
        build(camera.yaw, 0.0, SIZE, &|b| b.feet(me));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HERE: Camera = Camera {
        eye: [10.0, 1.7, 20.0],
        yaw: 0.7,
        pitch: 0.0,
        shape: 1.6,
        far: 100.0,
    };

    fn mesh(ridden: Option<Ridden>, camera: &Camera) -> Mesh {
        let mut mesh = Mesh::default();
        let me = Myself {
            steps: 0.3,
            pace: 1.0,
            ridden,
        };
        mesh.myself(&me, camera);
        mesh
    }

    #[test]
    fn hands_and_feet_reach_into_no_wall() {
        for v in mesh(None, &HERE).corners {
            let far = (v.at[0] - HERE.eye[0]).hypot(v.at[2] - HERE.eye[2]);
            // As much room as a walker has.
            assert!(far < 0.44, "{far} m away");
            assert!(v.at[1] > 0.5, "and not into the ground");
        }
    }

    #[test]
    fn one_sees_the_hands_ahead_and_the_feet_when_one_looks_down() {
        // How many corners are in the picture.
        let seen = |camera: &Camera| {
            let (ahead, right) = camera.ways();
            let mesh = mesh(None, camera);
            let inside = |v: &&Vertex| {
                let d = [0, 1, 2].map(|k| v.at[k] - camera.eye[k]);
                let deep = d[0] * ahead[0] + d[2] * ahead[1];
                let x = (d[0] * right[0] + d[2] * right[1]) / deep / Camera::HALF / camera.shape;
                let y = d[1] / deep / Camera::HALF - camera.pitch;
                deep > Camera::NEAR && x.abs() < 1.0 && y.abs() < 1.0
            };
            let boots = paint_of([0xd9, 0x9a, 0x08]);
            let all: Vec<_> = mesh.corners.iter().filter(inside).collect();
            let feet = all.iter().filter(|v| v.paint == boots).count();
            (all.len() - feet, feet)
        };
        let (hands, feet) = seen(&HERE);
        assert!(hands > 20 && feet == 0, "{hands} {feet}");
        let down = Camera {
            pitch: -2.4,
            ..HERE
        };
        assert!(seen(&down).1 > 10, "{:?}", seen(&down));
    }

    #[test]
    fn a_big_winga_is_as_large_as_the_lore_says() {
        // On its feet, with its rider's eyes 2.3 m high.
        let camera = Camera {
            eye: [0.0, 2.3, 0.0],
            yaw: 0.0,
            ..HERE
        };
        let ridden = Ridden {
            heading: 0.0,
            beat: 0.0,
            effort: 0.0,
            spread: 0.0,
        };
        let low = |m: &Mesh| m.corners.iter().map(|v| v.at[1]).fold(9.0, f32::min);
        let stands = mesh(Some(ridden), &camera);
        assert!((-0.05..0.1).contains(&low(&stands)), "{}", low(&stands));
        // In the air its wings are wider than two houses' doors, and they move.
        let wide = |beat: f32| {
            let flies = Ridden {
                beat,
                spread: 1.0,
                effort: 1.0,
                ..ridden
            };
            let m = mesh(Some(flies), &camera);
            let x = m.corners.iter().map(|v| v.at[0]).fold(0.0, f32::max);
            let tip = m.corners.iter().max_by(|a, b| a.at[0].total_cmp(&b.at[0]));
            (x, tip.unwrap().at[1])
        };
        assert!((2.9..4.2).contains(&wide(0.0).0), "{:?}", wide(0.0));
        assert!((wide(0.25).1 - wide(0.75).1).abs() > 2.0);
    }
}
