//! Whoever is in a street goes along it without a jump, and nobody disappears before one's eyes.

use atlas::{Creatures, Houses, Layout, Looks, Rows, Scenery, Shops, Sides, View, WorldMap};
use std::collections::HashMap;
use town::{Animal, Country, Town, raise};

fn town(id: &str) -> Town {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../atlas");
    let read = |file: &str| std::fs::read_to_string(format!("{folder}/{file}")).unwrap();
    let country = Country {
        scenery: Scenery::read("scenery", &read("drafts/scenery.json")).unwrap(),
        looks: Looks::read("looks", &read("drafts/pixel.json")).unwrap(),
        names: WorldMap::read("map", &read("world/world-map.json"))
            .unwrap()
            .names(),
        sides: Sides::read("sides", &read("drafts/sides.json")).unwrap(),
        crowd: atlas::Life::read("life", &read("life/life.json"))
            .unwrap()
            .town,
        houses: Houses::read("houses", &read("models/houses.json")).unwrap(),
        homes: atlas::Homes::default(),
        shops: Shops::read("shops", &read("shops/shops.json")).unwrap(),
        rows: Rows::read("rows", &read("models/made/street-lamps.json")).unwrap(),
        folk: atlas::Folk::read("folk", &read("models/made/folk.json")).unwrap(),
        roster: atlas::Roster::read("roster", &read("models/made/roster.json")).unwrap(),
        creatures: Creatures::read("creatures", &read("models/creatures.json")).unwrap(),
        things: HashMap::new(),
        models: HashMap::new(),
        steep: Default::default(),
    };
    let layout = Layout::read(id, &read(&format!("drafts/layouts/{id}.json"))).unwrap();
    let view = View::read(id, &read(&format!("views/{id}.json"))).ok();
    raise(&layout, view.as_ref(), &country).unwrap()
}

/// How long a frame takes, and how far off the edge of what one looks at begins.
const FRAME: f64 = 0.05;
const FAR: f32 = 90.0;

fn gap(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// Follows everybody from one frame to the next, and gives back who has jumped farther than `most` or is gone. `at` tells
/// where they are, and which way they go.
fn lost(
    from: [f32; 2],
    frames: u32,
    most: f32,
    all: impl Fn(f64) -> Vec<([f32; 2], [f32; 2])>,
) -> (usize, Vec<String>) {
    let mut wrong = vec![];
    let mut seen = 0;
    for start in [0.0, 311.0, 1207.0] {
        let mut before = all(start);
        for n in 1..=frames {
            let now = start + f64::from(n) * FRAME;
            let after = all(now);
            for (at, way) in before.iter().filter(|b| gap(b.0, from) < FAR) {
                seen += 1;
                let mut near = after.iter().filter(|a| gap(a.0, *at) < most).peekable();
                if near.peek().is_none() {
                    wrong.push(format!("{at:?} is gone after {now} s"));
                    continue;
                }
                // On, or turned round.
                let dot = |a: [f32; 2]| a[0] * way[0] + a[1] * way[1];
                let on = |a: [f32; 2]| dot([a[0] - at[0], a[1] - at[1]]);
                if !near.all(|a| on(a.0) < -0.02 && dot(a.1) > 0.0) {
                    continue;
                }
                wrong.push(format!("{at:?} went back after {now} s"));
            }
            before = after;
        }
    }
    (seen, wrong)
}

const TOWNS: [&str; 5] = ["sanbi", "forway", "tolerideme", "endlessfog", "long-bridge"];

/// "people hitching sometimes teleporting a meter or so backwards" (Deovandski, 2026-12-31).
#[test]
fn nobody_in_a_street_jumps_or_disappears() {
    for id in TOWNS {
        let town = town(id);
        let from = town.start.0;
        let (seen, wrong) = lost(from, 1200, 0.12, |seconds| {
            let people = town.people(from, FAR + 10.0, seconds, 12.0);
            people.iter().map(|p| (p.at, p.way)).collect()
        });
        assert!(seen > 5_000, "{id}: {seen}");
        assert!(
            wrong.is_empty(),
            "{id}: {} of {seen}, {:?}",
            wrong.len(),
            &wrong[..3.min(wrong.len())]
        );
    }
}

/// "wagons and people just disappearing too" (Deovandski, 2026-12-31).
#[test]
fn no_wagon_jumps_or_disappears() {
    for id in ["sanbi", "forway", "tolerideme"] {
        let town = town(id);
        let from = town.start.0;
        let (seen, wrong) = lost(from, 4000, 0.35, |seconds| {
            let all = town.animals(from, FAR + 10.0, seconds, 12.0);
            let wagons = all.iter().filter(|b| b.animal == Animal::Egua);
            // What it does in a bow, where its two ends go around each other, is no way back.
            wagons.map(|b| (b.at, [0.0; 2])).collect()
        });
        assert!(seen > 1_000, "{id}: {seen}");
        assert!(
            wrong.is_empty(),
            "{id}: {} of {seen}, {:?}",
            wrong.len(),
            &wrong[..3.min(wrong.len())]
        );
    }
}

/// At night fewer people are out than by day. Whoever is in the picture when the hour changes stays there until one looks
/// away.
#[test]
fn nobody_goes_home_before_ones_eyes() {
    let town = town("sanbi");
    let (from, yaw) = town.start;
    let watched = town::Watched::default();
    let at = |frame: u32, yaw: f32| {
        watched.look(from, yaw);
        let now = town::Moment {
            seconds: f64::from(frame) * FRAME,
            // From half past six in the evening to midnight.
            hour: (18.5 + frame as f32 * 0.005).min(23.9),
            watched: Some(&watched),
        };
        let ahead = |p: [f32; 2]| {
            let to = [p[0] - from[0], p[1] - from[1]];
            let on = to[0] * yaw.sin() - to[1] * yaw.cos();
            on > 0.5 * gap(p, from)
        };
        let people = town.people_now(from, FAR, now);
        let beasts = town.animals_now(from, FAR, now);
        let all = people.iter().map(|p| p.at);
        let all = all.chain(beasts.iter().map(|b| b.at));
        all.filter(|p| ahead(*p)).collect::<Vec<_>>()
    };
    let mut before = at(0, yaw);
    let first = before.len();
    assert!(first > 20, "{first}");
    for frame in 1..1200 {
        let after = at(frame, yaw);
        for p in before.iter().filter(|p| gap(**p, from) < FAR - 2.0) {
            // Whoever walks out of the picture to a side isn't gone.
            let to = [p[0] - from[0], p[1] - from[1]];
            let on = to[0] * yaw.sin() - to[1] * yaw.cos();
            if on > 0.6 * gap(*p, from) && gap(*p, from) > 3.0 {
                let near = after.iter().any(|q| gap(*p, *q) < 0.6);
                assert!(near, "{p:?} is gone in frame {frame}");
            }
        }
        before = after;
    }
    // One looks away and back.
    let back = yaw + std::f32::consts::PI;
    at(1200, back);
    at(1201, back);
    let left = at(1202, yaw).len();
    assert!(left * 2 < first, "{left} of {first}");
}

#[test]
fn bentis_live_along_the_streets_by_day() {
    let bentis = |town: &Town, at: town::V2, seconds: f64, hour: f32| {
        let mut all = town.animals(at, 60.0, seconds, hour);
        all.retain(|b| b.animal == town::Animal::Benti);
        all
    };
    for id in ["sanbi", "tolerideme", "forway", "long-bridge"] {
        let town = town(id);
        let begin = town.start.0;
        assert!(!bentis(&town, begin, 0.0, 12.0).is_empty(), "{id}");
        assert!(bentis(&town, begin, 0.0, 23.0).is_empty(), "{id}");
        assert!(bentis(&town, begin, 0.0, 4.0).is_empty(), "{id}");
        for k in 0..600 {
            let all = bentis(&town, begin, f64::from(k) * 0.31, 12.0);
            // A few, and not a flock.
            assert!(all.len() < 16, "{id}: {}", all.len());
            for b in all.iter().filter(|b| b.high < 0.01) {
                assert!(town.push_out(b.at, 0.1).is_none(), "{id}: {b:?}");
            }
        }
    }
}

/// "Forway is busier on the main roads by the way" (Deovandski, 2026-12-31): the four streets to its gates, by the Atlas's
/// `life.json`. With somebody for every 16 metres of all of its streets, 3766 people walk there.
#[test]
fn the_main_roads_of_forway_are_busier() {
    let town = town("forway");
    let people = town.people(town.start.0, 5000.0, 0.0, 12.0);
    let walking = people.iter().filter(|p| !p.stays).count();
    assert!((4200..5200).contains(&walking), "{walking}");
}
