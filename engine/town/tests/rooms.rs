//! Behind the doors: one can come into every room, walk up to whoever keeps it, and leave again.

use atlas::{
    Creatures, Houses, Index, Layout, Listed, Looks, Model, Rows, Scenery, Shops, Sides, Things,
    View, Word, WorldMap,
};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, LazyLock};
use town::{Country, Flaw, Furniture, Room, Shape, Stand, Town, V2, Way, raise};

const BODY: f32 = 0.35;

fn read(file: &str) -> Option<String> {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../atlas");
    std::fs::read_to_string(format!("{folder}/{file}")).ok()
}

/// The views that the Atlas has a list of things for.
fn views() -> Vec<String> {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../atlas/models/places");
    let files = std::fs::read_dir(folder).unwrap();
    let names = files.map(|f| f.unwrap().file_name().into_string().unwrap());
    names
        .filter_map(|n| n.strip_suffix(".json").map(String::from))
        .collect()
}

/// What the Atlas says stands in a view.
fn things(view: &str) -> (String, Things) {
    let text = |file: &str| read(file).unwrap();
    let words: Vec<Word> = serde_json::from_str(&text("models/kinds.json")).unwrap();
    let mut all = Things::read(view, &text(&format!("models/places/{view}.json"))).unwrap();
    all.learn(&words);
    (view.into(), all)
}

/// The Atlas's models, as the walk reads them.
fn models() -> HashMap<String, Arc<Shape>> {
    let made = concat!(env!("CARGO_MANIFEST_DIR"), "/../../atlas/models/made");
    let index = Index::read("index", &read("models/made/index.json").unwrap()).unwrap();
    let model = |file: &str| {
        let bytes = std::fs::read(format!("{made}/{file}")).expect(file);
        Model::read(file, &bytes).unwrap()
    };
    let shape = |m: Listed| Shape {
        model: model(&m.file),
        light: m.light.map(|l| model(&l.file)),
        id: m.id,
        solid: m.solid,
    };
    let shapes = index.models.into_iter().map(shape);
    shapes.map(|s| (s.id.clone(), Arc::new(s))).collect()
}

/// Every place of the Atlas that can be raised.
/// Every town, raised once for all the tests here.
fn towns() -> &'static [Town] {
    static TOWNS: LazyLock<Vec<Town>> = LazyLock::new(raise_all);
    &TOWNS
}

fn raise_all() -> Vec<Town> {
    let text = |file: &str| read(file).unwrap();
    let country = Country {
        scenery: Scenery::read("scenery", &text("drafts/scenery.json")).unwrap(),
        looks: Looks::read("looks", &text("drafts/pixel.json")).unwrap(),
        names: WorldMap::read("map", &text("world/world-map.json"))
            .unwrap()
            .names(),
        sides: Sides::read("sides", &text("drafts/sides.json")).unwrap(),
        crowd: atlas::Life::read("life", &text("life/life.json"))
            .unwrap()
            .town,
        steep: Default::default(),
        houses: Houses::read("houses", &text("models/houses.json")).unwrap(),
        homes: atlas::Homes::default(),
        shops: Shops::read("shops", &text("shops/shops.json")).unwrap(),
        rows: Rows::read("rows", &text("models/made/street-lamps.json")).unwrap(),
        folk: atlas::Folk::read("folk", &text("models/made/folk.json")).unwrap(),
        roster: atlas::Roster::read("roster", &text("models/made/roster.json")).unwrap(),
        creatures: Creatures::read("creatures", &text("models/creatures.json")).unwrap(),
        things: views().iter().map(|v| things(v)).collect(),
        models: models(),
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
        let mut town = raise(&layout, view.as_ref(), &country).ok()?;
        // These tests are about the ways through a town. Those about its doors are in `doors.rs`.
        town.open_all();
        Some(town)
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
        let houses = town.rooms.iter().enumerate();
        for (n, room) in
            houses.filter(|(_, r)| r.kind != "inside" && r.up.is_none() && r.away == [0.0; 2])
        {
            rooms += 1;
            let what = format!("{}: {} ({})", town.id, room.id, room.name);
            let (inside, _) = town.enter(&room.id).expect(&what);
            assert_eq!(town.room_at(inside), Some(n), "{what}");
            assert_eq!(town.push_out(inside, BODY), None, "{what}");
            assert!(town.through(inside).is_none(), "{what}");
            assert!(town.indoors(inside), "{what}");
            // Through its open door one walks out to the street, step by step.
            let mut doors = town.doors.iter();
            let door = doors.find(|d| d.room == n && d.way == Way::House);
            let [out, own] = door.expect(&what).sides;
            for k in 0..=20u8 {
                let part = f32::from(k) / 20.0;
                let p = [0, 1].map(|i| {
                    let (a, b) = (own.at[i], out.at[i]);
                    a + (b - a) * (part * 8.0 - 3.0)
                });
                assert_eq!(town.push_out(p, BODY), None, "{what}, step {k}");
                assert!(town.holds(p), "{what}, step {k}");
            }
            // In front of the house one stands free.
            let street = out.stand.0;
            assert_eq!(town.room_at(street), None, "{what}");
            assert!(town.solids.clear(street, BODY), "{what}");
            assert!(town.holds(street), "{what}");
            assert!(town.through(street).is_none(), "{what}");
            // One gets to the counter, and the keeper is behind it.
            let near = comes_near(town, inside, room.people[0].at);
            assert!(near < 2.1, "{what}: {near} m from its keeper");
            assert_eq!(town.people(inside, 160.0, 0.0, 12.0).len(), 1);
        }
    }
    println!("{rooms} rooms");
    assert!(rooms > 140, "{rooms} rooms");
}

#[test]
fn an_inn_has_a_fire_and_a_hostel_has_beds() {
    let town = towns().iter().find(|t| t.id == "sanbi").unwrap();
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

/// Every inn and hostel has its beds upstairs, and one gets to each of them from the street and down again.
#[test]
fn one_can_go_up_to_the_guests_and_to_every_bed() {
    let mut floors = 0;
    for town in towns() {
        for (n, room) in town.rooms.iter().enumerate() {
            if room.kind != "upstairs" {
                continue;
            }
            floors += 1;
            let what = format!("{}: {} ({})", town.id, room.id, room.name);
            let ground = room.id.strip_suffix("/upstairs").unwrap();
            let below = town.rooms.iter().position(|r| r.id == ground).unwrap();
            let way = |kind: &str, from: usize| {
                let mut ways = town.passages.iter();
                ways.find(|p| p.kind == kind && town.room_at(p.at) == Some(from))
                    .expect(&what)
            };
            let (up, down) = (way("upstairs", below), way("downstairs", n));
            let (inside, _) = town.enter(ground).expect(&what);
            for (from, way, there) in [(inside, up, n), (up.to.0, down, below)] {
                let line = [0, 1].map(|i| way.at[i] + way.way[i] * 0.1);
                let near = comes_near(town, from, line);
                assert!(near < 0.4, "{what}: {near} m from the {}", way.kind);
                assert_eq!(town.through(line), Some(way), "{what}");
                let to = way.to.0;
                assert_eq!(town.room_at(to), Some(there), "{what}");
                assert_eq!(town.push_out(to, BODY), None, "{what}");
                assert!(town.through(to).is_none(), "{what}");
            }
            let bed = |t: &&town::Thing| t.stand == Stand::Furniture(Furniture::Bed);
            let beds: Vec<_> = room.things.iter().filter(bed).collect();
            assert!(beds.len() >= 6, "{what}: {} beds", beds.len());
            for t in beds {
                let near = comes_near(town, up.to.0, [t.x, t.z]);
                assert!(near < 1.7, "{what}: {near} m from a bed");
            }
            // It says where it really is.
            let really = town.really_at(up.to.0.map(f64::from)).map(|v| v as f32);
            let house = &town.rooms[below];
            assert!(town.room_at(really) == Some(below), "{what}: {really:?}");
            assert!(house.people.len() == 1, "{what}");
        }
    }
    println!("{floors} floors with guests");
    assert!(floors > 50, "{floors} floors with guests");
}

/// Every floor of the great buildings can be reached on foot from the street, by the front door and the stairs, and so
/// can everything in it that has a name.
#[test]
fn all_the_stairs_of_the_great_buildings_lead_somewhere() {
    let mut floors = 0;
    for town in towns() {
        let inside = |r: &&Room| r.kind == "inside";
        for ground in town
            .rooms
            .iter()
            .filter(inside)
            .filter(|r| r.away == [0.0; 2])
        {
            let what = format!("{}: {}", town.id, ground.id);
            let mut spots = vec![town.enter(&ground.id).unwrap_or_else(|| panic!("{what}"))];
            let mut seen: Vec<usize> = vec![];
            while let Some((at, _)) = spots.pop() {
                let room = town.room_at(at).unwrap_or_else(|| panic!("{what}: {at:?}"));
                if seen.contains(&room) {
                    continue;
                }
                seen.push(room);
                let here = &town.rooms[room];
                let what = format!("{}: {}", town.id, here.id);
                assert_eq!(town.push_out(at, BODY), None, "{what}: {at:?}");
                assert!(town.through(at).is_none(), "{what}");
                assert!(
                    // In a tower are only those who have a name.
                    here.up.is_some() || here.round || !here.people.is_empty(),
                    "{what} is empty"
                );
                for (name, m) in &here.marks {
                    println!(
                        "{what}: {name} at {:.0} {:.0}, from {:.0} {:.0}",
                        m[0], m[1], at[0], at[1]
                    );
                    let near = comes_near(town, at, *m);
                    assert!(
                        near < 2.6,
                        "{what}: {near} m from {name} at {m:?}, from {at:?}"
                    );
                }
                for way in &town.passages {
                    if town.room_at(way.at) != Some(room) {
                        continue;
                    }
                    let line = [0, 1].map(|i| way.at[i] + way.way[i] * 0.1);
                    let near = comes_near(town, at, line);
                    assert!(
                        near < 0.4,
                        "{what}: {near} m from the {} to {}",
                        way.kind,
                        way.name
                    );
                    assert!(town.through(line).is_some(), "{what}: {}", way.name);
                    spots.push(way.to);
                }
                // A floor over the ground lies where nothing else is, and still says where it really is.
                let really = town.really_at(at.map(f64::from)).map(|v| v as f32);
                let middle = ground.floor();
                let far = (really[0] - middle.x).hypot(really[1] - middle.z);
                assert!(far < 60.0, "{what}: {far} m");
            }
            floors += seen.len();
        }
    }
    println!("{floors} floors");
}

/// Every lighthouse has a way up to its gallery and down again, and nobody gets off that but by the stairs.
#[test]
fn one_can_climb_every_lighthouse() {
    let mut lookouts = 0;
    for town in towns() {
        let lighthouses = town.things.iter();
        let lighthouses = lighthouses.filter(|t| t.stand == Stand::Lighthouse).count();
        let rooms = town.rooms.iter().enumerate();
        let rooms: Vec<_> = rooms.filter(|(_, r)| r.kind == "lookout").collect();
        // Triangle's stands in the water (vraki-atlas issue 95), so nobody gets to it.
        let open = if town.id == "triangle" {
            0
        } else {
            lighthouses
        };
        // One also looks over Flatland from where its zip line begins.
        let open = open + usize::from(town.line().is_some());
        assert_eq!(rooms.len(), open, "{}", town.id);
        for (n, room) in rooms {
            lookouts += 1;
            let what = format!("{}: {}", town.id, room.name);
            let by = |kind: &str| {
                let mut ways = town.passages.iter();
                ways.find(|p| p.kind == kind && p.name == room.name)
                    .expect(&what)
            };
            let (up, down) = (by("lookout"), by("lookout-down"));
            for way in [up, down] {
                let line = [0, 1].map(|i| way.at[i] + way.way[i] * 0.1);
                assert_eq!(town.push_out(line, BODY), None, "{what}");
                assert_eq!(town.through(line), Some(way), "{what}");
                assert!(town.through(way.to.0).is_none(), "{what}");
                assert_eq!(town.push_out(way.to.0, BODY), None, "{what}");
                assert!(town.holds(way.to.0), "{what}");
            }
            assert_eq!(town.room_at(up.to.0), Some(n), "{what}");
            assert_eq!(town.room_at(down.to.0), None, "{what}");
            assert!(town.height(up.to.0) > 20.0, "{what}");
            assert!(!town.indoors(up.to.0), "{what}");
            // A walk still begins where people meet, and not at the lighthouse.
            let (door, _) = town.arrive(&room.id).expect(&what);
            assert_ne!(town.start.0, door, "{what}");
            // The eyes are over the lighthouse, wherever on the gallery one is pushed to.
            let t = town.things.iter().find(|t| t.stand == Stand::Lighthouse);
            let Some(t) = t else { continue };
            for k in 0..16 {
                let (s, c) = (k as f32 / 16.0 * std::f32::consts::TAU).sin_cos();
                let out = [room.away[0] + t.x + c * 4.6, room.away[1] + t.z + s * 4.6];
                let at = town.push_out(out, BODY).expect(&what);
                let [x, z] = town.sees_from(at.map(f64::from)).map(|v| v as f32);
                let far = (x - t.x).hypot(z - t.z);
                assert!((2.8..4.3).contains(&far), "{what}: {far} m");
            }
        }
    }
    println!("{lookouts} lookouts");
    assert!(lookouts > 10, "{lookouts} lookouts");
}

/// One looks over Sanbi from each of its castle's three towers, and over Forway from the terrace of its palace.
#[test]
fn one_can_step_out_on_the_towers_and_the_terrace() {
    let mut found = vec![];
    for town in towns() {
        for (n, room) in town.rooms.iter().enumerate() {
            if room.kind != "roof" {
                continue;
            }
            let what = format!("{}: {}", town.id, room.name);
            let mut ways = town.passages.iter();
            let out = ways.find(|p| town.room_at(p.to.0) == Some(n)).expect(&what);
            let at = out.to.0;
            println!(
                "{what}: {:.1} {:.1}, {:.1} m high",
                at[0],
                at[1],
                town.height(at)
            );
            assert!(town.height(at) > 8.0 && !town.indoors(at), "{what}");
            assert!(town.through(at).is_none(), "{what}");
            let mut ways = town.passages.iter();
            let back = ways.find(|p| town.room_at(p.at) == Some(n)).expect(&what);
            assert_eq!(town.room_at(back.to.0), town.room_at(out.at), "{what}");
            // All around, one stays between the wall and the edge, and the eyes are over the building.
            let [x, z] = town.sees_from(at.map(f64::from)).map(|v| v as f32);
            let mut things = town.things.iter();
            let house = things.find(|t| {
                let high = matches!(t.stand, Stand::Palace | Stand::CastleTower);
                high && (t.x - x).hypot(t.z - z) < t.w * 0.6
            });
            let house = house.expect(&what);
            for k in 0..32 {
                let (s, c) = (k as f32 / 32.0 * std::f32::consts::TAU).sin_cos();
                for far in [house.w * 0.3, house.w * 0.48] {
                    let m = [house.x + room.away[0], house.z + room.away[1]];
                    let mut p = [m[0] + c * far, m[1] + s * far];
                    for _ in 0..4 {
                        p = town.push_out(p, BODY).unwrap_or(p);
                    }
                    // So far beside the town, a millimetre is as exact as it gets.
                    assert_eq!(town.push_out(p, BODY - 0.01), None, "{what}");
                    assert_eq!(town.room_at(p), Some(n), "{what}");
                    let out = (p[0] - m[0]).hypot(p[1] - m[1]);
                    assert!(out > house.w * 0.29, "{what}: {out} m from its middle");
                }
            }
            found.push(what);
        }
    }
    found.sort();
    assert_eq!(
        found,
        [
            "forway: Forway Palace",
            "sanbi: South Tower",
            "sanbi: Southeast Tower",
            "sanbi: Southwest Tower"
        ]
    );
}

#[test]
fn every_house_on_a_cliff_can_be_walked_to() {
    let mut houses = 0;
    for town in towns() {
        for house in &town.led {
            houses += 1;
            let what = format!("{}: {}", town.id, town.source(*house).item);
            let spot = town.spots.iter().find(|s| s.source == *house);
            let spot = spot.expect(&what);
            // Its door opens, so there is level ground before it, and `check` walks the path there from the town.
            let sight = |t: &town::Thing| t.source == *house && matches!(t.stand, Stand::Sight(_));
            let open = town.rooms.iter().any(|r| r.id == spot.id);
            assert!(open || town.things.iter().any(sight), "{what}");
            let found = town::check(town);
            let far = found.iter().any(|f| f.flaw == Flaw::Unreached);
            assert!(!far, "{what}: {found:?}");
        }
    }
    assert!(
        houses > 0,
        "no house stands on a cliff any more: this test has nothing to look at"
    );
}

#[test]
fn every_inn_has_its_name_over_the_door() {
    let mut inns = 0;
    for town in towns() {
        for spot in &town.spots {
            let kind = spot.id.rsplit('-').next().unwrap();
            if spot.kind != "inn" && !["inn", "hostel", "hotel"].contains(&kind) {
                continue;
            }
            let own = town.things.iter().filter(|t| t.source == spot.source);
            let says: Vec<_> = own.filter_map(town::says).collect();
            assert_eq!(says.len(), 1, "{}: {}", town.id, spot.id);
            assert_eq!(says[0].0.text(), spot.name, "{}: {}", town.id, spot.id);
            inns += 1;
        }
    }
    assert!(inns >= 51, "{inns}");
}

/// The Atlas says where everybody of the World Lore is, and by day one finds them there.
#[test]
fn nobody_is_lost() {
    let roster = atlas::Roster::read("roster", &read("models/made/roster.json").unwrap()).unwrap();
    let mut met = std::collections::HashSet::new();
    for town in raise_all() {
        let named = roster.named.iter().filter(|s| s.looks.model.is_some());
        for one in named {
            let mut haunts = one.haunts.iter();
            let holds = |h: &&atlas::Haunt| h.holds(town.date, 12.0);
            // Whoever is in two places at noon is where the hours say.
            let timed = haunts.clone().find(|h| h.hours.is_some() && holds(h));
            let now = timed.or_else(|| haunts.find(|h| h.point.is_some() && holds(h)));
            if now.is_some_and(|h| h.place == town.id) {
                // Whoever walks is behind something for a moment.
                let found = (0..30u8).find_map(|n| town.find(&one.id, f64::from(n), 12.0));
                assert!(found.is_some(), "{} isn't in {}", one.id, town.id);
            }
            if town.find(&one.id, 0.0, 12.0).is_some() {
                met.insert(one.id.clone());
            }
        }
    }
    assert!(met.len() >= 50, "one meets {} of them at noon", met.len());
}
