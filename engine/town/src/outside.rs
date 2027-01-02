//! Outside a town in a mountain: the front of the mountain, and the desert before it.
//!
//! The Atlas has a picture of it, drawn from the front (`drafts/sides.json`, the side `outside`): the two holes of the
//! Pathway, a wall with one door before them, a house at each end of it, statues of the beasts of the land, and the roads
//! that begin at the door. Here it lies where the map has it, right before the main door, so that the roads to other
//! places end in the open. How large everything is, the Atlas doesn't say.

use crate::cavern::{DOOR, inward};
use crate::geometry::{V2, gap, nearest_on};
use crate::ground::Kind;
use crate::lamps::HIGH as LAMP;
use crate::passage::Passage;
use crate::raise::{Mark, Raising, Street, Town};
use crate::sights::{Sight, beside};
use crate::thing::{Sprite, Stand, Thing};
use atlas::Part;

/// How far before the main door the foot of the mountain is, in metres. What is between them is rock.
pub const FOOT: f32 = 52.0;
/// How far before it the wall stands.
const WALL: f32 = 108.0;
/// How much farther than elsewhere the ground reaches there.
pub(crate) const FARTHER: f32 = 140.0;
/// How wide one piece of the mountain's front is.
pub const SLOPE: f32 = 24.0;
/// How many pieces there are to each side of the door, at most, and how far from its two ends it gets lower.
const PIECES: i8 = 44;
const LOWER: f32 = 240.0;
/// How far back the front leans, for every metre up.
pub const LEAN: f32 = 0.36;
/// How many metres one step of the Atlas's picture is: its door is 52 steps wide.
const STEP: f32 = DOOR[0] / 52.0;
/// How deep a hole reaches out of the mountain.
const MOUTH: f32 = 16.0;
/// How far before a hole the line is that one walks over.
const LINE: f32 = 0.7;
/// Half as wide as a road.
const ROAD: f32 = 4.0;
/// How long the way through the rock takes, in hours.
const THROUGH: f32 = 0.02;

/// How high the front of the mountain is, so far to the left of the door. The Atlas has its peak a little to the right,
/// and the slopes steepest there. It is higher than the roof of the cavern behind it, and runs out at its two ends.
pub fn ridge(u: f32) -> f32 {
    let far = ((u + 13.0) / 430.0).abs().min(1.0);
    let high = 92.0
        + 165.0 * (1.0 - far).powf(1.35)
        + 7.0 * (u / 37.0).sin()
        + 4.0 * (u / 13.0 + 1.0).sin();
    let t = ((f32::from(PIECES) * SLOPE - u.abs()) / LOWER).clamp(0.0, 1.0);
    high * t * t * (3.0 - 2.0 * t)
}

/// The open country before a town in a mountain.
#[derive(Debug, Clone)]
pub(crate) struct Outside {
    /// The main door.
    gate: V2,
    /// Which way it leads in.
    into: V2,
    /// Where each road to another place ends.
    ends: Vec<(String, V2)>,
}

impl Outside {
    /// How far into the mountain a spot is, counted from the main door: less than nothing before it.
    fn deep(&self, p: V2) -> f32 {
        (p[0] - self.gate[0]) * self.into[0] + (p[1] - self.gate[1]) * self.into[1]
    }

    fn holds(&self, p: V2) -> bool {
        self.deep(p) < -FOOT / 2.0
    }

    pub(crate) fn end(&self, exit: &str) -> Option<V2> {
        self.ends.iter().find(|e| e.0 == exit).map(|e| e.1)
    }
}

impl Town {
    /// The main door of a town inside a mountain, and which way it leads in.
    pub fn main_door(&self) -> Option<[V2; 2]> {
        self.outside.as_ref().map(|o| [o.gate, o.into])
    }

    /// Is this spot on the town's own ground before the mountain that it lies in?
    pub fn before_the_mountain(&self, p: V2) -> bool {
        self.outside.as_ref().is_some_and(|o| o.holds(p))
    }

    /// Where somebody or something is on the Atlas's picture of the town. That one ends at the main door.
    pub fn on_the_map(&self, p: V2) -> V2 {
        let outside = self.outside.as_ref().filter(|o| o.holds(p));
        outside.map_or(p, |o| o.gate)
    }

    /// Can one see from one spot something around another, `far` metres around it at most? The mountain hides the town
    /// from whoever is before it, and the other way round.
    pub fn hides(&self, eye: V2, m: V2, far: f32) -> bool {
        self.outside.as_ref().is_some_and(|o| {
            if self.out || o.holds(eye) {
                o.deep(m) - far > 0.0
            } else {
                o.deep(m) + far < 0.0
            }
        })
    }
}

/// Lays the country before the main door out. `door` is where that stands in the wall of the cavern.
pub(crate) fn lay(r: &mut Raising<'_>, spots: &mut Vec<Mark>, gate: V2, door: V2) {
    let sides = r.sides;
    let of = (sides.doors.iter()).find(|d| d.view == r.layout.id && d.at.is_some());
    let Some(view) = of.map(|d| d.to.clone()) else {
        return;
    };
    let points: Vec<&atlas::Dot> = sides.points.iter().filter(|p| p.view == view).collect();
    let Some(main) = points.iter().find(|p| p.kind == "gate") else {
        return;
    };
    let into = inward(gate);
    let turn = (-into[0]).atan2(into[1]);
    // To the right as one looks at the mountain, and towards it.
    let spot = |u: f32, v: f32| beside(gate, turn, -u, v);
    let mut outside = Outside {
        gate,
        into,
        ends: vec![],
    };
    for n in 0..r.ground.kinds.len() {
        if outside.deep(r.ground.spot(n)) < -FOOT {
            r.ground.kinds[n] = Kind::Desert;
        }
    }
    let ground = &r.ground;
    let (wide, long) = (ground.w as f32 * ground.cell, ground.h as f32 * ground.cell);
    let corner = [ground.x0 + wide, ground.z0 + long];
    let edges = [[ground.x0, ground.z0], corner];
    let far = edges.map(|p| -outside.deep(p)).into_iter();
    let far = far.fold(0.0, f32::max) - 14.0;

    let rock = r.rule(
        None,
        "mountain",
        "the front of the mountain",
        "the Atlas draws it from the front; how high and how wide it is, is this engine's",
    );
    let side = r.item_of_side(&view, "the front of the mountain, as the Atlas draws it");
    let pieces = ((wide.max(long) / 2.0 / SLOPE) as i8).min(PIECES);
    for n in -pieces..pieces {
        let m = beside(gate, turn, (f32::from(n) + 0.5) * SLOPE, -FOOT);
        r.sight(Sight::Slope { n }, m, [SLOPE, 3.0, 90.0], turn, rock);
    }

    // The yard between the wall and the mountain.
    let half = 100.0;
    let yard = [(-half, -FOOT), (half, -FOOT), (half, -WALL), (-half, -WALL)];
    let yard = yard.map(|(u, v)| spot(u, v));
    r.lay_area(side, &yard, Kind::Shore, &|k| !k.wet());

    // The holes: the first one is the larger.
    let town = r.layout.name.clone().unwrap_or_default();
    let arrive = beside(door, turn, 0.0, DOOR[1] / 2.0 + 5.0);
    let yaw = |way: V2| way[0].atan2(-way[1]);
    let back = into.map(|v| -v);
    let holes = points.iter().filter(|p| p.kind == "landmark");
    let mut paths = vec![];
    for (k, hole) in holes.enumerate() {
        let u = (hole.at[0] - main.at[0]) * STEP;
        let size = [[27.0, 31.0], [19.0, 24.0]][k.min(1)];
        let m = spot(u, -FOOT - MOUTH / 2.0);
        let sizes = [size[0] * 2.0, MOUTH, size[1]];
        r.sight(Sight::Hole, m, sizes, turn, side);
        r.passages.push(Passage {
            kind: "into",
            name: town.clone(),
            at: spot(u, -FOOT - MOUTH - LINE),
            way: into,
            half: size[0] * 0.8,
            to: (arrive, yaw(into)),
            hours: THROUGH,
            source: side,
        });
        let near = -FOOT - MOUTH - LINE - 2.0;
        paths.push(vec![
            spot(u, near),
            spot(u * 0.65, near - 9.0),
            spot(0.0, -WALL + 10.0),
            spot(0.0, -WALL),
        ]);
    }
    r.passages.push(Passage {
        kind: "outside",
        name: town,
        at: beside(door, turn, 0.0, DOOR[1] / 2.0 + LINE),
        way: back,
        half: 8.0,
        to: (spot(0.0, -FOOT - MOUTH - 6.0), yaw(back)),
        hours: THROUGH,
        source: side,
    });

    // The wall, and the door in it, that stands open.
    let m = spot(0.0, -WALL);
    r.sight(Sight::OpenGate, m, DOOR, turn, side);
    let post = 6.0;
    for hand in [-1.0, 1.0] {
        let u = hand * (DOOR[0] - post) / 2.0;
        let size = [post, DOOR[1], DOOR[2]];
        r.sight(Sight::GatePost, spot(u, -WALL), size, turn, side);
        let long = (half - DOOR[0] / 2.0) / 5.0;
        for n in 0..5u8 {
            let u = hand * (DOOR[0] / 2.0 + (f32::from(n) + 0.5) * long);
            r.sight(Sight::MudWall, spot(u, -WALL), [long, 2.4, 6.5], turn, side);
        }
        let size = [27.0, 11.0, 13.0];
        let m = spot(hand * (half + 11.0), -WALL);
        r.sight(Sight::Guardhouse, m, size, turn, side);
        for u in [43.0, 70.0] {
            let m = spot(hand * u, -WALL - 13.0);
            // They look along the wall, at whoever comes.
            let to = turn + hand * std::f32::consts::FRAC_PI_2;
            r.sight(Sight::MudBeast, m, [5.0, 9.5, 11.0], to, side);
        }
        for v in [9.0, 34.0, 62.0] {
            let m = spot(hand * 7.5, -WALL - v);
            r.things.push(Thing {
                stand: Stand::Sprite(Sprite::Lamp),
                x: m[0],
                z: m[1],
                w: LAMP,
                d: 0.0,
                turn: 0.0,
                high: LAMP,
                source: side,
                lot: None,
            });
        }
    }

    // The roads: each on the side of the door on which the map has it.
    let layout = r.layout;
    let mut roads = vec![];
    for e in layout.exits.iter().filter(|e| e.kind != "village") {
        let p = r.plan.ground(e.at);
        let c = turn.cos();
        let s = turn.sin();
        let u = -(p[0] - gate[0]) * c - (p[1] - gate[1]) * s;
        let u = u.clamp(-300.0, 300.0);
        let v = -far + u.abs() * 0.35;
        let line = vec![
            spot(0.0, -WALL),
            spot(u * 0.04, -WALL - 20.0),
            spot(u * 0.4, -WALL - 20.0 + (v + WALL + 20.0) * 0.35),
            spot(u, v),
        ];
        outside.ends.push((e.id.clone(), spot(u * 0.97, v + 6.0)));
        let source = r.item(Part::Exits, &e.id, &e.kind, None, &e.origin);
        roads.push((format!("{}-outside", e.id), line, source));
    }
    for (n, line) in paths.into_iter().enumerate() {
        roads.push((format!("yard-{n}"), line, side));
    }
    for (id, line, source) in roads {
        r.lay_line(source, &line, ROAD, Kind::Street, &|k| !k.wet());
        r.streets.push(Street {
            surface: None,
            middle: 0.0,
            id,
            kind: "main-street".into(),
            line,
            half: ROAD,
            source,
        });
    }
    grow(r, &outside, &spot, wide.max(long) / 2.0 - 20.0, far);
    spots.push(Mark {
        id: "main-door".into(),
        name: String::new(),
        kind: "main-door".into(),
        at: spot(0.0, -WALL - 10.0),
        begin: Some((spot(0.0, -WALL - 78.0), m)),
        leads: vec![],
        source: side,
    });
    r.outside = Some(outside);
}

/// What grows in the desert, away from the roads and from the wall.
fn grow(r: &mut Raising<'_>, o: &Outside, spot: &impl Fn(f32, f32) -> V2, wide: f32, far: f32) {
    const EVERY: f32 = 21.0;
    let source = r.rule(
        None,
        "desert",
        "a plant of the desert",
        "one chance in every square of the desert before the mountain",
    );
    let mut dice = r.dice("desert");
    let rows = ((far - FOOT) / EVERY) as i16;
    let half = (wide / EVERY) as i16;
    for j in 0..rows {
        for i in -half..half {
            let u = (f32::from(i) + dice.roll()) * EVERY;
            let v = -FOOT - 8.0 - (f32::from(j) + dice.roll()) * EVERY;
            let (what, size) = (dice.roll(), dice.between(0.7, 1.25));
            let kept = [(135.0, 24.0), (34.0, 100.0)];
            let kept = kept.iter().any(|(w, d)| u.abs() < *w && v > -WALL - d);
            if !dice.chance(0.3) || kept {
                continue;
            }
            let at = spot(u, v);
            let on_road = |s: &Street| {
                o.holds(s.line[0]) && nearest_on(&s.line, at).is_some_and(|n| n.1 < 9.0)
            };
            let close = |t: &Thing| gap([t.x, t.z], at) < 6.0;
            if r.streets.iter().any(on_road) || r.things.iter().rev().take(60).any(close) {
                continue;
            }
            if what < 0.72 {
                let turn = dice.between(0.0, std::f32::consts::TAU);
                r.sight(Sight::Cactus, at, [0.9, 0.9, 3.4 * size], turn, source);
                continue;
            }
            let (sprite, high) = if what < 0.86 {
                (Sprite::Palm, 6.0 * size)
            } else {
                (Sprite::DryTree, 5.0 * size)
            };
            r.things.push(Thing {
                stand: Stand::Sprite(sprite),
                x: at[0],
                z: at[1],
                w: high * 0.9,
                d: 0.0,
                turn: 0.0,
                high,
                source,
                lot: None,
            });
        }
    }
}
