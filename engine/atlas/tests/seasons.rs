//! The seasons, held to the Atlas's own worked examples.

use atlas::{Season, Seasons, Turn, Weathers};

fn read(file: &str) -> String {
    let path = format!("{}/../../atlas/{file}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn seasons() -> Seasons {
    Seasons::read("seasons", &read("seasons/seasons.json")).unwrap()
}

#[test]
fn every_day_has_the_season_the_atlas_says() {
    #[derive(serde::Deserialize)]
    struct Examples {
        look: Vec<(f64, Season, Season, f64)>,
    }
    let seasons = seasons();
    let examples: Examples = serde_json::from_str(&read("seasons/examples.json")).unwrap();
    assert!(examples.look.len() > 100);
    for (day, from, to, part) in examples.look {
        let on = seasons.on(day);
        assert_eq!((on.from, on.to), (from, to), "day {day}");
        assert!(
            (on.part - part).abs() < 1e-5,
            "day {day}: {} and {part}",
            on.part
        );
    }
}

#[test]
fn four_times_the_next_season_is_a_year() {
    let seasons = seasons();
    let mut day = 1100.0 * 365.0 + 10.4;
    let first = day;
    let mut seen = vec![];
    for _ in 0..5 {
        day += seasons.to_next(day);
        let on = seasons.on(day);
        assert_eq!(on, Turn::whole(on.to), "the middle of a season is no turn");
        seen.push(on.to);
    }
    // It begins on the way to spring.
    use Season::*;
    assert_eq!(seen, [Summer, Fall, Winter, Spring, Summer]);
    assert!((365.0..600.0).contains(&(day - first)));
}

#[test]
fn snow_lies_where_it_snowed_and_melts_again() {
    let (seasons, weathers) = (
        seasons(),
        Weathers::read("weather", &read("weather/weather.json")).unwrap(),
    );
    // A year in the mountains, and one on the coast.
    let year = |zone: &str, at: [f64; 2]| -> Vec<f64> {
        let climate = weathers.climate(zone, None).unwrap();
        (0..365 * 4)
            .map(|q| 1100.0 * 365.0 + f64::from(q) / 4.0)
            .map(|day| seasons.snow(day, at, &weathers, &climate))
            .collect()
    };
    let coast = year("coast", [900.0, 900.0]);
    assert!(coast.iter().all(|c| (0.0..=1.0).contains(c)));
    let white = |days: &[f64]| days.iter().filter(|c| **c > 0.5).count();
    let peaks = year("peaks", [1500.0, 300.0]);
    let (low, high) = (white(&coast), white(&peaks));
    assert!(
        low < high && high > 40 && high < 365 * 4,
        "{low}, {high} quarters"
    );
    // The same date always looks the same.
    assert_eq!(coast[..40], year("coast", [900.0, 900.0])[..40]);
}
