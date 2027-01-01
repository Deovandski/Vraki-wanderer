//! What one sees of oneself: the hands in front, the feet when one looks down, and the Big Winga that one rides.
//!
//! Whoever walks here is Deovandski, in the yellow robe with the blue pattern that the pixel Deo of his website wears.
//! Only the colours are from there (`src/components/reusable/pixel-deo/sprite.ts` in Deovandski/deovandski).

use crate::mesh::paint_of;
use crate::{Camera, Layer, Mesh, Vertex};
use atlas::{Hinge, Model};
use std::f32::consts::TAU;
use town::Steed;

const SKIN: u32 = 0xf0c8a8;
const ROBE: u32 = 0xf5c518;
const PATTERN: u32 = 0x2f5fbf;
const HEM: u32 = 0xffffff;
const BOOTS: u32 = 0xd99a08;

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

/// How the creature under its rider moves.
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

    /// The rider's lap, legs and arms, seen from their own eyes. The reins are in their hands.
    fn rider(&mut self, hold: Spot) {
        for side in [-1.0, 1.0] {
            let at = |[r, u, f]: Spot| [side * r, u, f];
            let [hip, knee, foot] = [[0.13, -0.7, 0.05], [0.33, -0.66, 0.5], [0.42, -0.84, 0.9]];
            self.limb(at(hip), at(knee), [[0.24, 0.2], [0.2, 0.18]], ROBE);
            self.limb(at(knee), at(foot), [[0.2, 0.18], [0.22, 0.2]], ROBE);
            let hem = mix(knee, foot, 0.86);
            self.limb(at(hem), at(foot), [[0.25, 0.23]; 2], HEM);
            let [r, u, f] = foot;
            self.limb(
                at([r, u - 0.06, f - 0.04]),
                at([r + 0.02, u - 0.08, f + 0.2]),
                [[0.13, 0.12], [0.11, 0.08]],
                BOOTS,
            );
            self.arm(at([0.27, -0.62, 0.08]), at(hold), 0.085);
        }
    }

    /// A model of the Atlas around the eyes of its rider, who are at `seat` in it. `bend` moves its spots, by the part
    /// that they are in.
    fn model(&mut self, model: &Model, seat: Spot, bend: &dyn Fn(&str, Spot) -> Spot) {
        let ends = model.parts.iter().skip(1).map(|(_, n)| *n);
        let ends = ends.chain([model.corners.len()]);
        for ((id, from), to) in model.parts.iter().zip(ends) {
            if id.starts_with(BEHIND) {
                continue;
            }
            for t in model.corners[*from..to].as_chunks::<3>().0 {
                let q = t.map(|c| bend(id, c.at));
                // A wing turns, and its light with it.
                let way = unit(cross(less(q[1], q[0]), less(q[2], q[0])));
                let shade = 0.78 + 0.2 * way[1];
                for (c, [x, y, z]) in t.iter().zip(q) {
                    self.mesh.corners.push(Vertex {
                        // glTF has the front of a model at +z and its left side at +x.
                        at: self.frame.at([-(x - seat[0]), y - seat[1], z - seat[2]]),
                        uv: [c.at[0] + c.at[1], c.at[2]].map(|v| v / 3.0),
                        side: 0.0,
                        layer: Layer::Grain.index() as u8,
                        shade,
                        paint: paint_of(c.colour),
                    });
                }
            }
        }
    }

    /// The creature that one rides, with its seat, and oneself on it. It lies level on the ground too: one sits behind
    /// its neck, and while it stands up straight one sees nothing else.
    fn steed(&mut self, steed: &Steed, w: &Ridden, eyes: f32) {
        let (model, gear) = (steed.model.light(), steed.gear.light());
        // The eyes are over the seat.
        let back = ends(gear, "cushion").map_or(0.0, |[low, high]| (low[2] + high[2]) / 2.0);
        let seat = [0.0, eyes, back];
        self.model(gear, seat, &|_, at| at);
        let beats: Vec<_> = steed.wings().iter().map(|h| Beat::of(h, w)).collect();
        let crest = ends(model, CREST);
        self.model(model, seat, &|id, at| {
            if let (Some(crest), true) = (crest, id.starts_with(CREST)) {
                return laid_back(at, crest);
            }
            let mut wings = beats.iter().filter(|b| id.starts_with(b.parts));
            wings.next().map_or(at, |b| b.bend(at))
        });
        let hold = ends(gear, "rein-hands").map_or([0.1, -0.35, 0.42], |[_, high]| {
            [high[0], high[1] - eyes, high[2] - back]
        });
        self.rider(hold);
    }
}

/// The back of the seat is a hand's breadth behind the eyes and as high as they are. Whoever looks around would see it
/// and nothing else, so it isn't painted.
const BEHIND: &str = "back";

/// How the ids of the parts of a crest begin.
const CREST: &str = "head-crest";

/// The wind lays a crest back, or its rider would see nothing but that. It turns around its foot, at the front.
fn laid_back(at: Spot, [low, high]: [Spot; 2]) -> Spot {
    const BACK: f32 = 0.95;
    let foot = [0.0, low[1] + 0.06, high[2]];
    let (s, c) = BACK.sin_cos();
    let [x, up, ahead] = less(at, foot);
    [
        x,
        foot[1] + up * c + ahead * s,
        foot[2] + ahead * c - up * s,
    ]
}

/// The lowest and the highest corner of some parts of a model.
fn ends(model: &Model, id: &str) -> Option<[Spot; 2]> {
    model.part(id).fold(None, |ends, c| {
        let [low, high] = ends.unwrap_or([c.at; 2]);
        Some([
            [0, 1, 2].map(|k| low[k].min(c.at[k])),
            [0, 1, 2].map(|k| high[k].max(c.at[k])),
        ])
    })
}

/// How a wing is bent at one moment of its beat: a wave that runs out to its tip.
struct Beat<'a> {
    parts: &'a str,
    at: Spot,
    /// The spots along its arm, from where it turns outwards: how far out and how high, and the angle there.
    arm: [[f32; 3]; Beat::STEPS + 1],
    /// How far it is spread.
    spread: f32,
}

impl Beat<'_> {
    const STEPS: usize = 16;
    /// Longer than any wing.
    const LONG: f32 = 4.0;

    fn of<'a>(hinge: &'a Hinge, w: &Ridden) -> Beat<'a> {
        let angle =
            |s: f32| 0.14 + (0.3 + 0.5 * w.effort) * (w.beat * TAU - 1.25 * s).sin() - 0.12 * s;
        let mut arm = [[0.0, 0.0, angle(0.0)]; Beat::STEPS + 1];
        let step = Beat::LONG / Beat::STEPS as f32;
        for n in 1..arm.len() {
            let [out, up, _] = arm[n - 1];
            let a = angle(n as f32 * step / 3.4);
            arm[n] = [out + a.cos() * step, up + a.sin() * step, a];
        }
        Beat {
            parts: &hinge.parts,
            at: hinge.at,
            arm,
            spread: w.spread,
        }
    }

    fn bend(&self, spot: Spot) -> Spot {
        let side = self.at[0].signum();
        let [x, up, ahead] = less(spot, self.at);
        let far = (x * side).max(0.0) / Beat::LONG * Beat::STEPS as f32;
        let n = (far as usize).min(Beat::STEPS - 1);
        let [out, rise, angle] = mix(self.arm[n], self.arm[n + 1], far - n as f32);
        let (s, c) = angle.sin_cos();
        let (out, rise) = (out + (x * side).min(0.0) - s * up, rise + c * up);
        let open = [side * out, rise, ahead];
        // Folded, it lies along the side of the body, with its front edge up.
        let down = 1.0 - ahead;
        let shut = [
            side * (0.3 - 0.06 * out - 0.04 * down),
            0.1 - 0.34 * down,
            0.6 - 0.8 * out - 0.25 * down,
        ];
        let [x, y, z] = mix(shut, open, self.spread);
        [self.at[0] + x, self.at[1] + y, self.at[2] + z]
    }
}

impl Mesh {
    /// Adds what one sees of oneself through this camera.
    ///
    /// `steed` is what one rides, if one does and it is there.
    pub fn myself(&mut self, me: &Myself, steed: Option<&Steed>, camera: &Camera) {
        let mut build = |yaw: f32, lean: f32, size: f32, what: &dyn Fn(&mut Builder<'_>)| {
            let frame = Frame::new(camera.eye, yaw, lean, size);
            what(&mut Builder { mesh: self, frame });
        };
        if let Some(w) = &me.ridden {
            if let Some(steed) = steed {
                let eyes = steed.creature.is("eyes").unwrap_or(0.0) as f32;
                build(w.heading, 0.0, 1.0, &|b| b.steed(steed, w, eyes));
            }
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
    use std::sync::Arc;
    use town::{BIG_WINGA, Shape};

    const HERE: Camera = Camera {
        eye: [10.0, 1.7, 20.0],
        yaw: 0.7,
        pitch: 0.0,
        shape: 1.6,
        far: 100.0,
        quality: crate::Quality::USUAL,
    };

    fn bird() -> Steed {
        let read = |file: &str| {
            std::fs::read(format!(
                "{}/../../atlas/models/{file}",
                env!("CARGO_MANIFEST_DIR")
            ))
            .unwrap()
        };
        let text = String::from_utf8(read("creatures.json")).unwrap();
        let creatures = atlas::Creatures::read("creatures", &text).unwrap();
        let shape = |id: &str| {
            Arc::new(Shape {
                id: id.into(),
                model: Model::read(id, &read(&format!("made/{id}.light.glb"))).unwrap(),
                light: None,
                solid: None,
            })
        };
        Steed {
            creature: creatures.of(BIG_WINGA).unwrap().clone(),
            model: shape("big-winga-flying"),
            gear: shape("big-winga-seat-flying"),
        }
    }

    fn mesh(ridden: Option<Ridden>, camera: &Camera) -> Mesh {
        let mut mesh = Mesh::default();
        let me = Myself {
            steps: 0.3,
            pace: 1.0,
            ridden,
        };
        mesh.myself(&me, Some(&bird()), camera);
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
    fn a_big_winga_is_as_large_as_the_atlas_says() {
        // On the ground, with its rider's eyes 2.3 m high.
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
        assert!((0.0..0.5).contains(&low(&stands)), "{}", low(&stands));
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
