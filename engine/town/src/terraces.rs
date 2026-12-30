//! A town that is cut into a mountain like steps: Gandew.
//!
//! The Atlas draws it from the front, "as a mountainside: up is higher, not north". The World Lore says what one would see
//! from above: "near 90-degree steps cut into the mountain, each one a massive circle around it", and "there is no way to
//! connect the three tiers from the outside" (Kingdoms.md). So each step the Atlas draws is raised as a whole ring around
//! the mountain. How wide it is drawn is how wide the ring is, and where something stands from left to right says how far
//! around the ring it stands. The front looks south.
//!
//! The steps lie hundreds of metres above each other. Nobody sees one from another, so all of them lie at the same height
//! here, each with the mountain on its inner side and nothing but air beyond its edge. The way from one to another leads
//! through the halls inside the mountain (`halls.rs`).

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
const WALL: f32 = 42.0;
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
                }
            })
            .filter(|r| r.inner() > DEEP)
            .collect();
        found.sort_by(|a, b| b.front.total_cmp(&a.front));
        found.truncate(MOST);
        if found.is_empty() {
            return None;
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

    /// Which part of the town a spot is in, of those that can't see each other: a step, or the hall behind one.
    pub fn part(&self, p: V2) -> usize {
        halls::hall_at(p).map_or_else(|| self.level(p), |hall| MOST + hall)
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
        let circle = |far: f32| -> Vec<V2> {
            (0..=180)
                .map(|k| around(far, k as f32 / 180.0 * TAU))
                .collect()
        };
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

/// The mountain behind a step, the ways into it, and the low wall at the edge.
fn wall_in(r: &mut Raising<'_>, ring: &Ring, source: SourceId, cold: bool) {
    let label = &r.source_of(source).label;
    let rock = r.rule(
        None,
        label,
        "the mountain",
        "a wall behind the whole step, 42 metres high, and the slope above it",
    );
    let edge = r.rule(
        None,
        label,
        "a low wall",
        "all along the edge of the step, so that nobody falls",
    );
    let mut stand = |stand: Stand, far: f32, turn: f32, size: [f32; 3], source: SourceId| {
        let [x, z] = around(far, turn);
        r.things.push(Thing {
            stand,
            x,
            z,
            w: size[0],
            d: size[1],
            // Its front looks away from the mountain.
            turn: turn.sin().atan2(-turn.cos()),
            high: size[2],
            source,
            lot: None,
        });
    };
    let mut all_around = |what: Stand, far: f32, wide: f32, deep: f32, high: f32, source| {
        let n = (TAU * far / wide).ceil();
        let w = 2.0 * far * (TAU / 2.0 / n).tan() + 0.4;
        for k in 0..n as u32 {
            // Half a piece aside, so that the front has the middle of one.
            stand(what, far, k as f32 / n * TAU, [w, deep, high], source);
        }
    };
    let crag = Stand::Crag { cold };
    all_around(crag, ring.inner() - 2.0, 20.0, 4.0, WALL, rock);
    all_around(Stand::Rampart, ring.r - 1.0, 12.0, 0.8, 1.1, edge);
    for turn in DOORS.map(f32::to_radians) {
        let size = [10.0, 2.4, 8.4];
        stand(Stand::MountainDoor, ring.inner() + 1.2, turn, size, source);
    }
}
