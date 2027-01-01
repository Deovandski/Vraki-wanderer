//! Somebody as a model of the Atlas, with everything that they have on.
//!
//! The Atlas says what they look like, where the model bends and which of its paints somebody has in a colour of their own
//! (`bodies` in `models/made/folk.json`). This file makes it go: legs and arms swing, knees and elbows bend, and it is as
//! high as its owner. A joint that it has no word for keeps still.
//!
//! A light model has about 900 triangles, and a market can have a hundred people in sight. So only whoever is near is the
//! whole model. The others are a few boxes for each limb, and from the next street on one box, made from the model itself.

use crate::mesh::paint_of;
use crate::{Camera, Layer, Mesh, Vertex};
use atlas::{Corner, Faces, Figure, Hold, Model, On};
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};
use std::sync::Arc;
use town::{Dye, Garment, Guise, Outfit, PAINTS, Person};

/// Within so many metres one sees the whole model, and up to so many a few boxes for each limb.
const WHOLE: f32 = 13.0;
const LIMBS: f32 = 45.0;

/// What a joint does while somebody walks.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Bends {
    Hip,
    Knee,
    Shoulder,
    Elbow,
    Tail,
    Still,
}

#[derive(Debug, Clone, Copy)]
struct Joint {
    /// How high it is, and where from front to back.
    at: [f32; 2],
    bends: Bends,
    /// Half a step later for the left side.
    late: f32,
}

impl Joint {
    fn of(parts: &str, at: [f32; 3]) -> Joint {
        let lower = parts.ends_with("-lower");
        let bends = match parts.split('-').next() {
            Some("leg") if lower => Bends::Knee,
            Some("leg") => Bends::Hip,
            Some("arm") if lower => Bends::Elbow,
            Some("arm") => Bends::Shoulder,
            _ if parts.ends_with("-tail") => Bends::Tail,
            _ => Bends::Still,
        };
        Joint {
            at: [at[1], at[2]],
            bends,
            late: if parts.contains("-east") { PI } else { 0.0 },
        }
    }

    /// How far it is turned: forward is more.
    fn angle(&self, steps: Option<f32>, flies: bool) -> f32 {
        let Some(steps) = steps else {
            return match self.bends {
                Bends::Hip if flies => -0.25,
                Bends::Knee if flies => -0.5,
                _ => 0.0,
            };
        };
        let (s, c) = (steps * TAU + self.late).sin_cos();
        match self.bends {
            // Whoever flies lets their legs trail.
            Bends::Hip if flies => -0.7 + 0.08 * s,
            Bends::Knee if flies => -0.35,
            Bends::Hip => 0.5 * s,
            Bends::Knee => -0.75 * c.max(0.0),
            Bends::Shoulder => -0.42 * s,
            Bends::Elbow => 0.2 - 0.3 * s.min(0.0),
            // Up and down, but never into the ground.
            Bends::Tail => 0.08 * s - 0.1,
            Bends::Still => 0.0,
        }
    }
}

/// A corner that knows whose colour it has.
#[derive(Debug, Clone, Copy)]
struct Spot {
    at: [f32; 3],
    way: [f32; 3],
    colour: [u8; 3],
    glows: bool,
    /// Which colour of its owner's it has, and how much lighter than that one it is.
    own: Option<(u8, f32)>,
}

/// Some corners that move together.
#[derive(Debug, Clone, Default)]
struct Piece {
    spots: Vec<Spot>,
    /// The joints they hang on, from the nearest to the farthest.
    hangs: Vec<usize>,
}

/// What somebody has in their hand. It stays upright, however the arm swings.
#[derive(Debug, Clone)]
struct Tool {
    /// The spot of the hand, and the joints that it hangs on.
    at: [f32; 3],
    hangs: Vec<usize>,
    whole: Vec<Spot>,
    few: Vec<Spot>,
}

/// A model that can walk.
#[derive(Debug, Clone)]
pub struct Body {
    tools: Vec<Tool>,
    joints: Vec<Joint>,
    whole: Vec<Piece>,
    limbs: Vec<Piece>,
    few: Vec<Piece>,
    /// The spots of the feet that can touch the ground, by the piece of `whole` that they are in.
    feet: Vec<(usize, [f32; 3])>,
    high: f32,
}

/// The models of people that are loaded, by their ids: bodies with how they move, and what goes on them.
#[derive(Debug, Clone, Default)]
pub struct Bodies {
    models: HashMap<String, (Model, Option<Figure>)>,
    /// What the light models lack.
    faces: Faces,
}

impl Bodies {
    /// Nobody yet. `faces` is what the light models lack.
    pub fn new(faces: Faces) -> Bodies {
        Bodies {
            models: HashMap::new(),
            faces,
        }
    }

    /// Takes one more. `figure` is how a body moves.
    pub fn add(&mut self, id: &str, mut model: Model, figure: Option<Figure>) {
        self.faces.give(id, &mut model);
        self.models.insert(id.into(), (model, figure));
    }

    /// Somebody with everything on. Nothing until all of its models are there.
    pub(crate) fn dress(&self, outfit: &Outfit) -> Option<Body> {
        let (model, figure) = self.models.get(&outfit.model)?;
        let wears = outfit.wears.iter();
        let wears = wears.map(|w| Some((w, &self.models.get(&w.model)?.0)));
        let wears: Option<Vec<_>> = wears.collect();
        Some(Body::of(model, figure.as_ref()?, outfit, &wears?))
    }
}

/// Some corners of a model, and the joints that they hang on.
type Hung = (Vec<Spot>, Vec<usize>);

/// Something that somebody has on, with its zero at a spot of the body.
fn garment(garment: &Garment, model: &Model, at: [f32; 3], wide: f32) -> Vec<Spot> {
    let dyes: Vec<Option<Dye>> = model
        .paints
        .iter()
        .map(|p| garment.paints.iter().find(|(id, _)| id == p).map(|d| d.1))
        .collect();
    model
        .corners
        .iter()
        .map(|c| {
            let mut s = spot(c, &[]);
            s.at = [
                at[0] + c.at[0] * wide,
                at[1] + c.at[1],
                at[2] + c.at[2] * wide,
            ];
            match dyes.get(usize::from(c.paint)).copied().flatten() {
                Some(Dye::Of(colour)) => s.colour = colour,
                Some(Dye::Own(n)) => s.own = Some((n, 1.0)),
                None => {}
            }
            s
        })
        .collect()
}

impl Body {
    /// Takes a model apart, as the Atlas says that it bends, and puts on what it has on.
    fn of(model: &Model, figure: &Figure, outfit: &Outfit, wears: &[(&Garment, &Model)]) -> Body {
        let mut hinges: Vec<_> = figure.joints.iter().collect();
        // The longest first: whoever hangs on an elbow hangs on it before the shoulder.
        hinges.sort_by_key(|h| std::cmp::Reverse(h.parts.len()));
        let deep = |[x, y, z]: [f32; 3]| [x, y, z * outfit.wide];
        let joints = hinges
            .iter()
            .map(|h| Joint::of(&h.parts, deep(h.at)))
            .collect();
        let owns = owners(model, figure);
        let hung = |id: &str| -> Vec<usize> {
            let hangs = hinges.iter().enumerate();
            let hangs = hangs.filter(|(_, h)| id.starts_with(&h.parts));
            hangs.map(|(n, _)| n).collect()
        };
        let mut all: Vec<Hung> = vec![];
        let ends = model.parts.iter().skip(1).map(|(_, n)| *n);
        let ends = ends.chain([model.corners.len()]);
        for ((id, from), to) in model.parts.iter().zip(ends) {
            if outfit.hides.iter().any(|h| id.starts_with(h)) {
                continue;
            }
            let spots = model.corners[*from..to].iter().map(|c| spot(c, &owns));
            all.push((spots.collect(), hung(id)));
        }
        let mut tools = vec![];
        let nowhere = Hold {
            at: [0.0; 3],
            wide: 1.0,
        };
        let holds = figure.holds.as_ref();
        let [head, hand] = [holds.map(|h| &h.head), holds.map(|h| &h.hand)];
        let [head, hand] = [head, hand].map(|h| h.unwrap_or(&nowhere));
        for (what, model) in wears {
            match what.on {
                On::Head => all.push((garment(what, model, head.at, head.wide), hung("head"))),
                On::Body => all.push((garment(what, model, nowhere.at, nowhere.wide), vec![])),
                On::Hand => {
                    let whole = garment(what, model, nowhere.at, hand.wide);
                    tools.push(Tool {
                        at: [
                            hand.at[0] * outfit.wide,
                            hand.at[1],
                            hand.at[2] * outfit.wide,
                        ],
                        hangs: hung("arm-east-lower"),
                        few: boxes(&whole, 3),
                        whole,
                    });
                }
            }
        }
        let mut whole: Vec<Piece> = vec![];
        for (mut spots, hangs) in all {
            for s in &mut spots {
                s.at[0] *= outfit.wide;
                s.at[2] *= outfit.wide;
            }
            match whole.iter_mut().find(|p| p.hangs == hangs) {
                Some(p) => p.spots.extend(spots),
                None => whole.push(Piece { spots, hangs }),
            }
        }
        // From far away an arm is one box, however it bends.
        let mut few: Vec<Piece> = vec![];
        for p in &whole {
            let hangs: Vec<usize> = p.hangs.last().copied().into_iter().collect();
            match few.iter_mut().find(|f| f.hangs == hangs) {
                Some(f) => f.spots.extend(&p.spots),
                None => few.push(Piece {
                    spots: p.spots.clone(),
                    hangs,
                }),
            }
        }
        let boxed = |of: &[Piece], most: usize| -> Vec<Piece> {
            of.iter()
                .map(|p| Piece {
                    spots: boxes(&p.spots, if p.hangs.is_empty() { most } else { most / 2 }),
                    hangs: p.hangs.clone(),
                })
                .collect()
        };
        let mut feet = vec![];
        for (n, p) in whole.iter().enumerate() {
            let low = p.spots.iter().map(|s| s.at[1]).fold(f32::MAX, f32::min);
            // Whoever stands on the ground does it with the soles of a leg, and not with a cape.
            if low < 0.05 && p.hangs.len() > 1 {
                // Whichever way the foot is turned, one of these is its lowest spot.
                feet.extend((-3..=3i8).filter_map(|k| {
                    let (s, c) = (f32::from(k) * 0.35).sin_cos();
                    let deep = |at: &[f32; 3]| at[1] * c + at[2] * s;
                    let all = p.spots.iter().map(|s| s.at);
                    all.min_by(|a, b| deep(a).total_cmp(&deep(b)))
                        .map(|at| (n, at))
                }));
            }
        }
        Body {
            tools,
            feet,
            joints,
            limbs: boxed(&whole, 4),
            few: boxed(&few, 2),
            whole,
            high: model.bounds()[1][1].max(0.01),
        }
    }
}

/// Which colour of its owner's each paint of a model has.
fn owners(model: &Model, figure: &Figure) -> Vec<Option<(u8, f32)>> {
    let light = |paint: &str| {
        let n = model.paints.iter().position(|p| p == paint)?;
        let c = model.corners.iter().find(|c| usize::from(c.paint) == n)?;
        Some(c.colour.iter().map(|v| f32::from(*v)).sum::<f32>().max(1.0))
    };
    let own = |paint: &String| {
        PAINTS.iter().enumerate().find_map(|(n, what)| {
            let list = figure.paints.get(*what)?;
            list.contains(paint).then_some(())?;
            // The second paint of a robe stays as much lighter than the first as it was.
            let (first, this) = (light(list.first()?)?, light(paint)?);
            Some((n as u8, (this / first).clamp(0.6, 1.5)))
        })
    };
    model.paints.iter().map(own).collect()
}

fn spot(c: &Corner, owns: &[Option<(u8, f32)>]) -> Spot {
    Spot {
        at: c.at,
        way: c.way,
        colour: c.colour,
        glows: c.glows,
        own: owns.get(usize::from(c.paint)).copied().flatten(),
    }
}

/// A piece as boxes, one above the other, each in the colour that most of it has there.
fn boxes(spots: &[Spot], most: usize) -> Vec<Spot> {
    let most = most.max(1);
    let all = spots.iter().map(|s| s.at[1]);
    let low = all.clone().fold(f32::MAX, f32::min);
    let tall = (all.fold(f32::MIN, f32::max) - low).max(1e-3);
    /// How many spots are looked at on every side of a triangle.
    const FINE: usize = 4;
    // For every box: its paints with how much there is of each, and from where to where they go.
    type Part = (Spot, f32, [[f32; 3]; 2]);
    let mut cut: Vec<Vec<Part>> = vec![vec![]; most];
    for t in spots.as_chunks::<3>().0 {
        let way = |a: usize, b: usize| [0, 1, 2].map(|k| t[b].at[k] - t[a].at[k]);
        let (u, v) = (way(0, 1), way(0, 2));
        let cross = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        let skin = cross.iter().map(|v| v * v).sum::<f32>().sqrt();
        for (i, j) in (0..=FINE).flat_map(|i| (0..=FINE - i).map(move |j| (i, j))) {
            let (a, b) = (i as f32 / FINE as f32, j as f32 / FINE as f32);
            let at = [0, 1, 2].map(|k| t[0].at[k] + u[k] * a + v[k] * b);
            let up = ((at[1] - low) / tall * most as f32) as usize;
            let parts = &mut cut[up.min(most - 1)];
            let same = |p: &&mut Part| p.0.colour == t[0].colour && p.0.own == t[0].own;
            match parts.iter_mut().find(same) {
                Some((_, sum, [l, h])) => {
                    *sum += skin;
                    for k in 0..3 {
                        l[k] = l[k].min(at[k]);
                        h[k] = h[k].max(at[k]);
                    }
                }
                None => parts.push((t[0], skin, [at, at])),
            }
        }
    }
    let mut out = vec![];
    for (n, parts) in cut.iter().enumerate() {
        let Some((paint, ..)) = parts.iter().max_by(|a, b| a.1.total_cmp(&b.1)) else {
            continue;
        };
        // As wide as what is much of it, so that a feather doesn't make a wide hat.
        let whole: f32 = parts.iter().map(|p| p.1).sum();
        let much = parts.iter().filter(|p| p.1 > 0.12 * whole);
        let [mut l, mut h] = [[f32::MAX; 3], [f32::MIN; 3]];
        for (_, _, [a, b]) in much {
            for k in [0, 2] {
                l[k] = l[k].min(a[k]);
                h[k] = h[k].max(b[k]);
            }
        }
        l[1] = low + tall * n as f32 / most as f32;
        h[1] = low + tall * (n + 1) as f32 / most as f32;
        put(&mut out, paint, l, h);
    }
    out
}

fn put(out: &mut Vec<Spot>, paint: &Spot, [x0, y0, z0]: [f32; 3], [x1, y1, z1]: [f32; 3]) {
    let sides = [
        (
            [0.0, 0.0, 1.0],
            [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]],
        ),
        (
            [0.0, 0.0, -1.0],
            [[x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0]],
        ),
        (
            [1.0, 0.0, 0.0],
            [[x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1]],
        ),
        (
            [-1.0, 0.0, 0.0],
            [[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]],
        ),
        (
            [0.0, 1.0, 0.0],
            [[x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0]],
        ),
    ];
    for (way, q) in sides {
        out.extend([0, 1, 2, 0, 2, 3].map(|k| Spot {
            at: q[k],
            way,
            ..*paint
        }));
    }
}

/// Where the people are drawn from, and what they look like.
#[derive(Debug, Clone, Copy)]
pub struct Watching<'a> {
    /// The camera.
    pub camera: &'a Camera,
    /// What is loaded of the town's [`town::Town::outfits`], in the same order.
    pub bodies: &'a [Option<Arc<Body>>],
}

impl Watching<'_> {
    /// The model of somebody, once it is there.
    fn body(&self, p: &Person) -> Option<(&Body, Guise)> {
        let guise = p.build.guise?;
        let body = self.bodies.get(usize::from(guise.body))?.as_deref()?;
        Some((body, guise))
    }
}

impl Mesh {
    /// Adds somebody whose model is there, with their feet `up` metres above the ground. Says whether it was.
    pub(crate) fn somebody(&mut self, p: &Person, up: f32, see: &Watching<'_>) -> bool {
        let Some((body, guise)) = see.body(p) else {
            return false;
        };
        let c = see.camera;
        let to = [p.at[0] - c.eye[0], p.at[1] - c.eye[2]];
        let gone = to[0].hypot(to[1]).hypot(c.eye[1] - up - 1.0);
        let ahead = to[0] * c.yaw.sin() - to[1] * c.yaw.cos();
        // Whoever is behind the eye isn't in the picture.
        // Nearer than this, their coat would fill the picture.
        let near = 0.5 * p.build.high.max(1.2);
        if gone > near && ahead > -2.0 {
            let pieces = match gone {
                g if g < WHOLE => &body.whole,
                g if g < LIMBS => &body.limbs,
                _ => &body.few,
            };
            // Nobody takes a shovel to the inn.
            let tools: Vec<&[Spot]> = match gone {
                _ if p.stays && p.build.who.is_none() => vec![],
                g if g < WHOLE => body.tools.iter().map(|t| &t.whole[..]).collect(),
                g if g < LIMBS => body.tools.iter().map(|t| &t.few[..]).collect(),
                _ => vec![],
            };
            self.body(body, pieces, &tools, p, up, &guise);
        }
        true
    }

    fn body(
        &mut self,
        body: &Body,
        pieces: &[Piece],
        tools: &[&[Spot]],
        p: &Person,
        up: f32,
        guise: &Guise,
    ) {
        let size = p.build.high / body.high;
        let flies = p.build.lift > 0.0;
        let up = up + p.build.lift;
        let turns: Vec<_> = body
            .joints
            .iter()
            .map(|j| (j.at, j.angle(p.build.steps, flies).sin_cos()))
            .collect();
        let turned = |hangs: &[usize], [x, mut y, mut z]: [f32; 3]| {
            for n in hangs {
                let ([h, d], (s, c)) = turns[*n];
                (y, z) = (h + (y - h) * c + (z - d) * s, d + (z - d) * c - (y - h) * s);
            }
            [x, y, z]
        };
        // Whoever makes a long step is a little lower, so that one foot is on the ground.
        let feet = body.feet.iter();
        let low = feet.map(|(n, at)| turned(&body.whole[*n].hangs, *at)[1]);
        let low = low.reduce(f32::min).filter(|_| !flies).unwrap_or(0.0);
        let up = up - low * size;
        let [a, b] = p.way;
        let mut put = |v: &Spot, at: [f32; 3], [wx, wy, wz]: [f32; 3]| {
            let [x, y, z] = at.map(|k| k * size);
            // glTF has the front of a model at +z and its left side at +x.
            let shade = 0.8 + 0.14 * wy + 0.06 * (wz * b - wx * a);
            let own = v.own.and_then(|(n, light)| {
                let c = guise.colours[usize::from(n)]?;
                Some(c.map(|k| (f32::from(k) * light).min(255.0) as u8))
            });
            self.corners.push(Vertex {
                at: [p.at[0] + a * z + b * x, up + y, p.at[1] + b * z - a * x],
                uv: [v.at[0] + v.at[2], v.at[1]].map(|k| k / 1.5),
                side: 0.0,
                layer: if v.glows { Layer::Glow } else { Layer::Grain }.index() as u8,
                shade: if v.glows { 1.0 } else { shade.clamp(0.5, 1.0) },
                paint: paint_of(own.unwrap_or(v.colour)),
            });
        };
        for piece in pieces {
            for v in &piece.spots {
                let [wx, mut wy, mut wz] = v.way;
                for n in &piece.hangs {
                    let (_, (s, c)) = turns[*n];
                    (wy, wz) = (wy * c + wz * s, wz * c - wy * s);
                }
                put(v, turned(&piece.hangs, v.at), [wx, wy, wz]);
            }
        }
        for (tool, spots) in body.tools.iter().zip(tools) {
            let hand = turned(&tool.hangs, tool.at);
            for v in *spots {
                put(v, [0, 1, 2].map(|k| hand[k] + v.at[k]), v.way);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use atlas::Folk;
    use town::Build;

    fn made(file: &str) -> Vec<u8> {
        let made = concat!(env!("CARGO_MANIFEST_DIR"), "/../../atlas/models/made/");
        std::fs::read(format!("{made}{file}")).unwrap()
    }

    fn folk() -> Folk {
        Folk::read("folk", &String::from_utf8(made("folk.json")).unwrap()).unwrap()
    }

    fn body(folk: &Folk, id: &str) -> Arc<Body> {
        let outfit = Outfit {
            model: id.into(),
            wide: 1.0,
            hides: vec![],
            wears: vec![],
        };
        dressed(folk, &outfit)
    }

    fn dressed(folk: &Folk, outfit: &Outfit) -> Arc<Body> {
        let mut all = Bodies::default();
        for id in outfit.models() {
            let model = Model::read(id, &made(&format!("{id}.light.glb"))).unwrap();
            all.add(id, model, folk.body(id).cloned());
        }
        Arc::new(all.dress(outfit).unwrap())
    }

    const RED: [u8; 3] = [255, 0, 0];

    /// Somebody 5 metres from the eye, or farther, who looks east.
    fn seen(body: &Arc<Body>, far: f32, steps: Option<f32>) -> Mesh {
        let camera = Camera {
            eye: [0.0, 1.6, 0.0],
            yaw: 0.0,
            pitch: 0.0,
            shape: 1.6,
            far: 400.0,
            quality: crate::Quality::USUAL,
        };
        let guise = Guise {
            body: 0,
            colours: [None, None, None, Some(RED), None],
            guard: false,
        };
        let p = Person {
            at: [0.0, -far],
            way: [1.0, 0.0],
            look: 0,
            step: false,
            stays: false,
            build: Build {
                high: 3.0,
                steps,
                lift: 0.0,
                guise: Some(guise),
                who: None,
            },
        };
        let see = Watching {
            camera: &camera,
            bodies: &[Some(body.clone())],
        };
        Mesh::of_people(&[p], &see)
    }

    fn ends(mesh: &Mesh, k: usize) -> [f32; 2] {
        let all = mesh.corners.iter().map(|c| c.at[k]);
        [
            all.clone().fold(f32::MAX, f32::min),
            all.fold(f32::MIN, f32::max),
        ]
    }

    #[test]
    fn everybody_of_the_atlas_can_walk() {
        let folk = folk();
        assert!(folk.bodies.len() >= 13);
        for figure in &folk.bodies {
            let body = body(&folk, &figure.model);
            let id = &figure.model;
            let bends: Vec<Bends> = body.joints.iter().map(|j| j.bends).collect();
            for b in [Bends::Hip, Bends::Knee, Bends::Shoulder, Bends::Elbow] {
                assert_eq!(bends.iter().filter(|c| **c == b).count(), 2, "{id}: {b:?}");
            }
            // The forearm hangs on the elbow first, and then on the shoulder.
            let hangs = body.whole.iter().map(|p| p.hangs.len()).max();
            assert_eq!(hangs, Some(2), "{id}");
            for far in [5.0, 30.0, 90.0] {
                let mesh = seen(&body, far, None);
                let [low, high] = ends(&mesh, 1);
                assert!(low.abs() < 0.05, "{id} at {far}: {low}");
                assert!((high - 3.0).abs() < 0.02, "{id} at {far}: {high}");
                // The feet stay on the ground.
                for n in 0..8 {
                    let [low, _] = ends(&seen(&body, far, Some(n as f32 / 8.0)), 1);
                    assert!((-0.08..0.12).contains(&low), "{id} at {far}: {low}");
                }
            }
        }
    }

    #[test]
    fn from_farther_away_somebody_is_a_few_boxes() {
        let folk = folk();
        for figure in &folk.bodies {
            let body = body(&folk, &figure.model);
            let count = |far| seen(&body, far, Some(0.2)).triangles();
            let (near, street, far) = (count(5.0), count(30.0), count(90.0));
            let id = &figure.model;
            assert!(
                near > 600 && street <= 260 && far <= 90,
                "{id}: {near} {street} {far}"
            );
        }
    }

    #[test]
    fn legs_swing_and_clothes_have_their_owners_colour() {
        let folk = folk();
        let body = body(&folk, "wozefaries-male");
        let wide = |steps| {
            let [a, b] = ends(&seen(&body, 5.0, steps), 0);
            b - a
        };
        assert!(wide(Some(0.25)) > wide(None) + 0.4);
        for far in [5.0, 30.0, 90.0] {
            let mesh = seen(&body, far, None);
            let red = mesh
                .corners
                .iter()
                .filter(|c| c.paint == paint_of(RED))
                .count();
            assert!(red * 20 > mesh.corners.len(), "{red} corners at {far}");
        }
    }

    #[test]
    fn somebody_wears_a_hat_and_holds_a_shovel_upright() {
        let folk = folk();
        let wear = |model: &str, on, paint: &str, dye| Garment {
            model: model.into(),
            on,
            paints: vec![(paint.into(), dye)],
        };
        const BLUE: [u8; 3] = [0, 0, 255];
        let bare = Outfit {
            model: "human-sanbi-man".into(),
            wide: 1.0,
            hides: ["head-hair", "head-fringe", "head-lock"]
                .map(String::from)
                .into(),
            wears: vec![],
        };
        let full = Outfit {
            wears: vec![
                wear("hair-short", On::Head, "hair", Dye::Own(3)),
                wear("hat-straw", On::Head, "hat", Dye::Of(BLUE)),
                wear("tool-shovel", On::Hand, "", Dye::Own(0)),
            ],
            ..bare.clone()
        };
        let [bare, full] = [bare, full].map(|o| dressed(&folk, &o));
        let of = |mesh: &Mesh, colour| {
            let mut heights: Vec<f32> = vec![];
            let mine = mesh.corners.iter().filter(|c| c.paint == paint_of(colour));
            heights.extend(mine.map(|c| c.at[1]));
            heights
        };
        let near = seen(&full, 5.0, Some(0.25));
        // The hat is on the head, and the hair under it has its owner's colour.
        let hat = of(&near, BLUE);
        assert!(!hat.is_empty() && hat.iter().all(|h| *h > 2.3), "{hat:?}");
        assert!(of(&near, RED).len() > of(&seen(&bare, 5.0, Some(0.25)), RED).len());
        // The hand goes to and fro, and what is in it doesn't lean.
        let lean = |steps| {
            let [with, without] = [&full, &bare].map(|b| ends(&seen(b, 5.0, steps), 1)[1]);
            with - without
        };
        assert!((lean(Some(0.25)) - lean(None)).abs() < 0.15);
        // Whoever stands at a counter has their hands free.
        let there = full.tools.iter().map(|t| t.whole.len()).sum::<usize>();
        assert!(there > 0 && bare.tools.is_empty());
        let count = |far| seen(&full, far, None).triangles();
        assert!(
            count(30.0) <= 320 && count(90.0) <= 90,
            "{} {}",
            count(30.0),
            count(90.0)
        );
    }

    #[test]
    fn nobody_is_painted_behind_the_eye() {
        let folk = folk();
        let body = body(&folk, "guard-sanbi");
        assert_eq!(seen(&body, -9.0, None).triangles(), 0);
    }
}
