//! A town that is cut into a mountain like steps: Gandew.
//!
//! The Atlas draws it from the front, "as a mountainside: up is higher, not north". The World Lore says what one would see
//! from above: "near 90-degree steps cut into the mountain, each one a massive circle around it", and "there is no way to
//! connect the three tiers from the outside" (Kingdoms.md). So each step the Atlas draws is raised as a whole ring around
//! the mountain. How wide it is drawn is how wide the ring is, and where something stands from left to right says how far
//! around the ring it stands. The front looks south.
//!
//! Each step is built on level ground like any other town, and [`Terraces::rise`] says how much higher it really lies. The
//! mountain between the steps and around them is the land's (`land/src/steps.rs`), which reads [`Ledge`] for it. On foot
//! the way from one step to another leads through the halls inside the mountain (`halls.rs`).

use crate::geometry::V2;
use crate::ground::Kind;
use crate::halls;
use crate::raise::{Mark, Raising, Street};
use crate::thing::{SourceId, Stand, Thing};
use atlas::{Layout, Part, Point};
use std::f32::consts::TAU;

/// How deep a step is cut into the mountain, in metres. The drawing leaves it open.
const DEEP: f32 = 112.0;
/// How high the wall behind a step is, before the mountain leans back.
pub const WALL: f32 = 42.0;
/// How far the level top of that wall goes back into the mountain.
const SHOULDER: f32 = 50.0;
/// How far the rock falls away at least under the edge of a step.
pub const BRINK: f32 = 12.0;
/// The Atlas's heights are a tenth as high here, as all of the land is.
const TENTH: f64 = 0.1;
/// Where the ways into the mountain are, in degrees around from the front.
pub(crate) const DOORS: [f32; 4] = [0.0, 65.0, 180.0, -65.0];
/// The most steps a mountain has here.
const MOST: usize = 3;

/// One step: a ring around the mountain.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Ring {
    /// How far its edge is from the middle of the mountain, in metres.
    r: f32,
    /// The middle of the drawing of it, in the layout's units.
    middle: f64,
    /// How high in the drawing its edge is at the front and at the sides.
    front: f64,
    side: f64,
    /// How high it lies, as the Atlas has it.
    height: f64,
    /// How much higher it lies here than the lowest one, in metres.
    up: f32,
}

/// What of a step the mountain around it has to know: how far its parts are from the middle of the mountain, and how much
/// higher it lies than the lowest one. All in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ledge {
    /// Where the level top of the wall behind it begins.
    pub shoulder: f32,
    /// Where that wall stands.
    pub wall: f32,
    /// Where it ends.
    pub edge: f32,
    /// How high it lies.
    pub up: f32,
}

/// The steps of a mountain, the lowest first, and how to get from the drawing to them and back.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Terraces {
    rings: [Ring; MOST],
    count: usize,
    metres: f64,
}

impl Ring {
    /// The middle of the step.
    fn street(&self) -> f32 {
        self.r - DEEP / 2.0
    }

    /// Where the mountain begins.
    pub fn inner(&self) -> f32 {
        self.r - DEEP
    }
}

/// A spot around the mountain: how far from its middle, and how far around from the front.
pub(crate) fn around(r: f32, turn: f32) -> V2 {
    let (s, c) = turn.sin_cos();
    [r * s, r * c]
}

impl Terraces {
    /// Reads the steps of a layout that is drawn from the front, or nothing when it has none.
    pub fn read(layout: &Layout, metres: f64) -> Option<Terraces> {
        let mut found: Vec<Ring> = layout
            .districts
            .iter()
            .filter(|d| d.kind == "level" && d.points.len() > 2)
            .map(|d| {
                let by = |a: &&Point, b: &&Point| a[0].total_cmp(&b[0]);
                let left = d.points.iter().min_by(by).copied().unwrap_or_default();
                let right = d.points.iter().max_by(by).copied().unwrap_or_default();
                Ring {
                    r: ((right[0] - left[0]) / 2.0 * metres) as f32,
                    middle: (left[0] + right[0]) / 2.0,
                    front: d.points.iter().map(|p| p[1]).fold(f64::MIN, f64::max),
                    side: (left[1] + right[1]) / 2.0,
                    height: d.height.unwrap_or(0.0),
                    up: 0.0,
                }
            })
            .filter(|r| r.inner() > DEEP)
            .collect();
        found.sort_by(|a, b| b.front.total_cmp(&a.front));
        found.truncate(MOST);
        if found.is_empty() {
            return None;
        }
        // As much higher as the Atlas says, and never so little that the wall behind the step below has no room.
        for n in 1..found.len() {
            let told = (found[n].height - found[0].height) * TENTH;
            found[n].up = (told as f32).max(found[n - 1].up + WALL + BRINK);
        }
        let mut rings = [Ring::default(); MOST];
        rings[..found.len()].copy_from_slice(&found);
        Some(Terraces {
            rings,
            count: found.len(),
            metres,
        })
    }

    fn all(&self) -> &[Ring] {
        &self.rings[..self.count]
    }

    /// How far from the middle of the mountain the lowest step ends.
    pub fn reach(&self) -> f32 {
        self.all().iter().map(|r| r.r).fold(0.0, f32::max)
    }

    /// Which step a spot is on, or nearest to.
    pub fn level(&self, p: V2) -> usize {
        let far = p[0].hypot(p[1]);
        let off = |n: &usize| (self.rings[*n].street() - far).abs();
        (0..self.count)
            .min_by(|a, b| off(a).total_cmp(&off(b)))
            .unwrap_or(0)
    }

    /// Every step, the lowest first, as the mountain around them needs it.
    pub fn ledges(&self) -> impl Iterator<Item = Ledge> {
        self.all().iter().map(|r| Ledge {
            shoulder: r.inner() - SHOULDER,
            wall: r.inner(),
            edge: r.r,
            up: r.up,
        })
    }

    /// How much higher the ground is here than on the lowest step. The halls lie as low as that.
    pub fn rise(&self, p: V2) -> f32 {
        // The wall itself stands on its step.
        const THICK: f32 = 3.0;
        if halls::hall_at(p).is_some() {
            return 0.0;
        }
        let ring = &self.rings[self.level(p)];
        let behind = p[0].hypot(p[1]) < ring.inner() - THICK;
        ring.up + if behind { WALL } else { 0.0 }
    }

    /// How far one step lies above another, in metres.
    pub fn between(&self, a: usize, b: usize) -> f32 {
        ((self.rings[a].front - self.rings[b].front).abs() * self.metres) as f32
    }

    /// Where something in the drawing stands: in the middle of its step.
    pub fn ground(&self, [x, y]: Point) -> V2 {
        let place = |r: &Ring| {
            let u = (x - r.middle) * self.metres / f64::from(r.r);
            let front = u.clamp(-0.98, 0.98).asin();
            // The middle of the step lies a little above its edge in the drawing.
            let drawn = r.side + (r.front - r.side) * front.cos() - 7.0;
            let past = (u.abs() - 1.0).max(0.0) * 100.0;
            ((y - drawn).abs() + past, around(r.street(), front as f32))
        };
        self.all()
            .iter()
            .map(place)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map_or([0.0, 0.0], |b| b.1)
    }

    /// Where a spot is in the drawing. What is behind the mountain comes out behind it.
    ///
    /// A hall is drawn right behind the front door of its step.
    pub fn layout(&self, p: V2) -> Point {
        let [x, z] = match halls::hall_at(p) {
            Some(n) if n < self.count => around(self.rings[n].inner() - 30.0, 0.0),
            _ => p,
        };
        let r = &self.rings[self.level([x, z])];
        let far = f64::from(x.hypot(z).max(1e-3));
        let (sin, cos) = (f64::from(x) / far, f64::from(z) / far);
        let in_from_edge = (f64::from(r.r) - far) / self.metres;
        [
            r.middle + sin * far / self.metres,
            r.side + (r.front - r.side) * cos - in_from_edge,
        ]
    }

    /// The same way around, but at the edge of the step.
    pub fn edge(&self, p: V2) -> V2 {
        around(self.rings[self.level(p)].r - 4.0, p[0].atan2(p[1]))
    }

    /// The same way around, but against the mountain.
    pub fn wall(&self, p: V2, off: f32) -> V2 {
        around(self.rings[self.level(p)].inner() + off, p[0].atan2(p[1]))
    }

    /// Before the nearest way into the mountain.
    pub fn door(&self, p: V2) -> V2 {
        let here = p[0].atan2(p[1]);
        let off = |a: &f32| ((a - here).sin().atan2((a - here).cos())).abs();
        let turn = DOORS
            .map(f32::to_radians)
            .into_iter()
            .min_by(|a, b| off(a).total_cmp(&off(b)))
            .unwrap_or(0.0);
        around(self.rings[self.level(p)].inner() + 5.0, turn)
    }
}

/// Cuts the steps into the mountain, and says where one is on each of them.
pub(crate) fn cut(r: &mut Raising<'_>, t: &Terraces) -> Vec<Mark> {
    r.ground.kinds.fill(Kind::Air);
    let layout = r.layout;
    let mut marks = vec![];
    let mut steps = vec![];
    for (n, ring) in t.all().iter().enumerate() {
        let on = |p: &[Point]| p.iter().map(|p| p[1]).fold(f64::MIN, f64::max);
        let near = |y: f64| {
            let off = |k: &usize| (t.rings[*k].front - y).abs();
            (0..t.count).min_by(|a, b| off(a).total_cmp(&off(b))) == Some(n)
        };
        let Some(level) = layout
            .districts
            .iter()
            .find(|d| d.kind == "level" && near(on(&d.points)))
        else {
            continue;
        };
        let name = level.name.as_deref();
        let source = r.item(Part::Districts, &level.id, "level", name, &level.origin);
        // Snow lies on the highest step alone.
        let cold = n + 1 == t.count && t.count > 1;
        let floor = if cold { Kind::Snow } else { Kind::RedStone };
        r.lay_line(source, &circle(ring.street()), DEEP / 2.0, floor, &|_| true);
        for turn in DOORS.map(f32::to_radians) {
            let way = [around(ring.inner(), turn), around(ring.r - 3.0, turn)];
            let half = if turn == 0.0 { 13.0 } else { 4.0 };
            let square = if cold { Kind::Paving } else { Kind::Street };
            r.lay_line(source, &way, half, square, &|k| k != Kind::Air);
        }
        for w in layout.ways.iter().filter(|w| near(on(&w.points))) {
            let street = r.item(Part::Ways, &w.id, &w.kind, w.name.as_deref(), &w.origin);
            r.streets.push(Street {
                surface: None,
                middle: 0.0,
                id: w.id.clone(),
                kind: w.kind.clone(),
                line: circle(ring.street()),
                half: 4.0,
                source: street,
            });
        }
        wall_in(r, ring, source, cold);
        steps.push(halls::Step {
            ring,
            id: &level.id,
            name: name.unwrap_or("level"),
        });
        let door = around(ring.inner() + 5.0, 0.0);
        marks.push(Mark {
            id: level.id.clone(),
            name: name.unwrap_or("level").into(),
            kind: "level".into(),
            at: door,
            begin: Some((around(ring.r - 9.0, 0.0), door)),
            leads: vec![],
            source,
        });
    }
    if steps.len() == t.count {
        marks.extend(halls::open(r, t, &steps));
    }
    marks
}

/// All around the mountain, so far from its middle.
fn circle(far: f32) -> Vec<V2> {
    let turn = |k: i32| k as f32 / 180.0 * TAU;
    (0..=180).map(|k| around(far, turn(k))).collect()
}

/// The level top of the wall behind every step, and the sheer rock under its edge. They come last, so that no house is
/// built up there. The top and the steps go on
/// a little beyond where the land begins, so that no cell of air is between the two.
pub(crate) fn crown(r: &mut Raising<'_>, t: &Terraces) {
    for (n, ring) in t.all().iter().enumerate() {
        let cold = n + 1 == t.count && t.count > 1;
        let (rock, floor) = if cold {
            (Kind::Snow, Kind::Snow)
        } else {
            (Kind::Mountain, Kind::RedStone)
        };
        let what = "the level top of the wall behind a step, and the sheer rock under its edge";
        let source = r.rule(None, "mountain", "the mountain", what);
        let half = SHOULDER / 2.0 + 1.0;
        let top = circle(ring.inner() + 1.0 - half);
        r.lay_line(source, &top, half, rock, &|k| k == Kind::Air);
        r.lay_line(source, &circle(ring.r), 2.5, floor, &|k| k == Kind::Air);
        let size = [20.0, 0.0, DEEPEST];
        all_around(r, Stand::Brink { cold }, ring.r - 0.6, size, source);
    }
}

/// Stands something up that looks away from the mountain.
fn stand(
    r: &mut Raising<'_>,
    what: Stand,
    [x, z]: V2,
    turn: f32,
    size: [f32; 3],
    source: SourceId,
) {
    r.things.push(Thing {
        stand: what,
        x,
        z,
        w: size[0],
        d: size[1],
        turn: turn.sin().atan2(-turn.cos()),
        high: size[2],
        source,
        lot: None,
    });
}

/// A ring of pieces about so wide, and so deep and so high.
fn all_around(
    r: &mut Raising<'_>,
    what: Stand,
    far: f32,
    [wide, deep, high]: [f32; 3],
    source: SourceId,
) {
    let n = (TAU * far / wide).ceil();
    let w = 2.0 * far * (TAU / 2.0 / n).tan() + 0.4;
    for k in 0..n as u32 {
        // Half a piece aside, so that the front has the middle of one.
        let turn = k as f32 / n * TAU;
        stand(r, what, around(far, turn), turn, [w, deep, high], source);
    }
}

/// How far down the rock under an edge goes, in metres: deeper than any land there.
const DEEPEST: f32 = 190.0;

/// The mountain behind a step, the ways into it, and the low wall at the edge.
fn wall_in(r: &mut Raising<'_>, ring: &Ring, source: SourceId, cold: bool) {
    let label = &r.source_of(source).label;
    let rock = r.rule(
        None,
        label,
        "the mountain",
        "a wall behind the whole step, 42 metres high",
    );
    let edge = r.rule(
        None,
        label,
        "a low wall",
        "all along the edge of the step, so that nobody falls",
    );
    let crag = Stand::Crag { cold };
    // It stands a little over the rock behind it, so that nobody up there falls down.
    all_around(r, crag, ring.inner() - 2.0, [20.0, 4.0, WALL + 1.1], rock);
    all_around(r, Stand::Rampart, ring.r - 1.0, [12.0, 0.8, 1.1], edge);
    for turn in DOORS.map(f32::to_radians) {
        let size = [10.0, 2.4, 8.4];
        stand(
            r,
            Stand::MountainDoor,
            around(ring.inner() + 1.2, turn),
            turn,
            size,
            source,
        );
    }
}
