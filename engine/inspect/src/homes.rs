//! The homes, in every town: does one get into each of them, up all of its stairs and down again?

use crate::check;
use crate::files::Files;
use std::collections::{HashSet, VecDeque};
use std::path::Path;
use town::{Stand, Thing, Town, V2};
use walk::{Intent, Walker};

/// How wide somebody is, as the walker has it.
const BODY: f32 = 0.35;

fn files() -> Files {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../atlas");
    Files::open(&folder).unwrap()
}

/// Where one gets on foot on one floor from a spot, in steps of a hand.
fn reached(town: &Town, from: V2) -> Vec<V2> {
    const CELL: f32 = 0.12;
    let room = town.room_at(from);
    let spot = |c: (i32, i32)| [from[0] + c.0 as f32 * CELL, from[1] + c.1 as f32 * CELL];
    let mut known = HashSet::from([(0, 0)]);
    let mut next = VecDeque::from([(0, 0)]);
    let mut all = vec![];
    while let Some(c) = next.pop_front() {
        all.push(spot(c));
        for d in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
            let c = (c.0 + d.0, c.1 + d.1);
            let p = spot(c);
            if town.room_at(p) == room && town.push_out(p, BODY).is_none() && known.insert(c) {
                next.push_back(c);
            }
        }
    }
    all
}

/// Goes straight to a spot, and says whether one gets there. Whoever comes to another floor stops there.
fn goes(town: &Town, w: &mut Walker, to: V2) -> bool {
    let room = |w: &Walker| town.room_at(w.at.map(|v| v as f32));
    let from = room(w);
    for _ in 0..600 {
        if room(w) != from {
            return false;
        }
        let d = [f64::from(to[0]) - w.at[0], f64::from(to[1]) - w.at[1]];
        if d[0].hypot(d[1]) < 0.12 {
            return true;
        }
        w.yaw = d[0].atan2(-d[1]);
        let intent = Intent {
            ahead: 1.0,
            ..Intent::default()
        };
        w.go(town, &intent, 1.0 / 60.0);
    }
    false
}

/// A spot in front of the stairs, or behind them, this far away.
fn before(t: &Thing, along: f32) -> V2 {
    let (s, c) = t.turn.sin_cos();
    let v = along * (t.d / 2.0 + 0.45);
    [t.x - v * s, t.z + v * c]
}

fn near(all: &[V2], p: V2) -> bool {
    all.iter().any(|q| (q[0] - p[0]).hypot(q[1] - p[1]) < 0.2)
}

/// Goes through a home whose door was opened. Says how many floors and how many beds it has.
fn through(town: &Town, door: usize) -> Result<[usize; 2], String> {
    let first = town.doors[door].room;
    let (at, _) = town.doors[door].sides[1].stand;
    let mut from = at;
    let mut found = [0, 0];
    let mut n = first;
    loop {
        let room = &town.rooms[n];
        let there = reached(town, from);
        found[0] += 1;
        for t in &room.things {
            let Stand::Piece(p) = t.stand else { continue };
            if p.kind != town::FurnitureKind::Bed {
                continue;
            }
            let beside = |q: &V2| (q[0] - t.x).hypot(q[1] - t.z) < t.d / 2.0 + 0.9;
            if !there.iter().any(beside) {
                return Err(format!("floor {}: nobody gets to a bed", found[0]));
            }
            found[1] += 1;
        }
        let Some(t) = room
            .things
            .iter()
            .find(|t| matches!(t.stand, Stand::Steps { .. }))
        else {
            break;
        };
        let foot = before(t, -1.0);
        if !near(&there, foot) {
            return Err(format!("floor {}: nobody gets to the stairs", found[0]));
        }
        let well = room.wells.iter().find(|w| w.rise > 0.0).unwrap();
        let head = before(t, 1.0);
        let above = [0, 1].map(|i| head[i] + well.shift[i]);
        let mut w = Walker::new(foot.map(f64::from), 0.0);
        // Up on this floor, and over the last step on the next one.
        goes(town, &mut w, head);
        if !goes(town, &mut w, above) || w.up != 0.0 {
            return Err(format!(
                "floor {}: up at {:?}, {} m high",
                found[0], w.at, w.up
            ));
        }
        let mut down = w;
        let under = [0, 1].map(|i| foot[i] + well.shift[i]);
        goes(town, &mut down, under);
        if !goes(town, &mut down, foot) || down.up != 0.0 {
            return Err(format!(
                "floor {}: down at {:?}, {} m high",
                found[0], down.at, down.up
            ));
        }
        from = above;
        n = well.other;
    }
    Ok(found)
}

#[test]
fn one_gets_into_every_home_and_up_its_stairs() {
    let counts = check::every(&files(), |id, raised| {
        let mut town = raised.town.unwrap();
        let homes: Vec<usize> = (0..town.things.len())
            .filter(|n| town.home_at(&town.things[*n]))
            .collect();
        let shut = town.things.iter().filter(|t| {
            let own = matches!(t.stand, Stand::Building(_));
            own && !town.home_at(t) && !town.rooms.iter().any(|r| r.house() == *t)
        });
        let shut = shut.count();
        let mut wrong = vec![];
        let mut seen = [0, 0, 0];
        // Some of them from all over the town.
        let every = (homes.len() / 20).max(3);
        for (_, n) in homes.iter().enumerate().filter(|(k, _)| k % every < 3) {
            let house = town.things[*n];
            let door = town.open_home(*n).unwrap();
            town.open_all();
            match through(&town, door) {
                Ok([floors, beds]) => {
                    seen[0] += 1;
                    seen[1] += floors;
                    seen[2] += beds;
                    let Stand::Building(b) = house.stand else {
                        continue;
                    };
                    if usize::from(b.floors) != floors {
                        wrong.push(format!(
                            "{id}: {floors} of {} floors, {:.1} by {:.1} m, door {}",
                            b.floors, house.w, house.d, b.door
                        ));
                    }
                    if beds == 0 {
                        wrong.push(format!(
                            "{id}: no bed in {:.1} by {:.1} m, {floors} floors",
                            house.w, house.d
                        ));
                    }
                }
                Err(e) => wrong.push(format!("{id}: {:.1} by {:.1} m: {e}", house.w, house.d)),
            }
        }
        // Two houses can stand in each other, and two rooms can't.
        for (n, r) in town
            .rooms
            .iter()
            .enumerate()
            .filter(|(_, r)| r.kind == "home")
        {
            let t = r.floor();
            let (s, c) = t.turn.sin_cos();
            for [a, b] in [
                [0.0, 0.0],
                [-1.0, -1.0],
                [1.0, -1.0],
                [1.0, 1.0],
                [-1.0, 1.0],
            ] {
                let (u, v) = (a * t.w / 2.0, b * t.d / 2.0);
                let p = [t.x + u * c - v * s, t.z + u * s + v * c];
                let others = town.rooms.iter().enumerate();
                let other = others
                    .filter(|(m, o)| *m != n && o.holds(p))
                    .map(|(_, o)| &o.id);
                if let Some(other) = other.reduce(|_, b| b) {
                    wrong.push(format!("{id}: {} is in {other}", r.id));
                }
            }
        }
        (homes.len(), shut, seen, wrong)
    });
    let counts = counts.unwrap();
    let mut sum = [0; 5];
    let mut wrong = vec![];
    for (_, (homes, shut, seen, bad)) in counts {
        for (s, v) in sum.iter_mut().zip([homes, shut, seen[0], seen[1], seen[2]]) {
            *s += v;
        }
        wrong.extend(bad);
    }
    let [homes, shut, tried, floors, beds] = sum;
    println!(
        "{homes} homes open and {shut} doors don't. In {tried} of them: {floors} floors and {beds} beds"
    );
    assert!(
        wrong.is_empty(),
        "{} are wrong: {:#?}",
        wrong.len(),
        &wrong[..wrong.len().min(25)]
    );
}
