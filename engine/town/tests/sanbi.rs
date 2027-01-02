//! Sanbi, raised from the Atlas's own file: where every walk begins, and what changes when one of its streets moves
//! (docs/decisions/04-names-not-dice.md).

use atlas::{
    Creatures, Houses, Index, Layout, Listed, Looks, Model, Rows, Scenery, Shops, Sides, Things,
    Word, WorldMap,
};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use town::{Country, Kind, Look, Pin, Shape, Stand, Thing, Town, V2, Way, raise};

fn read(file: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../atlas")
        .join(file);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn country() -> Country {
    Country {
        scenery: Scenery::read("scenery", &read("drafts/scenery.json")).unwrap(),
        looks: Looks::read("looks", &read("drafts/pixel.json")).unwrap(),
        names: WorldMap::read("map", &read("world/world-map.json"))
            .unwrap()
            .names(),
        sides: Sides::read("sides", &read("drafts/sides.json")).unwrap(),
        crowd: atlas::Life::read("life", &read("life/life.json"))
            .unwrap()
            .town,
        steep: Default::default(),
        houses: Houses::read("houses", &read("models/houses.json")).unwrap(),
        homes: atlas::Homes::default(),
        shops: Shops::read("shops", &read("shops/shops.json")).unwrap(),
        rows: Rows::read("rows", &read("models/made/street-lamps.json")).unwrap(),
        folk: atlas::Folk::read("folk", &read("models/made/folk.json")).unwrap(),
        roster: atlas::Roster::read("roster", &read("models/made/roster.json")).unwrap(),
        creatures: Creatures::read("creatures", &read("models/creatures.json")).unwrap(),
        things: views().iter().map(|v| things(v)).collect(),
        models: models(),
    }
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
    let words: Vec<Word> = serde_json::from_str(&read("models/kinds.json")).unwrap();
    let mut all = Things::read(view, &read(&format!("models/places/{view}.json"))).unwrap();
    all.learn(&words);
    (view.into(), all)
}

/// The Atlas's models, as the walk reads them.
fn models() -> HashMap<String, Arc<Shape>> {
    let index = Index::read("index", &read("models/made/index.json")).unwrap();
    let model = |file: &str| {
        let made = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../atlas/models/made");
        Model::read(file, &std::fs::read(made.join(file)).expect(file)).unwrap()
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

fn sanbi(layout: &str, country: &Country) -> Town {
    let layout = Layout::read("sanbi", layout).expect("the Atlas's own file reads");
    raise(&layout, None, country).expect("Sanbi raises")
}

/// Every house of a city block: its street and lot, and all there is to know about it.
fn houses(t: &Town) -> HashMap<String, String> {
    let words = |h: &Thing| format!("{:?} {} {} {} {} {}", h.stand, h.x, h.z, h.w, h.d, h.turn);
    t.things
        .iter()
        .filter_map(|h| Some((format!("{}/{}", t.source(h.source).item, h.lot?), words(h))))
        .collect()
}

#[test]
fn moving_a_street_leaves_the_rest_of_the_city_alone() {
    let country = country();
    let text = read("drafts/layouts/sanbi.json");
    let mut json: serde_json::Value = serde_json::from_str(&text).unwrap();
    let before = houses(&sanbi(&json.to_string(), &country));

    // The shortest street is a side street. Everything on it goes a few metres east.
    let ways = json["ways"].as_array_mut().unwrap();
    let street = ways
        .iter_mut()
        .filter(|w| w["kind"] == "street")
        .min_by_key(|w| w["points"].as_array().map_or(0, Vec::len))
        .unwrap();
    for p in street["points"].as_array_mut().unwrap() {
        p[0] = (p[0].as_f64().unwrap() + 0.3).into();
    }
    let street = street["id"].as_str().unwrap().to_string();
    let after = houses(&sanbi(&json.to_string(), &country));

    assert!(before.len() > 100, "{} houses", before.len());
    let changed = before
        .iter()
        .filter(|(name, house)| !name.contains(&street) && after.get(*name) != Some(house))
        .count();
    let share = changed as f64 / before.len() as f64;
    println!(
        "{changed} of {} houses changed that aren't on {street}",
        before.len()
    );
    assert!(share < 0.1, "{changed} of {} houses changed", before.len());
}

/// The Atlas has a spot and a look for every shop. One reads its board, and walks under the awning to its door.
#[test]
fn a_shop_has_its_front_on_its_house() {
    let town = sanbi(&read("drafts/layouts/sanbi.json"), &country());
    let shops: Vec<&Thing> = (town.things.iter())
        .filter(|t| matches!(t.stand, Stand::Shop(_)))
        .collect();
    assert!(shops.len() > 10, "{} shops", shops.len());
    for t in &shops {
        let item = &town.source(t.source).item;
        let (says, _) = town.says(t).expect("a board");
        let kind = item.trim_end_matches(|c: char| c.is_ascii_digit() || c == '-');
        assert_eq!(says, format!("kind-{kind}"));
        let house = |h: &&Thing| h.source == t.source && matches!(h.stand, Stand::Building(_));
        let house = town.things.iter().find(house).expect("a house");
        // A step out of the middle of its wall, which is under the cloth.
        let out = [t.x - house.x, t.z - house.z];
        let long = out[0].hypot(out[1]);
        let door = [0, 1].map(|k| [t.x, t.z][k] + out[k] / long * 0.7);
        assert!(town.solids.clear(door, 0.35), "{item} is blocked");
    }
    let smith = |t: &&&Thing| town.source(t.source).item == "blacksmith-1";
    let smith = shops.iter().find(smith).expect("Sanbi has a blacksmith");
    let smoke = |t: &&Thing| t.stand == Stand::Sight(town::Sight::Smokestack);
    let chimney = town
        .things
        .iter()
        .filter(smoke)
        .find(|t| t.source == smith.source);
    assert!(chimney.is_some(), "its chimney smokes");
}

/// Every walk begins here (Deovandski, 2026-12-27: the fountain in front, and the castle behind it), so it has to stay a
/// good place to begin.
#[test]
fn a_walk_begins_at_the_fountain_in_front_of_the_castle() {
    begins_at_the_fountain(&read("drafts/layouts/sanbi.json"));
}

/// The walk's first picture is the castle behind the fountain, and not the cloth of a wagon.
#[test]
fn no_wagon_drives_over_where_a_walk_begins() {
    let town = sanbi(&read("drafts/layouts/sanbi.json"), &country());
    let mut seen = 0;
    for second in 0..600 {
        for b in town.animals(town.start.0, 160.0, f64::from(second), 12.0) {
            if b.animal == town::Animal::Egua {
                seen += 1;
                let far = (b.at[0] - town.start.0[0]).hypot(b.at[1] - town.start.0[1]);
                assert!(far > 6.0, "a wagon {far} m away after {second} s");
            }
        }
    }
    assert!(seen > 100, "there are wagons in the other streets");
}

/// Deovandski (2026-12-30): the fountain is "right in front of the sanbi castle main door". The Atlas moves it, and the
/// walk follows.
#[test]
fn a_walk_follows_the_fountain_when_the_atlas_moves_it() {
    let layout = read("drafts/layouts/sanbi.json");
    let mut moved = String::new();
    for line in layout.lines() {
        let at = line
            .find("\"at\": [")
            .filter(|_| line.contains("\"id\": \"sanbi-sanbi-fountain\""));
        if let Some(at) = at {
            let end = at + line[at..].find(']').expect("a place has a spot");
            moved += &line[..at];
            moved += "\"at\": [2440, 978";
            moved += &line[end..];
        } else {
            moved += line;
        }
        moved.push('\n');
    }
    let town = begins_at_the_fountain(&moved);
    let castle = town.things.iter().find(|t| t.stand == Stand::CastleHouse);
    let castle = castle.expect("the castle has its house");
    // A step or two aside, where a lamp or the corner of a house would be in the way.
    assert!(
        (town.start.0[0] - castle.x).abs() < 2.5,
        "straight before the door"
    );
}

/// Deovandski (2026-12-30): "there's road around the castle that then goes off in different directions. Bigger and smaller
/// roads." The Atlas says how wide each is and what it is made of.
#[test]
fn a_road_goes_around_the_castle() {
    let town = sanbi(&read("drafts/layouts/sanbi.json"), &country());
    let castle = town.spots.iter().find(|s| s.id == "sanbi-sanbi-castle");
    let at = castle.expect("Sanbi has a castle").at;
    for n in 0..36 {
        let (east, south) = (f64::from(n) * 10.0).to_radians().sin_cos();
        // From the middle outwards: the last piece of the wall, a strip of grass, and then the road.
        let road: Vec<f64> = (0..70)
            .map(f64::from)
            .filter(|m| {
                let p = [at[0] + (east * m) as f32, at[1] + (south * m) as f32];
                town.ground.at(p[0], p[1]) == Kind::Cobble
            })
            .collect();
        assert!(road.len() >= 4, "{} degrees: {road:?}", n * 10);
    }
    // A road that says nothing about itself stays as it was.
    let silent =
        read("drafts/layouts/sanbi.json").replace("\"surface\": \"cobblestone\"", "\"x\": 0");
    let silent = sanbi(&silent, &country());
    let count = |t: &Town, kind| t.ground.kinds.iter().filter(|k| **k == kind).count();
    assert_eq!(count(&silent, Kind::Cobble), 0);
    assert!(count(&silent, Kind::Street) > count(&town, Kind::Street));
}

fn begins_at_the_fountain(layout: &str) -> Town {
    let town = sanbi(layout, &country());
    let castle = town.spots.iter().find(|s| s.id == "sanbi-sanbi-castle");
    assert_eq!(
        castle.unwrap().name,
        "Sanbi Castle",
        "the name comes from the world map"
    );
    let ([x, z], yaw) = town
        .arrive("sanbi-sanbi-castle")
        .expect("Sanbi has a castle");
    assert_eq!(town.start, ([x, z], yaw), "the town begins there too");
    let fountain = town
        .things
        .iter()
        .find(|t| matches!(t.stand, Stand::Model(_)))
        .expect("Sanbi has the Atlas's fountain");
    assert_eq!(town.models[0].shape.id, "sanbi-fountain");
    assert_eq!(town.source(fountain.source).item, "sanbi-sanbi-fountain");
    assert!(
        !town.solids.clear([fountain.x, fountain.z + 2.0], 0.3),
        "it is in the way"
    );
    assert!(town.solids.clear([fountain.x, fountain.z + 3.0], 0.3));
    let (dx, dz) = (fountain.x - x, fountain.z - z);
    assert!(
        (12.0..30.0).contains(&dx.hypot(dz)),
        "the fountain is {} m away",
        dx.hypot(dz)
    );
    // South is half a turn both ways.
    let off = |way: f32| (way - yaw).sin().abs() + 1.0 - (way - yaw).cos();
    assert!(off(dx.atan2(-dz)) < 0.2, "one looks at it");
    let castle = town.things.iter().find(|t| t.stand == Stand::CastleHouse);
    let castle = castle.expect("the castle has its house");
    let behind = (castle.x - x).atan2(z - castle.z);
    assert!(off(behind) < 0.4, "the castle is behind it");

    // The gate stands open: one walks straight through it, from the square to the castle's door.
    let gate = town.things.iter().find(|t| t.stand == Stand::Gatehouse);
    let gate = gate.expect("the castle has its gate");
    let door = (castle.z - castle.d / 2.0 - gate.z) as i32;
    for south in -5..door {
        let p = [gate.x, gate.z + south as f32];
        assert!(town.solids.clear(p, 0.4), "{south} m south of the gate");
        assert!(town.ground.at(p[0], p[1]).walkable());
    }
    town
}

#[test]
fn one_can_go_straight_to_every_place_of_a_town() {
    let country = country();
    // Tastyleaf stands half on the water, and Deltacross on the islands of a delta.
    for id in ["sanbi", "tastyleaf", "deltacross", "waterfall"] {
        let layout = Layout::read(id, &read(&format!("drafts/layouts/{id}.json"))).unwrap();
        let town = raise(&layout, None, &country).expect("the town raises");
        for spot in &town.spots {
            let (at, yaw) = town.visit(&spot.id).expect("every spot can be gone to");
            assert!(
                town.ground.at(at[0], at[1]).walkable() && town.solids.clear(at, 0.3),
                "one stands on free, dry ground before {}",
                spot.id
            );
            let far = (at[0] - spot.at[0]).hypot(at[1] - spot.at[1]);
            assert!(far < 450.0, "{} is {far} m away", spot.id);
            assert!(yaw.is_finite());
        }
        assert!(town.visit("nowhere").is_none());
    }
}

#[test]
fn the_same_second_finds_the_same_people() {
    let town = sanbi(&read("drafts/layouts/sanbi.json"), &country());
    let (at, _) = town.start;
    let noon = |seconds: f64| town.people(at, 160.0, seconds, 12.0);
    assert_eq!(noon(90.0), noon(90.0));
    assert!(noon(0.0).len() > 8, "people are out at the fountain");
    let night = town.people(at, 160.0, 90.0, 2.0).len();
    assert!(
        night * 3 < noon(90.0).len(),
        "few are out at night: {night}"
    );
    for second in 0..60 {
        for p in noon(f64::from(second)) {
            assert!(town.solids.clear(p.at, 0.3), "nobody walks through a wall");
            assert!(town.ground.at(p.at[0], p.at[1]).walkable());
        }
    }
}

/// "The houses near a castle are usually three stories tall and get to one story or two stories the farther it goes from
/// the center", and in Tolerideme they are "very strictly organized and very neatly packed" (Deovandski, 2026-12-30).
#[test]
fn houses_stand_as_the_atlas_says() {
    let country = country();
    let lots = |t: &Town| -> Vec<(f32, Thing, u8)> {
        let castle = t.things.iter().find(|c| c.stand == Stand::CastleHouse);
        let [x, z] = castle.map_or([0.0; 2], |c| [c.x, c.z]);
        t.things
            .iter()
            .filter(|h| h.lot.is_some())
            .filter_map(|h| match h.stand {
                Stand::Building(b) => Some(((h.x - x).hypot(h.z - z), *h, b.floors)),
                _ => None,
            })
            .collect()
    };
    let town = sanbi(&read("drafts/layouts/sanbi.json"), &country);
    let all = lots(&town);
    let mean = |from: f32, to: f32| {
        let some = all.iter().filter(|h| (from..to).contains(&h.0));
        let floors: Vec<f32> = some.map(|h| f32::from(h.2)).collect();
        assert!(floors.len() > 20, "{} houses", floors.len());
        floors.iter().sum::<f32>() / floors.len() as f32
    };
    let steps = [
        mean(0.0, 150.0),
        mean(150.0, 335.0),
        mean(335.0, 520.0),
        mean(520.0, 4000.0),
    ];
    println!("Sanbi's floors, from the castle out: {steps:?}");
    assert_eq!(steps[0], 3.0);
    assert!(steps.windows(2).all(|s| s[0] > s[1]), "{steps:?}");
    assert!((1.3..1.7).contains(&steps[3]), "{steps:?}");
    // "Widths of 5 to 10 metres in Sanbi and 7 in Tolerideme, with 3 metres per storey."
    for (_, h, floors) in &all {
        assert!((5.0..=10.0).contains(&h.w) && (4.5..=9.0).contains(&h.d));
        assert_eq!(h.high, f32::from(*floors) * 3.0);
    }

    let layout = Layout::read("tolerideme", &read("drafts/layouts/tolerideme.json")).unwrap();
    let town = raise(&layout, None, &country).expect("Tolerideme raises");
    let all = lots(&town);
    assert!(all.len() > 1000, "{} houses", all.len());
    let first = &all[0].1;
    assert_eq!([first.w, first.d], [7.0, 9.0]);
    for (_, h, floors) in &all {
        assert_eq!(*floors, 5);
        assert!((h.w - first.w).abs() < 0.001 && (h.d - first.d).abs() < 0.001);
        // Only the door may be on the other side, where a row looks at the other street.
        let look = |h: &Thing| match h.stand {
            Stand::Building(b) => (b.roof, b.wall),
            _ => unreachable!("only buildings are in the list"),
        };
        assert_eq!(look(h), look(first), "nearly identical");
    }
    // Wall to wall: whoever has a next house in the row touches it to the millimetre.
    let touching = all
        .windows(2)
        .filter(|p| {
            let (a, b) = (&p[0].1, &p[1].1);
            let far = (a.x - b.x).hypot(a.z - b.z);
            a.turn == b.turn && (far - a.w).abs() < 0.001
        })
        .count();
    println!("{touching} of {} touch the next one", all.len());
    assert!(touching * 10 > all.len() * 7, "{touching} of {}", all.len());
}

/// The Atlas has every street lamp of Sanbi (Vol 2, chapter 2: brick posts in the middle of the streets, equally spaced).
#[test]
fn lamps_stand_where_the_atlas_has_them() {
    let country = country();
    let town = sanbi(&read("drafts/layouts/sanbi.json"), &country);
    let told: usize = country.rows.of("sanbi").map(|r| r.at.len()).sum();
    let lamps: Vec<&Thing> = town
        .things
        .iter()
        .filter(|t| matches!(t.stand, Stand::Model(n) if town.models[usize::from(n)].row))
        .collect();
    assert!(told > 500, "{told}");
    // Three are right at the shore, which wanders a little here, and stand in its water.
    assert_eq!(told - lamps.len(), 3);
    assert!(lamps.iter().all(|l| !town.ground.at(l.x, l.z).wet()));
    let own = |t: &&Thing| matches!(t.stand, Stand::Sprite(town::Sprite::Lamp));
    assert!(!town.things.iter().any(|t| own(&t)), "and no others");
    let source = town.source(lamps[0].source);
    assert_eq!(
        (source.item.as_str(), source.origin.basis.as_str()),
        ("main-street-1", "proposed")
    );
    assert!(source.origin.source.contains("Vol 2"));

    // One sees the castle from where a walk begins, and not the back of a lamp.
    let ([x, z], yaw) = town.start;
    for l in &lamps {
        let (dx, dz) = (l.x - x, l.z - z);
        let ahead = dx * yaw.sin() - dz * yaw.cos();
        let side = (dx * yaw.cos() + dz * yaw.sin()).abs();
        assert!(
            !(0.0..12.0).contains(&ahead) || side > 1.5,
            "{side} m beside it"
        );
    }

    // Nobody walks or drives through one.
    let near = |p: [f32; 2], r: f32| lamps.iter().any(|l| (l.x - p[0]).hypot(l.z - p[1]) < r);
    let mut seen = [0; 2];
    for second in (0..600).step_by(10) {
        let at = [0.0, -40.0];
        for p in town.people(at, 160.0, f64::from(second), 12.0) {
            seen[0] += 1;
            assert!(!near(p.at, 0.7) || p.stays, "somebody at {:?}", p.at);
        }
        for b in town.animals(at, 160.0, f64::from(second), 12.0) {
            if b.animal == town::Animal::Egua {
                seen[1] += 1;
                assert!(!near(b.at, 1.4), "a wagon at {:?}", b.at);
            }
        }
    }
    assert!(seen[0] > 500 && seen[1] > 20, "{seen:?}");
}

/// Every spot of Sanbi that somebody could take a picture from has the Atlas's own numbers, and they lead back to it.
#[test]
fn a_spot_in_the_atlas_s_numbers_is_the_same_spot() {
    let town = sanbi(&read("drafts/layouts/sanbi.json"), &country());
    let far = |a: V2, b: V2| (a[0] - b[0]).hypot(a[1] - b[1]);
    let same = |p: V2| {
        let pin = town.pin(p.map(f64::from)).unwrap();
        assert!(far(town.unpin(&pin).unwrap(), p) < 0.05, "{pin:?}");
        pin
    };
    assert_eq!(same(town.start.0).view, "sanbi");
    // Inside the castle's walls it is the plan of the grounds, whose house has its middle at 320, 138.
    let grounds = town.grounds.as_ref().unwrap();
    let pin = |view: &str, room: Option<&str>, at| Pin {
        view: view.into(),
        room: room.map(String::from),
        at,
    };
    let lawn = town
        .unpin(&pin(&grounds.view, None, [120.0, 200.0]))
        .unwrap();
    assert!(town.holds(lawn));
    assert_eq!(same(lawn).view, "sanbi-castle-grounds");
    // In its rooms it is the plan of the floor, and the room has its name.
    for (view, room, at) in [
        ("sanbi-castle-2", "monarchy-office", [510.0, 250.0]),
        ("sanbi-castle-2", "king-maids-office", [510.0, 142.0]),
        ("sanbi-castle-1", "kitchen", [500.0, 142.0]),
    ] {
        let there = town.unpin(&pin(view, Some(room), at)).unwrap();
        let back = same(there);
        assert_eq!(
            (back.view.as_str(), back.room.as_deref()),
            (view, Some(room))
        );
        assert!((back.at[0] - at[0]).abs() + (back.at[1] - at[1]).abs() < 0.2);
        assert!(town.enter_view(&back).is_some());
    }
    // An embassy is cut open: the Atlas has which floor, and how far to the right.
    let floor = pin("embassy", Some("floor-3"), [300.0, 276.0]);
    let there = town.unpin(&floor).unwrap();
    assert_eq!(town.pin(there.map(f64::from)).unwrap().room, floor.room);
    // Nobody can stand in a view of another place.
    assert_eq!(town.unpin(&pin("tolerideme-castle", None, [0.0; 2])), None);
}

/// Everything that the Atlas has in the castle's rooms stands there, nothing else does, and one can walk around it.
#[test]
fn the_castle_has_the_furniture_of_the_atlas() {
    let (country, sides) = (country(), country().sides);
    let mut town = sanbi(&read("drafts/layouts/sanbi.json"), &country);
    town.open_all();
    for (view, least) in [("sanbi-castle-1", 44), ("sanbi-castle-2", 63)] {
        let id = format!("sanbi-sanbi-castle/{view}");
        let room = town.rooms.iter().find(|r| r.id == id).unwrap();
        // Its windows and its doors are models too, but no things of the list.
        let told = &country.things[view].things;
        assert!(told.len() >= least, "{view}: {}", told.len());
        let listed = |t: &&Thing| told.iter().any(|p| p.id == town.source(t.source).item);
        let pieces: Vec<&Thing> = room.things.iter().filter(listed).collect();
        assert_eq!(pieces.len(), told.len(), "{view}");
        let drawn = |t: &&Thing| matches!(t.stand, Stand::Piece(_) | Stand::Fitting { .. });
        assert!(pieces.iter().all(drawn));
        assert!(
            !room
                .things
                .iter()
                .any(|t| matches!(t.stand, Stand::Furniture(_)))
        );
        let file = format!("models/places/{view}.json");
        assert!(
            pieces
                .iter()
                .all(|t| town.file(t.source) == file && town.source(t.source).origin.line > 5)
        );
        // From where one comes in, in steps of a quarter of a metre, to every room of the floor.
        let (from, _) = town.enter(&id).unwrap();
        let spot = |[i, j]: [i32; 2]| [from[0] + i as f32 * 0.25, from[1] + j as f32 * 0.25];
        let free = |p: V2| town.room_at(p) == town.room_at(from) && town.push_out(p, 0.3).is_none();
        let mut seen = std::collections::HashSet::from([[0, 0]]);
        let mut next = vec![[0, 0]];
        while let Some([i, j]) = next.pop() {
            for to in [[i + 1, j], [i - 1, j], [i, j + 1], [i, j - 1]] {
                if free(spot(to)) && seen.insert(to) {
                    next.push(to);
                }
            }
        }
        let reached: std::collections::HashSet<_> = seen
            .iter()
            .filter_map(|n| town.pin(spot(*n).map(f64::from))?.room)
            .collect();
        for c in sides.rooms.iter().filter(|c| c.view == view) {
            assert!(reached.contains(&c.id), "one can walk to {}, {view}", c.id);
            // Whoever asks for the room stands in it.
            let pin = Pin {
                view: view.into(),
                room: Some(c.id.clone()),
                at: [0.0; 2],
            };
            let (at, _) = town.enter_view(&pin).unwrap();
            let there = town.pin(at.map(f64::from)).and_then(|p| p.room);
            assert_eq!(there.as_ref(), Some(&c.id));
        }
    }
}

/// Somebody with a name stands where the Atlas has them, looks as it says, and is there when it says.
#[test]
fn one_finds_somebody_by_name() {
    let country = country();
    let mut town = sanbi(&read("drafts/layouts/sanbi.json"), &country);
    // Where somebody is on a day: the view and the room.
    let room = |town: &Town, id: &str, hour: f32| {
        let (p, room) = town.find(id, 0.0, hour)?;
        assert_eq!(room, town.room_at(p.at));
        assert!(
            town.push_out(p.at, 0.2).is_none(),
            "{id} stands in something"
        );
        let pin = town.pin(p.at.map(f64::from))?;
        Some((pin.view, pin.room))
    };
    let at = |view: &str, room: &str| Some((view.to_string(), Some(room.to_string())));
    let castle = |room: &str| at("sanbi-castle-2", room);
    assert_eq!(
        room(&town, "eiri-sanbi-royal", 12.0),
        castle("king-maids-office")
    );
    // The hours and the days are the Atlas's.
    let outside = Some(("sanbi".to_string(), None));
    assert_eq!(room(&town, "eiri-sanbi-royal", 19.0), outside);
    assert_eq!(
        room(&town, "itagiba-sanbi-royal", 12.0),
        castle("monarchy-office")
    );
    assert_eq!(
        room(&town, "itagiba-sanbi-royal", 19.0),
        at("sanbi-castle-south", "main")
    );
    assert_eq!(
        room(&town, "gabiro-sanbi-royal", 12.0),
        at("sanbi-castle-southwest", "main")
    );
    assert_eq!(room(&town, "harry-sanbi", 12.0), None);
    town.date = [1039, 1, 14];
    assert_eq!(room(&town, "gabiro-sanbi-royal", 12.0), None);
    assert_eq!(
        room(&town, "harry-sanbi", 12.0),
        at("sanbi-castle-1", "atrium")
    );

    let eiri = country
        .roster
        .named
        .iter()
        .find(|s| s.id == "eiri-sanbi-royal")
        .unwrap();
    let (p, _) = town.find(&eiri.id, 0.0, 12.0).unwrap();
    assert_eq!(Some(p.build.high), eiri.looks.tall);
    let guise = p.build.guise.unwrap();
    assert_eq!(
        guise.colours[1],
        eiri.looks
            .colours
            .get("hair")
            .and_then(|c| atlas::colour(c))
    );
    let outfit = &town.outfits[usize::from(guise.body)];
    assert_eq!(Some(&outfit.model), eiri.looks.model.as_ref());
    assert_eq!(outfit.wears.len(), eiri.looks.wears.len());

    // Whoever the Atlas made up walks, and always in the same street.
    let one = town.named.iter().find(|n| !n.lore).unwrap();
    let find = |seconds: f64| town.find(&one.id, seconds, 12.0).unwrap().0.at;
    let (now, later) = (find(0.0), find(10.0));
    let gone = (now[0] - later[0]).hypot(now[1] - later[1]);
    assert!(gone > 5.0 && gone < 16.0, "ten seconds on foot: {gone}");
    // Everybody else is dressed as one of them.
    let crowd = town.people([0.0; 2], 9e9, 0.0, 12.0);
    let bare = crowd.iter().filter(|p| p.build.guise.is_none()).count();
    assert!(
        crowd.len() > 300 && bare == 0,
        "{bare} of {} have no clothes",
        crowd.len()
    );
}

/// The things that the novels' pictures show are found by their id on the Atlas. One that is called something else there
/// one day would lose its look without a word.
#[test]
fn what_the_novels_show_is_in_the_castle() {
    let country = country();
    let town = sanbi(&read("drafts/layouts/sanbi.json"), &country);
    let mut looks: Vec<(Look, f32)> = Vec::new();
    for t in town.rooms.iter().flat_map(|r| &r.things) {
        if let Stand::Piece(p) = t.stand {
            looks.push((p.look, t.x));
        }
    }
    let count = |look| looks.iter().filter(|l| l.0 == look).count();
    for look in [
        Look::Drawers,
        Look::Bottles,
        Look::GoldRim,
        Look::DartBags,
        Look::Hood,
        Look::Coema,
        Look::CappedKingMaid,
        Look::OldKingMaid,
        Look::Family,
        Look::WorldMap,
    ] {
        assert_eq!(count(look), 1, "{look:?}");
    }
    assert_eq!(count(Look::Tufted), 2);
    assert_eq!(count(Look::Binders), 3);
    assert!(count(Look::RedSeat) > 8);
    // The king-maid with the cap hangs between the other two.
    let x = |look| looks.iter().find(|l| l.0 == look).unwrap().1;
    let [old, cap, coema] = [Look::OldKingMaid, Look::CappedKingMaid, Look::Coema].map(x);
    assert!((old < cap) == (cap < coema));
}

/// The castle's rooms have the walls that the Atlas has told, with every window and every door where it says, and no other.
#[test]
fn the_castle_has_the_walls_of_the_atlas() {
    let country = country();
    let mut town = sanbi(&read("drafts/layouts/sanbi.json"), &country);
    // Shut, a door is in the way (`doors.rs`).
    town.open_all();
    for view in ["sanbi-castle-1", "sanbi-castle-2"] {
        let id = format!("sanbi-sanbi-castle/{view}");
        let room = town.rooms.iter().find(|r| r.id == id).unwrap();
        let told = &country.things[view];
        let old = |t: &Thing| matches!(t.stand, Stand::Panel(..) | Stand::Slab { .. });
        assert!(!room.things.iter().any(old), "{view} has no other walls");
        let holes: Vec<town::Hole> = room.inner.faces.iter().filter_map(|f| f.hole).collect();
        // A door between two rooms is a hole in the wall of each.
        let inner = told.openings.iter().filter(|o| o.rooms.len() == 2).count();
        assert_eq!(holes.len(), told.openings.len() + inner, "{view}");
        assert_eq!(room.inner.leaves.len(), inner, "{view}");
        for o in &told.openings {
            let fits = |t: &&Thing| town.source(t.source).item == o.id;
            let t = room.things.iter().find(fits).expect(&o.id);
            assert!(town.source(t.source).origin.line > 5, "{}", o.id);
            let Stand::Fitting { model, up, .. } = t.stand else {
                panic!("{} is no model", o.id);
            };
            let shape = &town.models[usize::from(model)].shape;
            assert_eq!((&shape.id, up), (&o.model, o.up), "{}", o.id);
            // One walks through a door between two rooms, and through no window and no wall beside it.
            let (s, c) = t.turn.sin_cos();
            let across = |on: f32, side: f32| {
                let at = [t.x + s * on + c * side, t.z - c * on + s * side];
                town.push_out(at, 0.3).is_none() && town.room_at(at) == town.room_at([t.x, t.z])
            };
            let way = |side: f32| (-5..=5i8).all(|k| across(f32::from(k) * 0.1, side));
            assert_eq!(way(0.0), o.rooms.len() == 2, "{}", o.id);
            assert!(!way(1.5), "beside {}", o.id);
        }
        let colours: Vec<[u8; 3]> = room.inner.faces.iter().map(|f| f.coat.colour).collect();
        for s in &told.surfaces {
            let foot = |f: &town::Face| f.skirting.is_some_and(|k| k.1 == s.colour.0);
            let there = colours.contains(&s.colour.0) || room.inner.faces.iter().any(foot);
            assert!(there, "{}, {view}", s.id);
        }
        // The guards stand at their posts, and are guards.
        let posts = &room.inner.posts;
        assert_eq!(posts.len(), told.posts.len());
        let own = |p: &town::Person| p.build.guise.is_some_and(|g| g.guard);
        assert!(posts.iter().all(|p| own(&p.1)), "they wear what guards do");
    }
}

/// The doors between the castle's rooms are opened by hand too: shut, they are in the way, and the one that swings both
/// ways opens away from whoever comes.
#[test]
fn the_castle_s_doors_are_opened_by_hand() {
    let country = country();
    let mut town = sanbi(&read("drafts/layouts/sanbi.json"), &country);
    let leaves = |town: &Town| -> Vec<(usize, usize)> {
        let doors = town.doors.iter().enumerate();
        let doors = doors.filter_map(|(n, d)| match d.way {
            Way::Leaf(k) => Some((n, k)),
            _ => None,
        });
        doors.collect()
    };
    let all = leaves(&town);
    assert!(all.len() >= 8, "{}", all.len());
    for (n, k) in all {
        let d = town.doors[n].clone();
        let what = &town.source(d.source).item.clone();
        let both = town.rooms[d.room].inner.leaves[k].both;
        let mid = d.sides[0].at;
        let spot = |on: f32| [0, 1].map(|i| mid[i] + d.into[i] * on);
        let free = |town: &Town| {
            (-3..=3i8).all(|k| town.push_out(spot(f32::from(k) * 0.1), 0.3).is_none())
        };
        for from in [-0.9, 0.9] {
            assert!(!free(&town), "{what} is shut");
            assert_eq!(town.use_door(n, spot(from)), None, "{what}");
            town.swing(spot(from), 1.0);
            assert!(free(&town), "{what} is open");
            let away = both && from < 0.0;
            assert_eq!(town.doors[n].open < 0.0, away, "{what} from {from}");
            town.swing([0.0, 1e5], 1.0);
        }
    }
}
