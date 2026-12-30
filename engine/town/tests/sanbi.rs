//! Sanbi, raised from the Atlas's own file: where every walk begins, and what changes when one of its streets moves
//! (docs/decisions/04-names-not-dice.md).

use atlas::{Layout, Looks, Scenery, Sides, WorldMap};
use std::collections::HashMap;
use std::path::PathBuf;
use town::{Country, Stand, Thing, Town, raise};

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
    }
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

/// Every walk begins here (Deovandski, 2026-12-27: the fountain in front, and the castle behind it), so it has to stay a
/// good place to begin.
#[test]
fn a_walk_begins_at_the_fountain_in_front_of_the_castle() {
    let town = sanbi(&read("drafts/layouts/sanbi.json"), &country());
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
        .find(|t| t.stand == Stand::Fountain)
        .expect("Sanbi has a fountain");
    let (dx, dz) = (fountain.x - x, fountain.z - z);
    assert!(
        (12.0..30.0).contains(&dx.hypot(dz)),
        "the fountain is {} m away",
        dx.hypot(dz)
    );
    assert!((dx.atan2(-dz) - yaw).abs() < 0.2, "one looks at it");
    let castle = town.things.iter().find(|t| t.stand == Stand::CastleHouse);
    let castle = castle.expect("the castle has its house");
    let behind = (castle.x - x).atan2(z - castle.z);
    assert!((behind - yaw).abs() < 0.4, "the castle is behind it");

    // The gate stands open: one walks straight through it, from the square to the castle's door.
    let gate = town.things.iter().find(|t| t.stand == Stand::Gatehouse);
    let gate = gate.expect("the castle has its gate");
    for south in -5..12 {
        let p = [gate.x, gate.z + south as f32];
        assert!(town.solids.clear(p, 0.4), "{south} m south of the gate");
        assert!(town.ground.at(p[0], p[1]).walkable());
    }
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
