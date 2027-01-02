//! Doors that one opens by hand: nobody gets through a shut one, and an open one is a hole in the wall.

use atlas::{Creatures, Houses, Layout, Looks, Rows, Scenery, Shops, Sides, View, WorldMap};
use std::collections::HashMap;
use town::{Country, OPEN, Town, V2, Way, raise};

const BODY: f32 = 0.35;

fn town(id: &str) -> Town {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../atlas");
    let read = |file: &str| std::fs::read_to_string(format!("{folder}/{file}")).ok();
    let text = |file: &str| read(file).unwrap();
    let names = WorldMap::read("map", &text("world/world-map.json")).unwrap();
    let country = Country {
        scenery: Scenery::read("scenery", &text("drafts/scenery.json")).unwrap(),
        looks: Looks::read("looks", &text("drafts/pixel.json")).unwrap(),
        names: names.names(),
        sides: Sides::read("sides", &text("drafts/sides.json")).unwrap(),
        crowd: atlas::Life::read("life", &text("life/life.json"))
            .unwrap()
            .town,
        houses: Houses::read("houses", &text("models/houses.json")).unwrap(),
        homes: atlas::Homes::default(),
        shops: Shops::read("shops", &text("shops/shops.json")).unwrap(),
        rows: Rows::read("rows", &text("models/made/street-lamps.json")).unwrap(),
        folk: atlas::Folk::read("folk", &text("models/made/folk.json")).unwrap(),
        roster: atlas::Roster::read("roster", &text("models/made/roster.json")).unwrap(),
        creatures: Creatures::read("creatures", &text("models/creatures.json")).unwrap(),
        things: HashMap::new(),
        models: HashMap::new(),
        steep: Default::default(),
    };
    let layout = Layout::read(id, &text(&format!("drafts/layouts/{id}.json"))).unwrap();
    let view = read(&format!("views/{id}.json")).map(|v| View::read(id, &v).unwrap());
    raise(&layout, view.as_ref(), &country).unwrap()
}

/// Goes straight ahead in small steps, as a walker does, and says where that ends.
fn walk(town: &Town, from: V2, way: V2, far: f32) -> V2 {
    const STEP: f32 = 0.02;
    let mut at = from;
    for _ in 0..(far / STEP) as usize {
        let mut to = [at[0] + way[0] * STEP, at[1] + way[1] * STEP];
        let mut pushes = 0;
        while let Some(out) = town.push_out(to, BODY) {
            to = out;
            pushes += 1;
            if pushes > 4 {
                return at;
            }
        }
        at = to;
    }
    at
}

#[test]
fn a_shut_door_is_a_wall_and_an_open_one_a_way() {
    let mut town = town("sanbi");
    let doors: Vec<usize> = (0..town.doors.len())
        .filter(|n| town.doors[*n].way == Way::House)
        .collect();
    assert!(doors.len() > 10, "{}", doors.len());
    for n in doors {
        let d = town.doors[n].clone();
        let what = town.rooms[d.room].id.clone();
        let (street, room) = (d.sides[0].stand.0, d.sides[1].stand.0);
        let out = d.into.map(|v| -v);
        for (from, way) in [(street, d.into), (room, out)] {
            let there = walk(&town, from, way, 3.0);
            assert_eq!(town.room_at(there), town.room_at(from), "{what}, shut");
        }
        assert_eq!(town.use_door(n, street), None, "{what}: nobody is moved");
        town.swing(street, 1.0);
        assert!(town.doors[n].passable(), "{what}");
        assert_eq!(
            town.room_at(walk(&town, street, d.into, 3.0)),
            Some(d.room),
            "{what}"
        );
        assert_eq!(town.room_at(walk(&town, room, out, 3.0)), None, "{what}");
        // Whoever comes a little beside its middle is led in by the frame, and nobody comes in beside the frame.
        for (aside, comes) in [(0.9, true), (-0.9, true), (1.3, false), (-1.3, false)] {
            let b = d.sides[0].half * aside;
            let from = [0, 1].map(|i| street[i] + d.along()[i] * b);
            let there = town.room_at(walk(&town, from, d.into, 3.0));
            assert_eq!(there == Some(d.room), comes, "{what}: {aside} beside it");
        }
        // Shut again behind whoever goes away.
        town.swing([street[0] - 1000.0, street[1]], 1.0);
        assert_eq!(town.doors[n].open, 0.0, "{what}");
    }
}

#[test]
fn a_door_takes_a_moment_and_shuts_on_nobody() {
    let mut town = town("sanbi");
    let n = town.doors.iter().position(|d| d.way == Way::House).unwrap();
    let d = town.doors[n].clone();
    let street = d.sides[0].stand;
    let inward = d.into[0].atan2(-d.into[1]);
    assert_eq!(town.door_before(street.0, inward), Some(n));
    assert_eq!(
        town.door_before(street.0, street.1),
        None,
        "behind one's back"
    );
    town.use_door(n, street.0);
    town.swing(street.0, 0.1);
    let part = town.doors[n].open;
    assert!(
        part > 0.1 && part < 1.0 && !town.doors[n].passable(),
        "{part}"
    );
    town.swing(street.0, 1.0);
    assert_eq!(town.doors[n].open, OPEN);
    // Somebody in the door can't shut it. One step farther in, they can.
    let within = d.sides[1].at;
    town.use_door(n, within);
    assert!(town.doors[n].opens());
    town.use_door(n, d.sides[1].stand.0);
    assert!(!town.doors[n].opens());
    town.swing(within, 1.0);
    assert_eq!(town.doors[n].open, 0.0);
}

#[test]
fn a_line_of_sight_meets_the_door_that_it_goes_to() {
    let town = town("sanbi");
    let n = town.doors.iter().position(|d| d.way == Way::House).unwrap();
    let d = &town.doors[n];
    let at = d.sides[0].stand.0;
    let eye = [at[0], 1.7, at[1]];
    let to = |aside: f32, up: f32| {
        let p = [0, 1].map(|i| d.sides[0].at[i] + d.along()[i] * aside);
        [p[0] - eye[0], up - eye[1], p[1] - eye[2]]
    };
    assert_eq!(town.door_on(at, eye, to(0.0, 1.2)), Some(n));
    assert_eq!(town.door_on(at, eye, to(d.sides[0].half, 0.2)), Some(n));
    assert_eq!(
        town.door_on(at, eye, to(1.4, 1.2)),
        None,
        "the wall beside it"
    );
    assert_eq!(
        town.door_on(at, eye, to(0.0, 2.9)),
        None,
        "the wall over it"
    );
    let back = to(0.0, 1.2).map(|v| -v);
    assert_eq!(town.door_on(at, eye, back), None, "what is behind one");
    let far = [0, 1].map(|i| at[i] - d.into[i] * 5.0);
    assert_eq!(town.door_on(far, [far[0], 1.7, far[1]], to(0.0, 1.7)), None);
}

#[test]
fn a_front_door_leads_to_its_other_side() {
    for id in ["sanbi", "forway", "tolerideme"] {
        let mut town = town(id);
        let doors: Vec<usize> = (0..town.doors.len())
            .filter(|n| town.doors[*n].way == Way::Front)
            .collect();
        assert!(!doors.is_empty(), "{id}");
        for n in doors {
            let d = town.doors[n].clone();
            let what = format!("{id}: {} {}", d.name, town.rooms[d.room].id);
            let [street, room] = d.sides.map(|s| s.stand.0);
            assert_eq!(town.room_at(street), None, "{what}");
            assert_eq!(town.room_at(room), Some(d.room), "{what}");
            for p in [street, room] {
                assert_eq!(town.push_out(p, BODY), None, "{what}");
            }
            assert_eq!(town.use_door(n, street), Some(d.sides[1].stand), "{what}");
            assert_eq!(town.use_door(n, room), Some(d.sides[0].stand), "{what}");
            // One finds it from both sides, looking at it.
            let yaw = |v: V2| v[0].atan2(-v[1]);
            assert_eq!(town.door_before(street, yaw(d.into)), Some(n), "{what}");
            let back = d.sides[1].stand.1 + std::f32::consts::PI;
            assert_eq!(town.door_before(room, back), Some(n), "{what}");
        }
    }
}
