//! The sky, checked against the table in the Atlas's own `daylight/README.md`.

use atlas::{Calendar, Sky, WorldMap};

fn read(file: &str) -> String {
    let path = format!("{}/../../atlas/{file}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn the_sun_rises_and_sets_when_the_atlas_says() {
    let world = WorldMap::read("map", &read("world/world-map.json")).unwrap();
    let sky = Sky::read("daylight", &read("daylight/daylight.json"), &world).unwrap();
    // Day of the year, then hours and minutes of sunrise and sunset.
    let days = [
        (140.0, "sanbi", [4, 5, 18, 31]),
        (140.0, "forway", [4, 54, 19, 6]),
        (140.0, "gandew", [6, 44, 20, 16]),
        (322.0, "forway", [6, 57, 17, 3]),
        (322.0, "tastyleaf", [5, 3, 15, 42]),
    ];
    for (of, place, [a, b, c, d]) in days {
        let p = world.places.iter().find(|p| p.id == place).unwrap();
        let height = |h: i32, m: i32| {
            let time = (f64::from(h) + f64::from(m) / 60.0) / 24.0;
            sky.over(1100.0 * 365.0 + of - 1.0 + time, [p.x, p.y])
                .sun
                .height
        };
        for h in [height(a, b), height(c, d)] {
            assert!((h + 0.833).abs() < 0.4, "{place} on day {of}: {h} degrees");
        }
        assert!(height(12, 0) > 25.0 && height(0, 0) < -8.0);
    }
    // A full moon stands high at midnight, and shows whole. Half a month later there is none.
    let forway = world.places.iter().find(|p| p.id == "forway").unwrap();
    let full = sky.over(sky.full_moon, [forway.x, forway.y]);
    assert!(full.lit > 0.99 && full.moon.height > 20.0, "{full:?}");
    assert!(sky.over(sky.full_moon + 14.77, [0.0, 0.0]).lit < 0.01);
}

#[test]
fn the_calendar_has_its_words() {
    let c = Calendar::read("calendar", &read("world/calendar.json")).unwrap();
    assert_eq!(c.words(0.0), "Asa 1st, 0 A.G.");
    assert_eq!(c.words(1039.0 * 365.0 + 156.5), "Paulin 72nd, 1039 A.G.");
    assert_eq!(c.words(c.beside(2026.0, 360.0)), "Adrian 81st, 1100 A.G.");
    // The walk is in the year of the Atlas's people, on the day beside today's.
    let there = c.in_year(1039, c.beside(2026.0, 360.0));
    assert_eq!(c.words(there), "Adrian 81st, 1039 A.G.");
    assert_eq!(
        (c.date(there), c.date(there + 5.0)),
        ([1039, 3, 81], [1040, 0, 1])
    );
    // February 29 is February 28's day.
    assert_eq!(c.beside(2028.0, 59.0), c.beside(2028.0, 58.0));
}
