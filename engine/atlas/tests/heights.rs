//! This engine reads the heights of the land as the Atlas does: every spot that `elevation.json` gives to check a reader
//! by comes out the same.

use atlas::{Heights, Wet, Zones};
use serde::Deserialize;

const FILE: &str = "elevation/made/elevation.json";

fn file(name: &str) -> String {
    let path = format!("{}/../../atlas/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(path).unwrap()
}

fn zones() -> Zones {
    Zones::read("zones.json", &file("world/zones.json")).unwrap()
}

/// How rugged each zone is, as long as the Atlas doesn't say it.
const PROPOSAL: &str = include_str!("../../../proposals/elevation/rugged.json");

fn heights() -> Heights {
    Heights::read(FILE, &file(FILE), &zones(), PROPOSAL).unwrap()
}

#[test]
fn every_example_of_the_atlas_comes_out_the_same() {
    #[derive(Deserialize)]
    struct Example {
        x: f64,
        y: f64,
        metres: f64,
    }
    #[derive(Deserialize)]
    struct Examples {
        examples: Vec<Example>,
    }
    let all: Examples = serde_json::from_str(&file(FILE)).unwrap();
    assert!(all.examples.len() > 5);
    let heights = heights();
    for e in all.examples {
        let found = heights.at([e.x, e.y]);
        assert!(
            (found - e.metres).abs() <= 0.1,
            "{}, {}: {found} and not {}",
            e.x,
            e.y,
            e.metres
        );
    }
}

#[test]
fn the_website_gets_the_same_heights() {
    let heights = heights().without_floors();
    let text = serde_json::to_string(&heights).unwrap();
    assert_eq!(serde_json::from_str::<Heights>(&text).unwrap(), heights);
}

#[test]
fn a_cliff_stays_a_cliff_and_a_lake_level() {
    let heights = heights().without_floors();
    // Across the edge of the Buhraies Plains, from every spot of the grid to the next one.
    let ([wide, high], step) = heights.grid();
    let mut breaks = 0;
    for (i, j) in (0..high).flat_map(|j| (0..wide - 1).map(move |i| (i, j))) {
        for n in 0..5 {
            let at = |k: f64| {
                [
                    (i as f64 + (f64::from(n) + k) / 5.0) * step,
                    j as f64 * step,
                ]
            };
            if (heights.at(at(0.0)) - heights.at(at(1.0))).abs() > 1200.0 {
                breaks += 1;
            }
        }
    }
    assert!(breaks > 30, "only {breaks} cliffs");
    // The middle of the Tolerideme Sea is a lake on top of it, and the middle of the ocean is the sea.
    let levels: std::collections::BTreeSet<i64> = (0..high)
        .flat_map(|j| (0..wide).map(move |i| [i, j].map(|n| n as f64 * 10.0)))
        .filter_map(|at| match heights.water(at) {
            Wet::Level(v) => Some(v as i64),
            Wet::Stream(_) => None,
        })
        .collect();
    assert!(levels.contains(&0) && levels.contains(&2170), "{levels:?}");
}

#[test]
fn a_file_of_another_format_is_refused() {
    let text = file(FILE).replacen("\"format\": 1", "\"format\": 2", 1);
    let said = Heights::read(FILE, &text, &zones(), PROPOSAL)
        .unwrap_err()
        .0;
    assert!(said.contains("its format is 2"), "{said}");
}

/// Every zone is one that the map has, and whoever writes one wrong hears of it.
#[test]
fn how_rugged_a_zone_is_comes_from_the_proposal_until_the_atlas_says_it() {
    let heights = heights();
    let fuhrair = [1083.0, 1007.0];
    let nari = [700.0, 1560.0];
    assert!(heights.rugged(fuhrair) > 0.9);
    assert_eq!(heights.rugged(nari), 0.0);
    let text = file(FILE);
    let said = text.replacen("\"metres\":850", "\"rugged\":0.5,\"metres\":850", 1);
    assert_ne!(said, text);
    let said = Heights::read(FILE, &said, &zones(), PROPOSAL).unwrap();
    assert!(
        (said.rugged(fuhrair) - 0.5).abs() < 0.01,
        "the Atlas's own counts"
    );
    let wrong = PROPOSAL.replacen("\"rugged\": 1", "\"rugged\": 3", 1);
    let wrong = Heights::read(FILE, &text, &zones(), &wrong).unwrap_err().0;
    assert!(wrong.contains("3 rugged"), "{wrong}");
}
