//! The great buildings of the capitals stand where one sees them, and one can walk up to their doors.

use atlas::{Layout, Looks, Scenery, Sides, View, WorldMap};
use town::{Country, Kind, Roof, Sprite, Stand, Thing, Town, raise};

fn read(file: &str) -> String {
    let path = format!("{}/../../atlas/{file}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn town(id: &str) -> Town {
    let country = Country {
        scenery: Scenery::read("scenery", &read("drafts/scenery.json")).unwrap(),
        looks: Looks::read("looks", &read("drafts/pixel.json")).unwrap(),
        names: WorldMap::read("map", &read("world/world-map.json"))
            .unwrap()
            .names(),
        sides: Sides::read("sides", &read("drafts/sides.json")).unwrap(),
    };
    let layout = Layout::read(id, &read(&format!("drafts/layouts/{id}.json"))).unwrap();
    let view = View::read(id, &read(&format!("views/{id}.json"))).unwrap();
    raise(&layout, Some(&view), &country).unwrap()
}

/// The passages of a town that aren't doors or stairs of a house.
fn streets(town: &Town) -> impl Iterator<Item = &town::Passage> {
    let inside = |at| town.room_at(at).is_some();
    let ways = town.passages.iter();
    ways.filter(move |p| !inside(p.at) && !inside(p.to.0))
}

fn find(town: &Town, stand: Stand) -> Thing {
    let found = town.things.iter().find(|t| t.stand == stand);
    *found.unwrap_or_else(|| panic!("{} has no {stand:?}", town.id))
}

/// One starts on a street, looks at it, and it isn't so near that one sees only a wall.
fn starts_before(town: &Town, great: Thing) {
    let ([x, z], yaw) = town.start;
    let (dx, dz) = (great.x - x, great.z - z);
    assert!((dx.atan2(-dz) - yaw).abs() < 0.01);
    assert!((50.0..330.0).contains(&dx.hypot(dz)), "{}", dx.hypot(dz));
}

#[test]
fn forways_streets_lead_to_its_palace() {
    let town = town("forway");
    let palace = find(&town, Stand::Palace);
    starts_before(&town, palace);
    // Over the northern bridge to the door.
    for north in 19..56 {
        let p = [palace.x, palace.z - north as f32];
        assert!(town.solids.clear(p, 0.4), "{north} m north of the palace");
        assert!(town.ground.at(p[0], p[1]).walkable(), "{north} m north");
    }
    // "About triple the height of Sanbi's embassy" (the World Lore, City.md).
    let near = |t: &&Thing| (t.x - palace.x).hypot(t.z - palace.z) < 250.0;
    let houses = town.things.iter().filter(near);
    let houses = houses.filter(|t| t.lot.is_some()).count();
    assert!(houses > 100, "the city goes up to the palace: {houses}");
}

#[test]
fn tolerideme_has_its_castle_and_an_embassy_a_third_of_forways() {
    let town = town("tolerideme");
    starts_before(&town, find(&town, Stand::BrickTower));
    assert_eq!(find(&town, Stand::Embassy).high * 3.0, 63.0);
}

#[test]
fn a_walk_in_tastyleaf_begins_in_sight_of_its_tree() {
    let town = town("tastyleaf");
    let tree = find(&town, Stand::TastyleafTree);
    starts_before(&town, tree);
    // "104 meters tall and a diameter of about 45 meters" (the World Lore, Flora.md).
    assert_eq!([tree.high, tree.w], [104.0, 45.0]);
    let foot = [tree.x + 24.0, tree.z];
    assert!(
        !town.solids.clear(foot, 0.4),
        "one can't walk into its trunk"
    );
}

#[test]
fn a_walk_in_freeish_begins_in_sight_of_treetops_tree() {
    let town = town("freeish");
    starts_before(&town, find(&town, Stand::GreatTree));
}

#[test]
fn governor_state_has_a_quay_to_stand_on() {
    let town = town("freeish");
    let castle = find(&town, Stand::Castle(Roof::Green));
    let (at, _) = town.visit("freeish-governor-state").unwrap();
    let far = (at[0] - castle.x).hypot(at[1] - castle.z);
    assert!((80.0..140.0).contains(&far), "one sees it whole: {far}");
    // From there one can walk to its door with dry feet.
    let door = castle.d / 2.0 + 2.0;
    for step in 0..100 {
        let t = (step as f32 / 100.0) * (1.0 - door / far);
        let p = [
            at[0] + (castle.x - at[0]) * t,
            at[1] + (castle.z - at[1]) * t,
        ];
        assert!(town.ground.at(p[0], p[1]).walkable(), "wet at {p:?}");
        assert!(
            town.solids.clear(p, 0.4),
            "something is in the way at {p:?}"
        );
    }
}

#[test]
fn trunk_people_light_the_streets_of_freeish_and_fost_lamps_those_of_forway() {
    let lights = |id: &str| {
        let town = town(id);
        [Sprite::SoulTree, Sprite::Lamp].map(|s| {
            let of = |t: &&Thing| t.stand == Stand::Sprite(s);
            town.things.iter().filter(of).count()
        })
    };
    let ([trees, lamps], [none, many]) = (lights("freeish"), lights("forway"));
    assert!(trees > 50 && lamps == 0, "{trees} trees, {lamps} lamps");
    assert!(many > 50 && none == 0, "{many} lamps, {none} trees");
}

#[test]
fn gandew_has_three_steps_around_its_mountain() {
    let town = town("gandew");
    let levels: Vec<_> = town.spots.iter().filter(|s| s.kind == "level").collect();
    let names: Vec<_> = levels.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["Low Gandew", "Mid Gandew", "High Gandew"]);
    let far = |p: town::V2| p[0].hypot(p[1]);
    assert!(
        levels
            .windows(2)
            .all(|l| far(l[0].at) > far(l[1].at) + 200.0)
    );
    // Beyond the edge of a step is nothing to stand on, and behind it is the mountain.
    for l in &levels {
        let out = |r: f32| [l.at[0], l.at[1] + r];
        assert!(town.ground.at(out(20.0)[0], out(20.0)[1]).walkable());
        assert!(!town.ground.at(out(112.0)[0], out(112.0)[1]).walkable());
        assert!(!town.solids.clear(out(-6.5), 0.4), "{} is open", l.name);
    }
    // Everything stands on the step that the Atlas draws it on.
    let on = |id: &str| {
        let spot = town.spots.iter().find(|s| s.id == id).unwrap();
        let same = |l: &&&town::Mark| town.plan.in_reach(l.at, spot.at);
        levels.iter().find(same).unwrap().name.as_str()
    };
    assert_eq!(on("gandew-grand-hall"), "High Gandew");
    assert_eq!(on("gandew-medium-pit"), "Mid Gandew");
    assert_eq!(on("gandew-low-pit"), "Low Gandew");
    assert_eq!(on("gandew-sandal-rack-hostel"), "Low Gandew");
    // The way back to the drawing leads to where the Atlas has it, left to right.
    let hall = find(&town, Stand::GrandHall);
    let [x, _] = town.plan.layout(f64::from(hall.x), f64::from(hall.z));
    assert!((x - 372.0).abs() < 12.0, "{x}");
    let found: Vec<_> = town::check(&town).into_iter().map(|f| f.what).collect();
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn one_gets_from_step_to_step_inside_the_mountain() {
    let town = town("gandew");
    let ways = |kind: &'static str| streets(&town).filter(move |p| p.kind == kind);
    let count = |kind: &'static str| ways(kind).count();
    assert_eq!((count("into"), count("out")), (12, 12));
    assert_eq!(count("elevator"), 12);
    // Two stairs up from each of the two lower steps, and two down from each of the higher ones.
    assert_eq!((count("stairs-up"), count("stairs-down")), (4, 4));
    for p in streets(&town) {
        // One can get over its line, and stands clear of every other line then.
        let on = |far: f32| [p.at[0] + p.way[0] * far, p.at[1] + p.way[1] * far];
        for far in [-2.0, -0.5, 0.1] {
            assert!(town.solids.clear(on(far), 0.35), "{} to {}", p.kind, p.name);
        }
        assert!(p.takes(on(0.1)));
        assert!(town.solids.clear(p.to.0, 0.35), "{} to {}", p.kind, p.name);
        assert!(town.through(p.to.0).is_none(), "{} to {}", p.kind, p.name);
        // Every way has a way back to where it began.
        let back = town
            .passages
            .iter()
            .any(|q| town.plan.in_reach(q.at, p.to.0) && town.plan.in_reach(q.to.0, on(-0.5)));
        assert!(back, "{} to {}", p.kind, p.name);
        assert_eq!(town.plan.indoors(p.to.0), p.kind != "out");
    }
    let minutes = |kind: &'static str| ways(kind).map(|p| p.hours * 60.0).fold(0.0, f32::max);
    assert!((3.0..8.0).contains(&minutes("elevator")));
    assert!((30.0..60.0).contains(&minutes("stairs-up")));
}

#[test]
fn boats_and_elevators_reach_every_part_of_a_town() {
    for id in [
        "deltacross",
        "freeish",
        "sweetlake",
        "tastyleaf",
        "waterfall",
    ] {
        let town = town(id);
        let found = town::check(&town);
        let shut = found.iter().find(|f| f.what.contains("can't be reached"));
        assert!(shut.is_none(), "{id}: {shut:?}");
        assert!(!town.passages.is_empty(), "{id}");
        for p in streets(&town) {
            let line = [p.at[0] + p.way[0] * 0.1, p.at[1] + p.way[1] * 0.1];
            assert!(p.takes(line));
            for at in [line, p.to.0] {
                let free = town.solids.clear(at, 0.35) && town.ground.at(at[0], at[1]).walkable();
                assert!(free, "{id}: {} to {} at {at:?}", p.kind, p.name);
            }
            assert!(town.through(p.to.0).is_none(), "{id}: {}", p.name);
        }
    }
    let kinds = |id: &str, kind: &str| {
        let town = town(id);
        streets(&town).filter(|p| p.kind == kind).count()
    };
    assert_eq!(kinds("waterfall", "elevator"), 8);
    // A town on one shore needs none.
    for id in ["forway", "sanbi"] {
        assert_eq!(kinds(id, "ferry") + kinds(id, "ferry-over"), 0, "{id}");
    }
}

#[test]
fn smaller_landmarks_stand_as_the_atlas_draws_them() {
    for (id, stand) in [
        ("sweetlake", Stand::Hive),
        ("sundeath", Stand::Pyramid),
        ("tolerideme", Stand::SmartLadies),
        ("freeish", Stand::Arch),
        ("freeish", Stand::MillWheel),
        ("waterfall", Stand::MillWheel),
    ] {
        let town = town(id);
        let thing = find(&town, stand);
        let spot = town.spots.iter().find(|s| s.source == thing.source);
        let spot = spot.expect("it is one of the town's places");
        assert!(town.visit(&spot.id).is_some(), "{} in {id}", spot.id);
    }
}

/// "A lot of Sundeath is inside the mountain, roads included. It has a main door on the front of the mountain" (the World
/// Lore, City.md).
#[test]
fn sundeath_lies_inside_its_mountain() {
    let town = town("sundeath");
    assert!(town.cave);
    let door = find(&town, Stand::GreatDoor);
    // Every road ends at the main door, and nothing of the town is in the open.
    for exit in &town.exits {
        let far = (exit.at[0] - door.x).hypot(exit.at[1] - door.z);
        assert!(far < 25.0, "{}: {far} m from the door", exit.id);
    }
    let marks = town.spots.iter().chain(&town.exits);
    for m in marks {
        assert!(town.indoors(m.at), "{}", m.id);
        assert!(town.ground.at(m.at[0], m.at[1]).walkable(), "{}", m.id);
    }
    assert!(town.indoors(town.start.0));
    let palm = |t: &Thing| t.stand == Stand::Sprite(Sprite::Palm);
    assert!(!town.things.iter().any(palm), "no palm grows in there");

    // From the start one gets to the door and to every spot, and never out of the rock: there is a roof over every step.
    let step = 2.0;
    let of = |p: [f32; 2]| p.map(|v| (v / step).round() as i32);
    let at = |c: [i32; 2]| c.map(|v| v as f32 * step);
    let roofs = town.things.iter().filter(|t| t.stand == Stand::CaveRoof);
    let roofs: Vec<Thing> = roofs.copied().collect();
    assert!(roofs.len() > 500, "{} pieces of roof", roofs.len());
    let covered = |p: [f32; 2]| {
        let over = |t: &Thing| (t.x - p[0]).abs() <= t.w / 2.0 && (t.z - p[1]).abs() <= t.d / 2.0;
        roofs.iter().any(over)
    };
    let mut seen = std::collections::HashSet::from([of(town.start.0)]);
    let mut next = vec![of(town.start.0)];
    while let Some(c) = next.pop() {
        for n in [[1, 0], [-1, 0], [0, 1], [0, -1]].map(|d| [c[0] + d[0], c[1] + d[1]]) {
            let p = at(n);
            if town.ground.at(p[0], p[1]).walkable() && town.solids.clear(p, 0.35) && seen.insert(n)
            {
                next.push(n);
            }
        }
    }
    let ([x0, z0], ground) = ([town.ground.x0, town.ground.z0], &town.ground);
    let (w, h) = (ground.w as f32 * ground.cell, ground.h as f32 * ground.cell);
    for c in &seen {
        let p = at(*c);
        assert!((x0..x0 + w).contains(&p[0]) && (z0..z0 + h).contains(&p[1]));
        assert!(covered(p), "no roof over {p:?}");
    }
    for m in town.spots.iter().chain(&town.exits) {
        let near = |c: &[i32; 2]| {
            let p = at(*c);
            (p[0] - m.at[0]).hypot(p[1] - m.at[1]) < 3.0
        };
        assert!(seen.iter().any(near), "one can't get to {}", m.id);
    }
}

#[test]
fn forway_has_four_quarters_in_their_colours() {
    let town = town("forway");
    let palace = find(&town, Stand::Palace);
    // The yard of the palace has all four, and so has the city around it.
    let sides = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
    for (kind, [x, z]) in Kind::QUARTERS.into_iter().zip(sides) {
        let yard = [palace.x + x * 24.0, palace.z + z * 24.0];
        assert_eq!(town.ground.at(yard[0], yard[1]), kind);
        let paved = town.ground.kinds.iter().filter(|k| **k == kind).count();
        assert!(paved > 2000, "{}: {paved} cells", kind.name());
    }
    // Two houses of three have their quarter's roof there: the roofs of the Atlas, clockwise from the north west.
    let roofs = [Roof::Brown, Roof::Red, Roof::Blue, Roof::Green];
    for (roof, [x, z]) in roofs.into_iter().zip(sides) {
        let near = town.things.iter().filter(|t| {
            let (dx, dz) = ((t.x - palace.x) * x, (t.z - palace.z) * z);
            t.lot.is_some() && (30.0..160.0).contains(&dx) && (30.0..160.0).contains(&dz)
        });
        let houses: Vec<Roof> = near
            .filter_map(|t| match t.stand {
                Stand::Building(b) => Some(b.roof),
                _ => None,
            })
            .collect();
        let own = houses.iter().filter(|r| **r == roof).count();
        assert!(houses.len() > 40, "{roof:?}: {} houses", houses.len());
        assert!(
            own * 2 > houses.len(),
            "{roof:?}: {own} of {}",
            houses.len()
        );
    }
}

#[test]
fn sweet_stings_fly_around_every_nest_of_sweetlake() {
    let town = town("sweetlake");
    let all = |stand: Stand| town.things.iter().filter(move |t| t.stand == stand);
    assert_eq!(all(Stand::Nest).count(), 16);
    let blooms = [Sprite::PinkBloom, Sprite::VioletBloom, Sprite::WhiteBloom];
    for bloom in blooms
        .into_iter()
        .chain([Sprite::GoldBloom, Sprite::BlueBloom])
    {
        assert!(all(Stand::Sprite(bloom)).count() > 10, "{bloom:?}");
    }
    for nest in all(Stand::Nest).chain(all(Stand::Hive)) {
        let at = [nest.x, nest.z];
        assert!(!town.stings(at, 60.0, 100.0, 12.0).is_empty(), "{at:?}");
    }
    // They sleep at night, stay out of the town's streets and are the same for the same second.
    let hive = find(&town, Stand::Hive);
    let count = |hour: f32| town.stings([hive.x, hive.z], 400.0, 100.0, hour).len();
    assert!(
        count(1.0) * 3 < count(12.0),
        "{} and {}",
        count(1.0),
        count(12.0)
    );
    assert!(town.stings(town.start.0, 100.0, 100.0, 12.0).is_empty());
    let twice = [0, 1].map(|_| town.stings([hive.x, hive.z], 200.0, 5.5, 12.0));
    assert_eq!(twice[0], twice[1]);
    // No other town has any.
    assert!(
        self::town("sanbi")
            .stings([0.0; 2], 5000.0, 0.0, 12.0)
            .is_empty()
    );
}
