//! This engine's weather is the Atlas's: every worked example of `weather/examples.json` comes out the same.

use atlas::{Ground, Weathers, Zones};
use serde::Deserialize;

fn file(name: &str) -> String {
    let path = format!("{}/../../atlas/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(path).unwrap()
}

fn weathers() -> Weathers {
    Weathers::read("weather.json", &file("weather/weather.json")).unwrap()
}

/// A line of the examples: the day, the half timehunk, x, y, the climate, the weather, degrees, humidity, wetness, whether
/// there is fog, and the wind to the east and to the south.
type Example = (
    f64,
    u32,
    f64,
    f64,
    String,
    String,
    f64,
    f64,
    f64,
    bool,
    f64,
    f64,
);

#[test]
fn every_example_of_the_atlas_comes_out_the_same() {
    #[derive(Deserialize)]
    struct Examples {
        examples: Vec<Example>,
    }
    let all: Examples = serde_json::from_str(&file("weather/examples.json")).unwrap();
    assert!(all.examples.len() >= 400);
    let w = weathers();
    let ground = Ground::read("ground.json", &file("weather/ground.json")).unwrap();
    for (day, hunk, x, y, climate, sort, degrees, humidity, wet, fog, east, south) in all.examples {
        let here = w.climate(&climate, None).unwrap();
        let now = w.at(day, hunk, [x, y], &here);
        let wind = w.wind(day, hunk, [x, y], &ground);
        let line = format!("day {day}, {hunk}, at {x}, {y}, {climate}: {now:?}, {wind:?}");
        assert_eq!((now.sort.name(), now.fog), (&*sort, fog), "{line}");
        for (a, b) in [
            (now.degrees, degrees),
            (now.humidity, humidity),
            (now.wet, wet),
            (wind.east, east),
            (wind.south, south),
        ] {
            assert!((a - b).abs() < 1.1e-6, "{line}, and the Atlas says {b}");
        }
    }
}

#[test]
fn a_place_has_the_climate_of_its_zone_or_its_own() {
    let zones = Zones::read("zones.json", &file("world/zones.json")).unwrap();
    assert_eq!(zones.at([2440.0, 980.0]), "sanbi-forests-west");
    assert_eq!(zones.at([-5.0, 0.0]), "");
    let w = weathers();
    let noon = |id: &str, zone: &str| {
        let here = w.place(id, zone).unwrap();
        w.at(380_000.0, 8, [2440.0, 980.0], &here).degrees
    };
    assert_eq!(noon("nowhere", ""), noon("sanbi", "sanbi-forests-west"));
    // Gandew has a height of its own in the desert.
    assert!(noon("gandew", "") != noon("nowhere", "midridge"));
}
