//! Up the lighthouses: a door at the foot, stairs that one doesn't see, and the gallery around the lamp, from where one
//! looks over the whole town.
//!
//! The gallery is a [`Room`] beside the town, like every floor over the ground, so the walker stays on flat ground and
//! nobody walks off its edge. Only the eyes are where it really is, that high over the street ([`Room::up`]), and they
//! see the town and not the room. The Atlas draws the lighthouses and says nothing about their insides, so that one may
//! go up is this engine's own rule.

use crate::geometry::V2;
use crate::passage::Passage;
use crate::raise::{BODY, Mark, Raising, Town};
use crate::rooms::Room;
use crate::solid::Solids;
use crate::thing::{Stand, Thing};

/// How high the gallery is, and how wide the lamp behind it, as parts of a lighthouse's height and width.
pub const GALLERY: f32 = 0.82;
/// See [`GALLERY`].
pub const LAMP: f32 = 0.5;
/// A lighthouse has this many sides.
pub const SIDES: usize = 8;
/// How long the stairs take, in metres of height an hour.
const CLIMB_AN_HOUR: f32 = 600.0;
/// How far before the wall the line of a door is.
const LINE: f32 = 0.7;

/// From the middle of a lighthouse to the middle of one of its sides.
fn apothem(t: &Thing) -> f32 {
    t.w / 2.0 * (std::f32::consts::PI / SIDES as f32).cos()
}

/// Which way most of the houses are that one sees from a spot, as a line one metre long.
fn sight(things: &[Thing], from: V2) -> Option<V2> {
    const FAR: f32 = 500.0;
    let mut sum = [0.0; 2];
    for t in things {
        let d = [t.x - from[0], t.z - from[1]];
        let far = d[0].hypot(d[1]);
        if matches!(t.stand, Stand::Building(_)) && far < FAR {
            sum = [sum[0] + d[0] / far, sum[1] + d[1] / far];
        }
    }
    let long = sum[0].hypot(sum[1]);
    (long > 0.5).then(|| sum.map(|v| v / long))
}

/// Opens every lighthouse that has a side one can walk to. Those that the map has no spot for get one.
pub(crate) fn open(r: &mut Raising<'_>, spots: &mut Vec<Mark>) -> Vec<Room> {
    let mut rooms = vec![];
    let solids = r.solids();
    let far = r.ground.h as f32 * r.ground.cell + 400.0;
    for n in 0..r.things.len() {
        let t = r.things[n];
        if t.stand != Stand::Lighthouse {
            continue;
        }
        let m = [t.x, t.z];
        // One is kept off its foot as if that were round, and its sides lie a little farther in.
        let (foot, wall) = (t.w / 2.0, apothem(&t));
        let ways = (0..SIDES).map(|k| {
            let a = (k as f32 + 0.5) / SIDES as f32 * std::f32::consts::TAU;
            (a, [a.cos(), a.sin()])
        });
        let at = |way: V2, far: f32| [m[0] + way[0] * far, m[1] + way[1] * far];
        let free = |way: V2| {
            [LINE, LINE + 1.2, LINE + 2.2].iter().all(|far| {
                let p = at(way, foot + far);
                solids.clear(p, BODY) && r.ground.at(p[0], p[1]).walkable()
            })
        };
        // The door is on the side of the street.
        let street = r.nearest_street(m).map_or([0.0; 2], |s| s.0);
        let toward = |way: V2| way[0] * (street[0] - m[0]) + way[1] * (street[1] - m[1]);
        let Some((turn, way)) = ways
            .filter(|(_, way)| free(*way))
            .max_by(|a, b| toward(a.1).total_cmp(&toward(b.1)))
        else {
            continue;
        };
        r.things[n].turn = turn;
        let mut source = r.source_of(t.source);
        let (id, name) = (source.item.clone(), source.label.clone());
        let name = name.trim_end_matches(" (lighthouse)").to_string();
        source.rule = Some("one may go up a lighthouse and look around from its gallery");
        let source = r.add_source(source);

        let away = [0.0, far + rooms.len() as f32 * 50.0];
        let up = t.high * GALLERY;
        let gallery = |way: V2, far: f32| {
            let p = at(way, far);
            [p[0] + away[0], p[1] + away[1]]
        };
        let back = way.map(|v| -v);
        // From the stairs one comes to the side of the gallery that has the houses before it.
        let view = sight(&r.things, m).unwrap_or(way);
        let lamp = t.w * LAMP / 2.0;
        let passage = |kind, at, half, to, looks: V2| Passage {
            kind,
            name: name.clone(),
            at,
            way: back,
            half,
            to: (to, looks[0].atan2(-looks[1])),
            hours: up / CLIMB_AN_HOUR,
            source,
        };
        let edge = wall - BODY - 0.45;
        r.passages.extend([
            passage(
                "lookout",
                at(way, foot + LINE),
                0.8,
                gallery(view, edge),
                view,
            ),
            passage(
                "lookout-down",
                gallery(way, lamp + BODY + 0.15),
                0.5,
                at(way, foot + LINE + 1.0),
                way,
            ),
        ]);
        let beside = |w: f32| Thing {
            x: t.x + away[0],
            z: t.z + away[1],
            w,
            d: w,
            source,
            ..t
        };
        // Who goes there by the map stands before the door, as far back as nothing is in the way.
        let steps = (3..=18).map(|n| foot + n as f32);
        let back_off = steps
            .take_while(|far| {
                let p = at(way, *far);
                solids.clear(p, BODY) && r.ground.at(p[0], p[1]).walkable()
            })
            .last()
            .unwrap_or(foot + 3.0);
        if !spots.iter().any(|s| s.source == t.source) {
            spots.push(Mark {
                id: id.clone(),
                name: name.clone(),
                kind: "lighthouse".into(),
                at: at(way, foot + 3.0),
                begin: Some((at(way, back_off), m)),
                leads: vec![],
                source: t.source,
            });
        }
        rooms.push(Room {
            outside: None,
            id,
            name,
            kind: "lookout".into(),
            things: vec![],
            people: vec![],
            marks: vec![],
            away,
            chart: None,
            inner: crate::Inner::default(),
            steps: vec![],
            wells: vec![],
            up: Some(up),
            round: true,
            // One walks around the lamp.
            solids: Solids::new(&[beside(2.0 * lamp)]),
            house: beside(2.0 * wall),
        });
    }
    rooms
}

impl Town {
    /// How high over the ground somebody stands, in metres. [`Town::rise`] says how high that is.
    pub fn height(&self, p: V2) -> f32 {
        let room = self.room_at(p);
        room.and_then(|n| self.rooms[n].up).unwrap_or(0.0)
    }

    /// The room around somebody's eyes: east, up and south. Whoever looks down from a tower is over its rooms, and in
    /// none of them.
    pub fn room_around(&self, [x, y, z]: [f32; 3]) -> Option<usize> {
        /// Higher than the eyes of anybody in a room, and lower than every lookout.
        const OVER: f32 = 5.0;
        let n = self.room_at([x, z])?;
        let y = y - self.rise([x, z]);
        // Up on the stairs one's eyes are over the next floor.
        let higher = self.rooms[n]
            .wells
            .iter()
            .map(|w| w.rise)
            .fold(0.0, f32::max);
        (y < OVER + higher).then_some(n)
    }

    /// Where somebody's eyes are on the map who stands here, and in which room.
    pub(crate) fn eyes(&self, p: V2) -> (V2, Option<usize>) {
        if self.height(p) > 0.0 {
            return (self.sees_from(p.map(f64::from)).map(|v| v as f32), None);
        }
        (p, self.room_at(p))
    }

    /// Where the eyes of somebody are who stands here: up on a lookout they are over the town, although the walker is
    /// beside it.
    pub fn sees_from(&self, p: [f64; 2]) -> [f64; 2] {
        if self.height(p.map(|v| v as f32)) > 0.0 {
            return self.really_at(p);
        }
        p
    }
}
