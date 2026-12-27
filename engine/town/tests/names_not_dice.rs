//! Moves one street of Sanbi and counts what else changed (docs/decisions/04-names-not-dice.md).

use atlas::{Layout, Looks, Scenery};
use std::collections::HashMap;
use std::path::PathBuf;
use town::{Country, Thing, Town, raise};

fn read(file: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../atlas")
        .join(file);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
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
    let country = Country {
        scenery: Scenery::read("scenery", &read("drafts/scenery.json")).unwrap(),
        looks: Looks::read("looks", &read("drafts/pixel.json")).unwrap(),
    };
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
        p[0] = (p[0].as_f64().unwrap() + 3.0).into();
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
