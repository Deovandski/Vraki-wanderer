//! The inside of a mountain with steps: Gandew's.
//!
//! "People go between the levels inside the mountain, where Gandew has a lot of its roads. The center of the mountain is
//! elevators, with stairs scattered around, like a shopping mall" (Kingdoms.md). So behind the doors of every step lies one
//! round hall, open to its galleries above, with the elevators in the middle and the stairs around them. How large it
//! is, how many galleries it has and where its stairs are is this engine's own rule.
//!
//! The halls lie in the middle of the mountain's circle, where no step reaches and nobody outside can look.

use crate::geometry::V2;
use crate::ground::Kind;
use crate::passage::Passage;
use crate::raise::{Mark, Raising};
use crate::terraces::{DOORS, Ring, Terraces, around};
use crate::thing::{SourceId, Sprite, Stand, Thing};
use std::f32::consts::{PI, TAU};

/// From the middle of a hall to its wall, in metres.
pub(crate) const HALL: f32 = 38.0;
/// How high its ground floor is.
const FLOOR: f32 = 7.0;
/// How high the whole hall is.
const HIGH: f32 = 42.0;
/// How thick the shaft of the elevators is, from its middle.
const SHAFT: f32 = 6.0;
/// Where the halls are. Each fills the middle of one square of the scene, which is 64 metres wide.
const MIDDLES: [V2; 3] = [[32.0, 288.0], [288.0, -160.0], [-224.0, -160.0]];
/// Where the elevators are, in degrees around the shaft.
const LIFTS: [f32; 4] = [0.0, 90.0, 180.0, -90.0];
/// Where the stairs up are, and those down: the ones that belong together have the same number.
const UP: [f32; 2] = [32.0, -122.0];
const DOWN: [f32; 2] = [-32.0, 122.0];
/// "Elevator controllers can move at ~10 km/h" (City.md).
const LIFT_AN_HOUR: f32 = 10_000.0;
/// How many metres one climbs in an hour, and how many one goes down.
const CLIMB_AN_HOUR: f32 = 600.0;
const DESCEND_AN_HOUR: f32 = 900.0;
/// How far before a door its line is, seen from the wall the door stands at.
const LINE: f32 = 3.1;

/// Which hall a spot is in.
pub(crate) fn hall_at(p: V2) -> Option<usize> {
    MIDDLES
        .iter()
        .position(|m| (p[0] - m[0]).hypot(p[1] - m[1]) < HALL + 6.0)
}

fn spot(m: V2, far: f32, turn: f32) -> V2 {
    let a = around(far, turn);
    [m[0] + a[0], m[1] + a[1]]
}

/// Which way one looks who looks outwards from the middle, `turn` around from the front.
fn outwards(turn: f32) -> f32 {
    PI - turn
}

/// A step of the mountain, as its hall needs it.
pub(crate) struct Step<'a> {
    pub ring: &'a Ring,
    pub id: &'a str,
    pub name: &'a str,
}

/// Opens the mountain: a hall behind every step, and the ways between them.
pub(crate) fn open(r: &mut Raising<'_>, t: &Terraces, steps: &[Step<'_>]) -> Vec<Mark> {
    steps
        .iter()
        .enumerate()
        .map(|(n, step)| {
            let m = MIDDLES[n];
            let source = r.rule(
                None,
                step.id,
                "the inside of the mountain",
                "a round hall behind the doors of every step (Kingdoms.md: elevators in the center, with stairs \
                 scattered around, like a shopping mall)",
            );
            r.ground.round(m, HALL + 1.0, &|_| Some(Kind::Paving));
            build(r, m, source);
            join(r, t, steps, n, source);
            Mark {
                id: format!("inside-{}", step.id),
                name: step.name.into(),
                kind: "hall".into(),
                at: spot(m, HALL - 8.0, 0.0),
                begin: Some((spot(m, HALL - 7.0, 0.0), m)),
                leads: vec![],
                source,
            }
        })
        .collect()
}

/// What stands in a hall besides its ways.
fn build(r: &mut Raising<'_>, m: V2, source: SourceId) {
    let mut stand = |stand: Stand, [x, z]: V2, turn: f32, [w, d, high]: [f32; 3]| {
        r.things.push(Thing {
            stand,
            x,
            z,
            w,
            d,
            turn,
            high,
            source,
            lot: None,
        });
    };
    stand(
        Stand::Atrium,
        m,
        0.0,
        [2.0 * HALL, 2.0 * (SHAFT + 11.0), HIGH],
    );
    let wide = 2.0 * SHAFT;
    stand(Stand::LiftShaft, m, 0.0, [wide, wide, HIGH]);
    const PIECES: u8 = 36;
    let w = 2.0 * (HALL + 2.0) * (PI / f32::from(PIECES)).tan() + 0.2;
    for k in 0..PIECES {
        let turn = f32::from(k) / f32::from(PIECES) * TAU;
        let at = spot(m, HALL + 1.0, turn);
        stand(Stand::HallWall, at, -turn, [w, 2.0, FLOOR]);
    }
    // Sellers between the doors and the stairs, and lamps around the shaft.
    for turn in [14.0f32, -14.0, 48.0, -48.0, 90.0, -90.0, 150.0, -150.0] {
        let at = spot(m, HALL - 5.0, turn.to_radians());
        stand(Stand::Sprite(Sprite::Stall), at, 0.0, [3.2, 0.0, 3.2]);
    }
    for k in 0..8u8 {
        let at = spot(m, SHAFT + 12.0, (f32::from(k) + 0.5) / 8.0 * TAU);
        stand(Stand::Sprite(Sprite::Lamp), at, 0.0, [3.4, 0.0, 3.4]);
    }
}

/// The doors, the elevators and the stairs of one hall.
fn join(r: &mut Raising<'_>, t: &Terraces, steps: &[Step<'_>], n: usize, source: SourceId) {
    let (m, here) = (MIDDLES[n], &steps[n]);
    let mut way = |kind, name: &str, at: V2, outward: Option<f32>, inward: f32, half, to, hours| {
        // One walks either away from the middle of a circle or towards it.
        let turn = outward.unwrap_or(inward);
        let out = around(if outward.is_some() { 1.0 } else { -1.0 }, turn);
        r.passages.push(Passage {
            kind,
            name: name.into(),
            at,
            way: out,
            half,
            to,
            hours,
            source,
        });
    };
    let mut stands: Vec<(Stand, V2, f32, [f32; 3])> = vec![];
    let middle = [0.0, 0.0];
    for turn in DOORS.map(f32::to_radians) {
        let door = here.ring.inner();
        let inside = (spot(m, HALL - 8.0, turn), -turn);
        let outside = (spot(middle, door + 9.0, turn), outwards(turn));
        let half = 3.2;
        let before = spot(middle, door + LINE, turn);
        way("into", here.name, before, None, turn, half, inside, 0.02);
        let before = spot(m, HALL - LINE, turn);
        way(
            "out",
            here.name,
            before,
            Some(turn),
            0.0,
            half,
            outside,
            0.02,
        );
        let at = spot(m, HALL - 1.2, turn);
        stands.push((Stand::MountainDoor, at, -turn, [10.0, 2.4, 6.6]));
    }
    let others: Vec<usize> = (0..steps.len()).filter(|k| *k != n).collect();
    for (k, turn) in LIFTS.map(f32::to_radians).into_iter().enumerate() {
        let Some(to) = others.get(k % others.len().max(1)) else {
            continue;
        };
        let at = spot(m, SHAFT + 1.1, turn);
        stands.push((Stand::Lift, at, outwards(turn), [6.6, 1.8, 5.2]));
        let there = (spot(MIDDLES[*to], SHAFT + 6.0, turn), outwards(turn));
        let hours = t.between(n, *to) / LIFT_AN_HOUR;
        let before = spot(m, SHAFT + 2.7, turn);
        let name = steps[*to].name;
        way("elevator", name, before, None, turn, 1.6, there, hours);
    }
    for (up, mine, theirs) in [(true, UP, DOWN), (false, DOWN, UP)] {
        let to = if up { Some(n + 1) } else { n.checked_sub(1) };
        let Some(to) = to.filter(|k| *k < steps.len()) else {
            continue;
        };
        for (turn, there) in mine.into_iter().zip(theirs) {
            let (turn, there) = (turn.to_radians(), there.to_radians());
            let at = spot(m, HALL - 1.2, turn);
            stands.push((Stand::Stairs { up }, at, -turn, [6.4, 2.4, 5.6]));
            let (kind, pace) = if up {
                ("stairs-up", CLIMB_AN_HOUR)
            } else {
                ("stairs-down", DESCEND_AN_HOUR)
            };
            let to_spot = (spot(MIDDLES[to], HALL - 8.0, there), -there);
            let hours = t.between(n, to) / pace;
            let before = spot(m, HALL - LINE, turn);
            let name = steps[to].name;
            way(kind, name, before, Some(turn), 0.0, 2.0, to_spot, hours);
        }
    }
    r.things
        .extend(stands.into_iter().map(|(stand, [x, z], turn, s)| Thing {
            stand,
            x,
            z,
            w: s[0],
            d: s[1],
            turn,
            high: s[2],
            source,
            lot: None,
        }));
}
