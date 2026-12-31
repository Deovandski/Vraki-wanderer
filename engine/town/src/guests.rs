//! Upstairs in the inns and the hostels: where the guests sleep.
//!
//! An inn has rooms on both sides of a corridor, one behind each window, and a hostel one long room full of beds. The
//! Atlas and the World Lore don't say what is up there, so all of it is this engine's own rule. The floor lies beside the
//! town like every floor over the ground ([`Room::away`]), and stairs join it to the room behind the door (`rooms.rs`).

use crate::geometry::V2;
use crate::insides::{CLIMB, Flight, Storey, THIN, To, wall};
use crate::passage::Passage;
use crate::raise::{Mark, Raising};
use crate::rooms::{BESIDE, HIGH, Room, WALL};
use crate::thing::{Bay, Finish, Furniture, Stand, Thing};
use std::f32::consts::TAU;

/// How large the stairs are, across and along.
pub(crate) const STAIRS: V2 = [1.2, 3.2];
/// How wide a room with one window is, about.
const ROOM: f32 = 2.7;
/// Half as wide as the corridor, and as the doorway of a room.
const CORRIDOR: f32 = 1.0;
const DOORWAY: f32 = 0.6;
/// How far apart two of these floors lie.
const APART: f32 = 50.0;

/// What the floor over a room has to know about it.
pub(crate) struct Below<'a> {
    pub spot: &'a Mark,
    pub house: Thing,
    /// The side its door is on, and what its walls are made of.
    pub door: u8,
    pub finish: Finish,
    /// The foot of the stairs, and whether they are on the right as one comes in.
    pub foot: Flight,
    pub right: bool,
    /// Is it a hostel?
    pub hostel: bool,
}

/// Raises the floor over an inn or a hostel, and joins it to the room below. `n` counts these floors.
pub(crate) fn upstairs(r: &mut Raising<'_>, b: &Below<'_>, n: usize) -> Room {
    let id = format!("{}/upstairs", b.spot.id);
    let mut source = r.source_of(b.house.source);
    source.rule = Some("the floor over an inn or a hostel, with the beds of its guests");
    let source = r.add_source(source);
    // Its front is the side with the door, as in the room below.
    let across = b.door % 2 == 1;
    let (w, d) = if across {
        (b.house.d, b.house.w)
    } else {
        (b.house.w, b.house.d)
    };
    // West of the town, where no other floor lies.
    let far = r.ground.w as f32 * r.ground.cell + BESIDE;
    let [x, z] = [-far, n as f32 * APART];
    let base = Thing {
        x,
        z,
        w: w - 2.0 * WALL,
        d: d - 2.0 * WALL,
        turn: b.house.turn + f32::from(b.door % 4) * TAU / 4.0,
        high: HIGH,
        source,
        ..b.house
    };
    let away = [x - b.house.x, z - b.house.z];
    let mut s = Storey::new(base, away, b.finish, r.dice(&id));
    let cols = shell(&mut s, !b.hostel);
    let hand = if b.right { 1.0 } else { -1.0 };
    let head = [
        hand * (base.w - STAIRS[0]) / 2.0,
        (base.d - STAIRS[1]) / 2.0,
    ];
    s.flight(head, STAIRS, To::Front, false);
    if b.hostel {
        beds(&mut s, cols);
    } else {
        rooms(&mut s, cols, b.right);
    }
    // Who comes up looks along the floor.
    let mut above = s.down[0];
    above.stand.1 = s.yaw([-hand, 0.0]);
    if !b.hostel {
        above.stand.0 = s.at([head[0], 0.0]);
    }
    for (kind, from, to) in [
        ("upstairs", &b.foot, &above),
        ("downstairs", &above, &b.foot),
    ] {
        r.passages.push(Passage {
            kind,
            name: b.spot.name.clone(),
            at: from.line,
            way: from.into,
            half: from.half,
            to: to.stand,
            hours: CLIMB,
            source,
        });
    }
    s.done(id, b.spot.name.clone(), "upstairs".into())
}

/// The floor, the ceiling and the outer walls, with a window for every room. Says how many there are in a row.
fn shell(s: &mut Storey, corridor: bool) -> i32 {
    let (w, d, high) = (s.base.w, s.base.d, s.base.high);
    let finish = s.finish;
    let round = false;
    s.stand(
        Stand::Slab {
            finish,
            round,
            lamps: true,
        },
        [0.0; 2],
        [w, d, high],
        To::Front,
    );
    let cols = (w / ROOM).round().max(2.0);
    let wide = w / cols;
    for k in 0..cols as i32 {
        let u = (k as f32 + 0.5) * wide - w / 2.0;
        for (v, to) in [(-d / 2.0 - 0.05, To::Back), (d / 2.0 + 0.05, To::Front)] {
            s.stand(
                Stand::Panel(finish, Bay::Window),
                [u, v],
                [wide, 0.1, high],
                to,
            );
        }
    }
    // A corridor has its windows at its ends.
    let ends: Vec<(f32, f32, Bay)> = if corridor {
        let side = d / 2.0 - CORRIDOR;
        let m = CORRIDOR + side / 2.0;
        let end = 2.0 * CORRIDOR;
        vec![
            (-m, side, Bay::Plain),
            (0.0, end, Bay::Window),
            (m, side, Bay::Plain),
        ]
    } else {
        let bays = (d / ROOM).round().max(1.0);
        let bay = |k: i32| ((k as f32 + 0.5) / bays * d - d / 2.0, d / bays, Bay::Window);
        (0..bays as i32).map(bay).collect()
    };
    for (v, long, bay) in ends {
        for (u, to) in [(-w / 2.0 - 0.05, To::Right), (w / 2.0 + 0.05, To::Left)] {
            s.stand(Stand::Panel(finish, bay), [u, v], [long, 0.1, high], to);
        }
    }
    cols as i32
}

/// Rooms on both sides of a corridor. The one at the stairs is where they come up.
fn rooms(s: &mut Storey, cols: i32, right: bool) {
    let (w, d) = (s.base.w / 2.0, s.base.d / 2.0);
    let wide = 2.0 * w / cols as f32;
    let edge = |k: i32| k as f32 * wide - w;
    let hall = if right { cols - 1 } else { 0 };
    let middle = |k: i32| edge(k) + wide / 2.0;
    let front: Vec<f32> = (0..cols).map(middle).collect();
    let back: Vec<f32> = (0..cols).filter(|k| *k != hall).map(middle).collect();
    let far = CORRIDOR + THIN / 2.0;
    wall(s, false, [-far, THIN], [-w, w], &front, DOORWAY);
    let open = if right {
        [-w, edge(hall)]
    } else {
        [edge(1), w]
    };
    wall(s, false, [far, THIN], open, &back, DOORWAY);
    for k in 1..cols {
        wall(s, true, [edge(k), THIN], [-d, -far], &[], DOORWAY);
        wall(s, true, [edge(k), THIN], [far, d], &[], DOORWAY);
    }
    let long = [2.0 * w - 2.0, 1.1, 0.02];
    s.stand(Stand::Furniture(Furniture::Rug), [0.0; 2], long, To::Front);
    for (rooms, side) in [(front, -1.0), (back, 1.0)] {
        for u in rooms {
            // The way in stays free.
            s.keep_free([u, side * (far + 0.8)], [DOORWAY, 0.8]);
            guest_room(s, u, wide / 2.0 - THIN / 2.0, side * d);
        }
    }
    // Beside the stairs there is room for the linen.
    let beside = if right {
        edge(hall) + 0.4
    } else {
        edge(1) - 0.4
    };
    let looks = if right { To::Right } else { To::Left };
    s.put(Furniture::Shelf, [beside, d - 1.0], [1.8, 0.4, 2.55], looks);
}

/// A bed at the window, or two, with what else a guest needs. `v` is where the window is.
fn guest_room(s: &mut Storey, u: f32, half: f32, v: f32) {
    let out = v.signum();
    let at = |far: f32| v - out * far;
    let hand = if s.dice.chance(0.5) { 1.0 } else { -1.0 };
    let bed = |s: &mut Storey, hand: f32| {
        // The pillow is at the wall with the window.
        let to = if out < 0.0 { To::Right } else { To::Left };
        let m = [u + hand * (half - 0.5), at(1.02)];
        s.put(Furniture::Bed, m, [2.0, 0.95, 0.55], to)
    };
    bed(s, hand);
    if s.dice.chance(0.3) {
        bed(s, -hand);
    } else {
        let desk = [u - hand * (half - 0.35), at(0.65)];
        s.put(Furniture::Table, desk, [0.65, 0.9, 0.76], To::Front);
        let stool = [desk[0], at(1.4)];
        s.put(Furniture::Stool, stool, [0.38, 0.38, 0.46], To::Front);
    }
    // At the foot of the bed.
    let chest = [u + hand * (half - 0.35), at(2.45)];
    s.put(Furniture::Crate, chest, [0.6, 0.6, 0.5], To::Front);
    if s.dice.chance(0.35) {
        let inward = if out < 0.0 { To::Back } else { To::Front };
        s.person([u - hand * 0.35, at(2.3)], inward);
    }
}

/// One long room: beds along the walls, and beds and tables down the middle.
fn beds(s: &mut Storey, cols: i32) {
    let (w, d) = (s.base.w / 2.0, s.base.d / 2.0);
    let wide = 2.0 * w / cols as f32;
    const BED: [f32; 3] = [2.0, 0.95, 0.55];
    for k in 0..cols {
        let u = (k as f32 + 0.5) * wide - w;
        for (side, to) in [(-1.0, To::Right), (1.0, To::Left)] {
            if s.put(Furniture::Bed, [u, side * (d - 1.02)], BED, to) {
                let chest = [u + 0.9, side * (d - 0.35)];
                s.put(Furniture::Crate, chest, [0.6, 0.6, 0.5], To::Front);
            }
            if s.dice.chance(0.2) {
                s.person([u - 0.9, side * (d - 1.6)], To::Front);
            }
        }
        if k % 2 == 0 && d < 5.2 {
            // The house isn't deep enough for two, and for a way past them.
            s.put(Furniture::Bed, [u, 0.0], BED, To::Front);
        } else if k % 2 == 0 {
            // Two beds, head to head.
            s.put(Furniture::Bed, [u, -1.02], BED, To::Left);
            s.put(Furniture::Bed, [u, 1.02], BED, To::Right);
        } else {
            s.tables([u - 1.3, -1.0, u + 1.3, 1.0], 1, 0.6);
        }
    }
}
