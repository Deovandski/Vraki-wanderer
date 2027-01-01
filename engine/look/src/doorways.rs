//! Which doors near one's eyes can one go in by? The page puts an icon before each of them.
//!
//! "Can you add a overlay in front of doors that shows if it is enterable or not?" (Deovandski, 2026-12-31). Every door
//! that is painted counts. One goes in by those that open ([`Town::doors`]) and by those with a way through right before
//! them ([`Town::passages`]). All others are a picture on a wall.

use crate::pick::{on_picture, pick};
use crate::{Camera, Hit, Layer, Mesh, Stuff};
use town::{Bay, Sight, Stand, Thing, Town, V2, Wall, Way};

/// A door in the picture.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Doorway {
    /// Where its icon is in the picture, x and y from -1 to 1 with y up.
    pub at: [f32; 2],
    /// How far away it is, in metres.
    pub far: f32,
    /// Can one go in?
    pub goes: bool,
}

/// From how far away one still sees whether one can go in, in metres. A street has a door every few steps.
pub const FAR: f32 = 14.0;

/// A door that is painted somewhere, or that opens.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Painted {
    /// The middle of its foot.
    at: V2,
    /// How far over the floor that is.
    foot: f32,
    half: f32,
    high: f32,
    /// Along its wall, one metre long.
    along: V2,
    /// Does it lie deep in its wall?
    deep: bool,
    /// Can one go in?
    goes: bool,
}

/// The doors in sight that are near enough, the nearest first.
pub fn doorways(town: &Town, camera: &Camera, textures: &[u8]) -> Vec<Doorway> {
    let eye = [camera.eye[0], camera.eye[2]];
    let mut all: Vec<Doorway> = near(town, camera.eye)
        .into_iter()
        .filter_map(|(d, own)| {
            // About as high as one's eyes, so that nobody looks up to the middle of a palace's door.
            // From the side one sees the wall beside it, and not the door. One between two rooms lies deep in its wall.
            let least = if d.deep { 0.45 } else { 0.2 };
            let to = [d.at[0] - eye[0], d.at[1] - eye[1]];
            let across = (to[0] * d.along[1] - to[1] * d.along[0]).abs();
            if across < least * away(d.at, eye) {
                return None;
            }
            let up = d.foot + (d.high * 0.75).min(1.75) + town.rise(d.at);
            let (at, deep) = on_picture(camera, [d.at[0], up, d.at[1]])?;
            if at.iter().any(|v| v.abs() > 1.0) {
                return None;
            }
            let hidden = match pick(town, camera, at, textures) {
                Some(Hit::Thing(t, _)) if own == Some(t) => turned_away(&t, d.at, eye),
                Some(Hit::Thing(_, far)) => far < deep - 0.3,
                Some(Hit::Ground(..)) | None => false,
            };
            (!hidden).then_some(Doorway {
                at,
                far: away(d.at, eye),
                goes: d.goes,
            })
        })
        .collect();
    all.sort_by(|a, b| a.far.total_cmp(&b.far));
    all
}

/// Every door around somebody's eyes, seen or not, with the thing that it is painted on.
fn near(town: &Town, [x, y, z]: [f32; 3]) -> Vec<(Painted, Option<Thing>)> {
    /// How high one's eyes are over the floor, about.
    const EYES: f32 = 1.65;
    /// A door farther over or under one's own feet than this is another floor's. A house on stilts has its door up here.
    const LEVEL: f32 = 2.2;
    let room = town.room_around([x, y, z]);
    let y = y - town.rise([x, z]);
    let mut all: Vec<(Painted, Option<Thing>)> = vec![];
    let mut open: Vec<V2> = vec![];
    for d in &town.doors {
        let Some(side) = d.side_of(room).map(|n| d.sides[n]) else {
            continue;
        };
        let far = away(side.at, [x, z]);
        if far > FAR + 2.0 {
            continue;
        }
        // The door that is painted there isn't another one.
        open.push(side.at);
        // Whoever sees through it needs no icon. A lookout is over every one of them.
        if !d.opens() && far <= FAR && y < EYES + LEVEL {
            let d = Painted {
                at: side.at,
                foot: 0.0,
                half: side.half,
                high: d.high,
                along: d.along(),
                deep: matches!(d.way, Way::Leaf(_)),
                goes: true,
            };
            all.push((d, None));
        }
    }
    let things = room.map_or(&town.things, |n| &town.rooms[n].things);
    for t in things
        .iter()
        .filter(|t| away([t.x, t.z], [x, z]) < FAR + t.w.hypot(t.d) / 2.0)
    {
        for d in painted(town, t) {
            let real = open.iter().any(|p| away(*p, d.at) < 1.2 + d.half * 0.3);
            let level = (d.foot + EYES - y).abs() < LEVEL;
            if real || !level || away(d.at, [x, z]) > FAR {
                continue;
            }
            // One that has a model of its own opens, or the Atlas says that it is shut.
            let home = room.is_none() && town.home_at(t);
            let goes =
                home || !matches!(t.stand, Stand::Fitting { .. }) && leads_on(town, room, &d);
            all.push((Painted { goes, ..d }, Some(*t)));
        }
    }
    all
}

/// Is there a way through before a door that doesn't open? Stairs lie beside doors, so they don't count.
fn leads_on(town: &Town, room: Option<usize>, d: &Painted) -> bool {
    /// How far before its door a way through may lie, in metres.
    const BEFORE: f32 = 4.0;
    const KINDS: [&str; 8] = [
        "into",
        "out",
        "outside",
        "elevator",
        "lookout",
        "lookout-down",
        "terrace",
        "terrace-in",
    ];
    let ways = town.passages.iter().filter(|w| KINDS.contains(&w.kind));
    ways.into_iter().any(|w| {
        // The way in from a terrace lies beside the town, as the terrace itself does.
        let at = town.sees_from(w.at.map(f64::from)).map(|v| v as f32);
        let to = [d.at[0] - at[0], d.at[1] - at[1]];
        let on = to[0] * w.way[0] + to[1] * w.way[1];
        let aside = (to[0] * w.way[1] - to[1] * w.way[0]).abs();
        let same = town.room_at(w.at) == room || at != w.at;
        let straight = (d.along[0] * w.way[0] + d.along[1] * w.way[1]).abs() < 0.3;
        same && straight && on.abs() < BEFORE && aside < w.half + d.half
    })
}

/// The doors on one thing of the town, whether one can go in or not.
fn painted(town: &Town, t: &Thing) -> Vec<Painted> {
    match t.stand {
        // A door with a model of its own.
        Stand::Fitting { model, up, .. } => {
            let door = town.models[usize::from(model)].kind == "door";
            let d = Painted {
                at: [t.x, t.z],
                foot: up,
                half: t.w / 2.0,
                high: t.high,
                along: [t.turn.cos(), t.turn.sin()],
                deep: true,
                goes: false,
            };
            return door.then_some(d).into_iter().collect();
        }
        // The doors of a gate stand open, and one walks through between them.
        Stand::Gatehouse => return vec![],
        _ if !has_doors(&t.stand) => return vec![],
        _ => {}
    }
    let mut mesh = Mesh::default();
    mesh.stand(t);
    let mut all: Vec<Painted> = vec![];
    let doors = mesh.corners.into_iter().filter(|c| is_door(c.layer));
    for q in doors.collect::<Vec<_>>().as_chunks::<6>().0 {
        let ends = |k: usize| {
            let (low, high) = q.iter().fold((f32::MAX, f32::MIN), |(a, b), c| {
                (a.min(c.at[k]), b.max(c.at[k]))
            });
            [low, high]
        };
        let [x, y, z] = [0, 1, 2].map(ends);
        let far = q
            .iter()
            .map(|c| [c.at[0] - q[0].at[0], c.at[2] - q[0].at[2]]);
        let along = far.max_by(|a, b| away(*a, [0.0; 2]).total_cmp(&away(*b, [0.0; 2])));
        let along = along.unwrap_or_default();
        let long = away(along, [0.0; 2]).max(0.01);
        let d = Painted {
            at: [x, z].map(|v| (v[0] + v[1]) / 2.0),
            foot: y[0],
            half: (x[1] - x[0]).hypot(z[1] - z[0]) / 2.0,
            high: y[1] - y[0],
            along: along.map(|v| v / long),
            deep: false,
            goes: false,
        };
        // Two leaves next to each other are one door.
        let same =
            |o: &&mut Painted| o.foot == d.foot && away(o.at, d.at) < (o.half + d.half) * 1.02;
        match all.iter_mut().find(same) {
            Some(o) => {
                o.at = [0, 1].map(|i| (o.at[i] + d.at[i]) / 2.0);
                o.half += d.half;
            }
            None => all.push(d),
        }
    }
    all
}

/// The things that have a door painted on them. Nothing else is worth a look.
fn has_doors(stand: &Stand) -> bool {
    matches!(
        stand,
        Stand::Building(_)
            | Stand::Lighthouse
            | Stand::CastleHouse
            | Stand::CastleTower
            | Stand::Embassy
            | Stand::Palace
            | Stand::GrandHall
            | Stand::BrickTower
            | Stand::Castle(_)
            | Stand::MountainDoor
            | Stand::GreatDoor
            | Stand::Lift
            | Stand::HallWall
            | Stand::Room { .. }
            | Stand::Storey(_)
            | Stand::Panel(_, Bay::Door)
            | Stand::Sight(Sight::Tent | Sight::Barn)
    )
}

/// Is a door on the other side of its own thing? In an arch or in a room one always comes to its front.
fn turned_away(t: &Thing, door: V2, eye: V2) -> bool {
    let open = matches!(
        t.stand,
        Stand::MountainDoor
            | Stand::GreatDoor
            | Stand::Lift
            | Stand::Room { .. }
            | Stand::Storey(_)
            | Stand::Panel(..)
            | Stand::Fitting { .. }
    );
    let (out, to) = (
        [door[0] - t.x, door[1] - t.z],
        [eye[0] - door[0], eye[1] - door[1]],
    );
    !open && out[0] * to[0] + out[1] * to[1] <= 0.0
}

fn is_door(layer: u8) -> bool {
    let plain = [
        Layer::RedDoor,
        Layer::BlackDoor,
        Layer::BrickDoor,
        Layer::LiftDoor,
        Layer::WhiteDoor,
        Layer::ForwayDoor,
        Layer::PaperDoor,
        Layer::RoomDoor,
        Layer::Sight(Stuff::TentDoor),
        Layer::Sight(Stuff::BarnDoor),
    ];
    let houses = Wall::ALL.map(Layer::Door);
    let mut doors = plain.iter().chain(&houses);
    doors.any(|l| l.index() == usize::from(layer))
}

fn away(a: V2, b: V2) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
