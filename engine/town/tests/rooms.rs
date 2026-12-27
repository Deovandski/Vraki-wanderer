//! Behind the doors: one can come into every room, walk up to whoever keeps it, and leave again.

use atlas::{Layout, Looks, Scenery, View, WorldMap};
use std::collections::VecDeque;
use town::{Country, Furniture, Room, Stand, Town, V2, raise};

const BODY: f32 = 0.35;

fn read(file: &str) -> Option<String> {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../atlas");
    std::fs::read_to_string(format!("{folder}/{file}")).ok()
}

/// Every place of the Atlas that can be raised.
fn towns() -> Vec<Town> {
    let text = |file: &str| read(file).unwrap();
    let country = Country {
        scenery: Scenery::read("scenery", &text("drafts/scenery.json")).unwrap(),
        looks: Looks::read("looks", &text("drafts/pixel.json")).unwrap(),
        names: WorldMap::read("map", &text("world/world-map.json"))
            .unwrap()
            .names(),
    };
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../atlas/drafts/layouts");
    let files = std::fs::read_dir(folder).unwrap();
    let names = files.map(|f| f.unwrap().file_name().into_string().unwrap());
    let mut ids: Vec<String> = names
        .filter_map(|n| n.strip_suffix(".json").map(String::from))
        .collect();
    ids.sort();
    let raised = ids.iter().filter_map(|id| {
        let layout = Layout::read(id, &text(&format!("drafts/layouts/{id}.json"))).ok()?;
        let view = read(&format!("views/{id}.json")).map(|v| View::read(id, &v).unwrap());
        raise(&layout, view.as_ref(), &country).ok()
    });
    raised.collect()
}

/// How near to a spot one gets in a room on foot, from where one stands after coming in.
fn comes_near(town: &Town, from: V2, spot: V2) -> f32 {
    const STEP: f32 = 0.2;
    let at = |c: (i32, i32)| [from[0] + c.0 as f32 * STEP, from[1] + c.1 as f32 * STEP];
    let mut seen = std::collections::HashSet::from([(0, 0)]);
    let mut next = VecDeque::from([(0, 0)]);
    let mut best = f32::MAX;
    while let Some(c) = next.pop_front() {
        let p = at(c);
        best = best.min((p[0] - spot[0]).hypot(p[1] - spot[1]));
        for n in [(1, 0), (-1, 0), (0, 1), (0, -1)].map(|(i, j)| (c.0 + i, c.1 + j)) {
            let p = at(n);
            if town.room_at(p) == town.room_at(from)
                && town.push_out(p, BODY).is_none()
                && seen.insert(n)
            {
                next.push_back(n);
            }
        }
    }
    best
}

#[test]
fn every_door_leads_in_and_out_again() {
    let mut rooms = 0;
    for town in towns() {
        for (n, room) in town.rooms.iter().enumerate() {
            rooms += 1;
            let what = format!("{}: {} ({})", town.id, room.id, room.name);
            let (inside, _) = town.enter(&room.id).expect(&what);
            assert_eq!(town.room_at(inside), Some(n), "{what}");
            assert_eq!(town.push_out(inside, BODY), None, "{what}");
            assert!(town.through(inside).is_none(), "{what}");
            assert!(town.indoors(inside), "{what}");
            // The way out begins in the room, and one can walk onto its line.
            let mut out = town.passages.iter().filter(|p| p.kind == "outdoors");
            let out = out.find(|p| town.room_at(p.at) == Some(n)).expect(&what);
            let line = [0, 1].map(|i| out.at[i] + out.way[i] * 0.1);
            assert_eq!(town.push_out(line, BODY), None, "{what}");
            assert_eq!(town.through(line), Some(out), "{what}");
            // In front of the house one stands free, and isn't taken in again at once.
            let street = out.to.0;
            assert_eq!(town.room_at(street), None, "{what}");
            assert!(town.solids.clear(street, BODY), "{what}");
            assert!(town.holds(street), "{what}");
            assert!(town.through(street).is_none(), "{what}");
            // One gets to the counter, and the keeper is behind it.
            let near = comes_near(&town, inside, room.keeper.at);
            assert!(near < 2.1, "{what}: {near} m from its keeper");
            assert_eq!(town.people(inside, 160.0, 0.0, 12.0).len(), 1);
        }
    }
    println!("{rooms} rooms");
    assert!(rooms > 140, "{rooms} rooms");
}

#[test]
fn an_inn_has_a_fire_and_a_hostel_has_beds() {
    let town = towns().into_iter().find(|t| t.id == "sanbi").unwrap();
    let has = |room: &Room, what: Furniture| {
        let mut things = room.things.iter();
        things.any(|t| t.stand == Stand::Furniture(what))
    };
    let named = |word: &str| town.rooms.iter().find(|r| r.name.contains(word)).unwrap();
    let hostel = named("Hostel");
    assert!(has(hostel, Furniture::Bed) && has(hostel, Furniture::Counter));
    let hotel = named("Hotel");
    assert!(has(hotel, Furniture::Hearth) && has(hotel, Furniture::Table));
}
