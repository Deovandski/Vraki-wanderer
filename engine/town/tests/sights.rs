//! What only a town or two have stands there, and can be walked to.

use atlas::{Creatures, Houses, Layout, Looks, Rows, Scenery, Shops, Sides, View, WorldMap};
use std::collections::HashMap;
use town::{Animal, Country, Crop, Kind, Sight, Sprite, Stand, Thing, Town, Words, raise};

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

fn sights(town: &Town) -> Vec<(Sight, &Thing)> {
    town.things
        .iter()
        .filter_map(|t| match t.stand {
            Stand::Sight(s) => Some((s, t)),
            _ => None,
        })
        .collect()
}

#[test]
fn every_town_has_its_own_sights() {
    let cold = Sight::Mine { cold: true };
    for (id, sight, count) in [
        ("flatland", Sight::Geyser, 5),
        ("flatland", Sight::SkinPeeler, 1),
        ("flatland", Sight::Spur, 1),
        ("flatland", Sight::LineEnd, 1),
        ("flatland", Sight::Sunshade, 6),
        ("flatland", Sight::Spring, 2),
        ("flatland", Sight::Screen, 8),
        ("waterfall", Sight::Porch, 4),
        ("waterfall", Sight::Cog { teeth: 18 }, 1),
        ("waterfall", Sight::Smokestack, 2),
        ("waterfall", Sight::Cakes, 1),
        ("tolerideme", Sight::ScaleDial, 1),
        ("tolerideme", Sight::Weight, 2),
        ("flatland", Sight::Mine { cold: false }, 1),
        ("blood", Sight::Fireplace, 5),
        ("blood", Sight::Crane, 4),
        ("old-fuhrair", cold, 2),
        ("endlessfog", Sight::GreatBrunto, 1),
        ("fork-point", Sight::Tent, 3),
        ("gandew", Sight::Barn, 2),
        ("deltacross", Sight::HallRoof, 6),
        ("deltacross", Sight::BarStand, 3),
        ("triangle", Sight::Triangle, 1),
        ("triangle", Sight::Pillar, 11),
        ("forway", Sight::WhiteBell, 1),
        ("forway", Sight::Cauldron, 3),
        ("forway", Sight::Cloths { n: 1 }, 1),
        ("forway", Sight::Anvil, 3),
        ("forway", Sight::Dummy, 4),
        ("gandew", Sight::WhiteBell, 0),
        ("sundeath", Sight::MudSayna, 2),
        ("forway", Sight::Outfall, 1),
        ("forway", Sight::Rod, 3),
        ("forway", Sight::Arcade, 15),
        ("sundeath", Sight::Arcade, 0),
        ("sanbi", Sight::Geyser, 0),
        ("sanbi", Sight::Stocks, 1),
        ("sanbi", Sight::Ship, 1),
        ("sanbi", Sight::Rowboat, 7),
        ("sanbi", Sight::Greenhouse, 4),
        ("sanbi", Sight::Vat, 3),
        ("sanbi", Sight::Bombs, 4),
        ("forway", Sight::Ship, 0),
        ("tolerideme", Sight::Still, 2),
        ("tolerideme", Sight::Tasting, 7),
        ("tolerideme", Sight::RedTimber, 3),
        ("sweetlake", Sight::Jars, 4),
        ("ganyrami", Sight::FishRack, 3),
        ("blood", Sight::Notices, 2),
        ("blood", Sight::Ice, 3),
        ("forway", Sight::BlackTub, 1),
        ("sanbi", Sight::TeaTable, 3),
        ("sanbi", Sight::GreatFish, 1),
        ("old-fuhrair", Sight::Boulder, 1),
        ("ganyrami", Sight::CentralHut, 1),
        ("freeish", Sight::Plant { crop: Crop::Gyut }, 57),
        (
            "freeish",
            Sight::Plant {
                crop: Crop::Siguash,
            },
            45,
        ),
        (
            "freeish",
            Sight::Plant {
                crop: Crop::Greenbread,
            },
            2,
        ),
        ("freeish", Sight::Greenbread, 3),
        ("freeish", Sight::Crate { crop: Crop::Gyut }, 4),
        ("freeish", Sight::Carbey, 5),
        ("freeish", Sight::FarmSign, 2),
        ("freeish", Sight::GreatGyut, 1),
        ("freeish", Sight::Hides, 6),
        ("freeish", Sight::Hearts, 2),
    ] {
        let town = town(id);
        let found = sights(&town);
        // Some shops of the Atlas have a chimney too.
        let shop = |t: &Thing| {
            let front = |h: &&Thing| h.source == t.source && matches!(h.stand, Stand::Shop(_));
            town.things.iter().find(front).is_some()
        };
        let n = found
            .iter()
            .filter(|(s, t)| *s == sight && !shop(t))
            .count();
        assert_eq!(n, count, "{id}: {sight:?}");
        // One arrives beside a sight and not in it.
        for m in &town.spots {
            let ground = town.ground.at(m.at[0], m.at[1]);
            let own = found.iter().any(|(_, t)| t.source == m.source);
            assert!(!own || ground.walkable(), "{id}: {} is on {ground:?}", m.id);
            assert!(
                !own || town.solids.clear(m.at, 0.3),
                "{id}: {} is in it",
                m.id
            );
        }
    }
}

#[test]
fn a_geyser_lies_in_hot_water() {
    let town = town("flatland");
    for (s, t) in sights(&town) {
        if matches!(s, Sight::Geyser | Sight::SkinPeeler) {
            let edge = [t.x + t.w * 0.6, t.z];
            assert_eq!(town.ground.at(edge[0], edge[1]), Kind::HotWater);
        }
    }
}

/// Sweetlake's two inns were missing: their ids have the word "lake" in them.
#[test]
fn a_towns_own_name_says_nothing_about_its_places() {
    let town = town("sweetlake");
    for id in ["sweetlake-sticky-floor-hostel", "sweetlake-black-mead-inn"] {
        let mark = town.spots.iter().find(|m| m.id == id).unwrap();
        let house = |t: &&Thing| t.source == mark.source && matches!(t.stand, Stand::Building(_));
        assert!(town.things.iter().any(|t| house(&t)), "{id} has no house");
    }
}

#[test]
fn woolies_graze_in_gandew_and_nowhere_else() {
    let gandew = town("gandew");
    let herd = |town: &Town, at| -> Vec<town::Beast> {
        let all = town.animals(at, 160.0, 500.0, 12.0);
        let wooly = |b: &town::Beast| matches!(b.animal, Animal::Wooly { .. });
        all.into_iter().filter(wooly).collect()
    };
    let gate = gandew.spots.iter().find(|m| m.id == "gandew-central-herd");
    let woolies = herd(&gandew, gate.unwrap().at);
    assert!(woolies.len() >= 6, "{}", woolies.len());
    for b in woolies {
        assert_eq!(gandew.ground.at(b.at[0], b.at[1]), Kind::Grass, "{b:?}");
        // No house stands in the pasture, and no barn on a Wooly.
        assert!(gandew.solids.clear(b.at, 1.2), "{b:?}");
    }
    let sanbi = town("sanbi");
    assert!(herd(&sanbi, sanbi.start.0).is_empty());
}

#[test]
fn wagons_keep_to_the_streets_and_off_each_other() {
    for id in ["sanbi", "forway", "wingarest"] {
        let town = town(id);
        let at = town.start.0;
        let mut seen = 0;
        for t in 0..40 {
            let t = f64::from(t) * 7.0;
            let wagons: Vec<_> = town
                .animals(at, 400.0, t, 12.0)
                .into_iter()
                .filter(|b| b.animal == Animal::Egua)
                .collect();
            seen += wagons.len();
            for b in &wagons {
                let ground = town.ground.at(b.at[0], b.at[1]);
                assert!(ground.walkable(), "{id}: {b:?} on {ground:?}");
            }
            // Whoever goes the same way on the same street keeps their distance.
            for (n, a) in wagons.iter().enumerate() {
                for b in &wagons[..n] {
                    let far = (a.at[0] - b.at[0]).hypot(a.at[1] - b.at[1]);
                    assert!(a.way != b.way || far > 7.0, "{id}: {a:?} {b:?}");
                }
            }
        }
        assert!(seen > 40, "{id}: {seen}");
        // At night most of them are at home.
        let night = town.animals(at, 400.0, 0.0, 2.0).len();
        assert!(night * 2 < town.animals(at, 400.0, 0.0, 12.0).len(), "{id}");
    }
}

#[test]
fn the_big_boats_of_deltacross_stay_on_the_water_and_between_two_halls() {
    let town = town("deltacross");
    let halls: Vec<&Thing> = sights(&town)
        .into_iter()
        .filter(|(s, _)| *s == Sight::HallRoof)
        .map(|(_, t)| t)
        .collect();
    for t in 0..60 {
        let boats = town.boats(town.start.0, 5000.0, f64::from(t) * 5.0);
        assert_eq!(boats.len(), 3);
        for b in boats {
            // All of it, its Eguas included, and no house in its way.
            let [w, d] = town::BOAT;
            for (u, v) in [
                (-w - 2.5, 0.0),
                (w + 2.5, 0.0),
                (0.0, -d),
                (0.0, d),
                (0.0, 0.0),
            ] {
                let p = [
                    b.at[0] - b.way[1] * u + b.way[0] * v,
                    b.at[1] + b.way[0] * u + b.way[1] * v,
                ];
                let ground = town.ground.at(p[0], p[1]);
                assert!(ground.wet() || ground == Kind::Planks, "{b:?}: {ground:?}");
            }
            let near = |far: f32| {
                let to = |t: &&&Thing| (t.x - b.at[0]).hypot(t.z - b.at[1]) < far;
                halls.iter().filter(to).count()
            };
            assert!(near(260.0) >= 2, "{b:?}");
        }
    }
    // Each hall has a way over, and one arrives before the hall on the other side.
    for t in halls {
        let over: Vec<_> = town
            .passages
            .iter()
            .filter(|p| p.source == t.source)
            .collect();
        assert_eq!(over.len(), 1);
        assert!(town.solids.clear(over[0].to.0, 0.4));
        assert!(town.ground.at(over[0].to.0[0], over[0].to.0[1]).walkable());
    }
}

#[test]
fn one_wades_to_the_delta_bar() {
    let town = town("deltacross");
    let bar = town.spots.iter().find(|m| m.id.ends_with("delta-bar"));
    let at = bar.unwrap().at;
    let guests = town.bathers(at, 160.0, 14.0, true);
    assert_eq!(guests.len(), 15);
    for p in guests {
        assert_eq!(town.ground.at(p.at[0], p.at[1]), Kind::Shallows, "{p:?}");
    }
    assert!(town.bathers(at, 160.0, 3.0, true).is_empty());
    assert!(town.bathers(at, 160.0, 14.0, false).is_empty());
    assert!(Kind::Shallows.walkable());
}

/// The Sorefaries Line: one goes up the spur, over its edge, and comes down beside the Skin Peeler.
#[test]
fn one_rides_from_the_mountain_to_the_geyser() {
    let town = town("flatland");
    let line = town.line().expect("Flatland has its zip line");
    let way = |kind: &str| {
        let own = |p: &&town::Passage| p.kind == kind && p.name == "Sorefaries Line";
        town.passages.iter().find(own).expect(kind)
    };
    let (up, ride, down) = (way("lookout"), way("ride"), way("lookout-down"));
    assert!(town.holds([up.at[0] - up.way[0], up.at[1] - up.way[1]]));
    // One comes out on top, and both ways on from there can be walked to.
    let top = up.to.0;
    assert!(town.height(top) > 40.0);
    assert!(town.through(top).is_none(), "one stands there first");
    for on in [ride, down] {
        for n in 0..=20u8 {
            let part = f32::from(n) / 20.0;
            let p = [0, 1].map(|i| top[i] + (on.at[i] - top[i]) * part);
            assert!(town.holds(p), "{} at {p:?}", on.kind);
        }
        let over = [on.at[0] + on.way[0] * 0.2, on.at[1] + on.way[1] * 0.2];
        assert_eq!(town.through(over).map(|p| p.kind), Some(on.kind));
    }
    // It ends at the geyser, on dry ground, and nothing is in its way.
    let peeler = sights(&town)
        .into_iter()
        .find(|s| s.0 == Sight::SkinPeeler)
        .unwrap()
        .1;
    let (land, _) = line.land;
    assert_eq!(ride.to.0, land);
    assert!(town.holds(land));
    assert!((peeler.x - land[0]).hypot(peeler.z - land[1]) < 35.0);
    for n in 5..=100u8 {
        let [x, y, z] = line.on(f32::from(n) / 100.0);
        for t in &town.things {
            let far = (t.x - x).hypot(t.z - z) - t.w.hypot(t.d) / 2.0;
            let own = matches!(t.stand, Stand::Sight(Sight::Spur | Sight::LineEnd));
            assert!(own || far > 0.5 || t.high < y - 2.0, "{t:?} at {n}");
        }
    }
}

#[test]
fn others_ride_too_but_not_at_night() {
    let town = town("flatland");
    let many = (0..60u8).map(|n| town.riders(f64::from(n) * 7.0, 12.0).len());
    assert!(many.sum::<usize>() > 30);
    assert!(town.riders(50.0, 23.5).is_empty());
}

/// Waterfall lies above and below a cliff, and the Cliff Walk leads from the one half to the inn and on to the other.
#[test]
fn one_climbs_the_cliff_walk_past_the_inn() {
    let town = town("waterfall");
    let stairs = |kind: &str| -> Vec<&town::Passage> {
        let outside = |p: &&town::Passage| p.kind == kind && town.room_at(p.at).is_none();
        town.passages.iter().filter(outside).collect()
    };
    let (up, down) = (stairs("stairs-up"), stairs("stairs-down"));
    assert_eq!((up.len(), down.len()), (2, 2));
    for p in up.iter().chain(&down) {
        let before = [0, 1].map(|i| p.at[i] - p.way[i] * 1.5);
        let over = [0, 1].map(|i| p.at[i] + p.way[i] * 0.1);
        assert!(town.holds(before) && town.holds(over), "{p:?}");
        assert_eq!(town.through(over).map(|q| q.to), Some(p.to), "{p:?}");
        assert!(
            town.holds(p.to.0) && town.through(p.to.0).is_none(),
            "{p:?}"
        );
    }
    let inn = town.spots.iter().find(|s| s.name == "Halfway Inn").unwrap();
    let far = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
    // From the foot one comes to the inn, and from the inn to the city above: "10,764 steps".
    assert!(far(up[0].to.0, inn.at) < 40.0 && far(up[1].at, inn.at) < 40.0);
    assert!(up[1].to.0[1] < inn.at[1] - 300.0);
    // It takes as long as the Atlas says, and the inn is half way.
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../atlas/world/travel.json");
    let travel: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
    let mut crossings = travel["crossings"].as_array().unwrap().iter();
    let walk = crossings.find(|c| c["walk_name"] == "Cliff Walk").unwrap();
    for (n, half) in [&up, &down].into_iter().enumerate() {
        let minutes = walk["walk_minutes_to"][n].as_f64().unwrap() as f32;
        for p in half {
            assert!((p.hours * 60.0 - minutes / 2.0).abs() < 0.01, "{p:?}");
        }
    }
    // Its ledge ends in the air, nobody comes there with a boat, and no boat goes over the falls.
    assert!(!town.ground.at(inn.at[0], inn.at[1] + 28.0).walkable());
    let ledge = town.cliff.as_ref().unwrap().half();
    for p in town.passages.iter().filter(|p| p.kind.starts_with("ferry")) {
        assert_eq!(town.rise(p.at), town.rise(p.to.0), "{p:?}");
        assert!(town.rise(p.at) != ledge, "{p:?}");
    }
}

/// "10,764 steps of 20 cm each, from the lower city to the upper one" are 2,153 metres, and the walk is a tenth as high as
/// the Atlas. The Halfway Inn is half way up.
#[test]
fn the_upper_city_lies_on_top_of_its_cliff() {
    let town = town("waterfall");
    let cliff = town.cliff.as_ref().unwrap();
    assert!((cliff.high - 215.3).abs() < 1e-3);
    for (id, high) in [
        ("waterfall-elevator-guild", cliff.high),
        ("waterfall-above-the-clouds-hotel", cliff.high),
        ("waterfall-finger-cake-factory", cliff.high),
        ("waterfall-halfway-inn", cliff.half()),
        ("waterfall-drunk-step-bar", 0.0),
        ("waterfall-longing-for-sun-hotel", 0.0),
    ] {
        let spot = town.spots.iter().find(|s| s.id == id).unwrap();
        assert_eq!(town.rise(spot.at), high, "{id}");
    }
    // Every house stands on one height, with all of its corners.
    for t in town
        .things
        .iter()
        .filter(|t| matches!(t.stand, Stand::Building(_)))
    {
        let (s, c) = t.turn.sin_cos();
        for (u, v) in [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] {
            let (u, v) = (u * t.w, v * t.d);
            let corner = [t.x + u * c - v * s, t.z + u * s + v * c];
            assert_eq!(town.rise(corner), town.rise([t.x, t.z]), "{t:?}");
        }
    }
    // Nobody walks over an edge: between two heights lies ground that one cannot stand on.
    let g = &town.ground;
    for n in 0..g.kinds.len() - g.w {
        for m in [n + 1, n + g.w] {
            let both = [n, m].map(|n| g.kinds[n].walkable());
            let (p, q) = (g.spot(n), g.spot(m));
            assert!(
                both != [true, true] || p[0] > q[0] || town.rise(p) == town.rise(q),
                "one falls from {p:?} to {q:?}"
            );
        }
    }
}

/// The cables go from the one station to the other, and high over everybody's head.
#[test]
fn the_cables_of_the_elevators_go_up_to_the_upper_city() {
    let town = town("waterfall");
    let cables: Vec<(&Thing, f32)> = (sights(&town).into_iter())
        .filter_map(|(s, t)| match s {
            Sight::Cable { up } => Some((t, f32::from(up) / 100.0)),
            _ => None,
        })
        .collect();
    assert!(cables.len() > 8 * 20, "{}", cables.len());
    for (t, up) in &cables {
        assert!(t.high.min(t.high + up) > 12.0, "{t:?}");
    }
    let over = |t: &Thing| t.high + town.rise([t.x, t.z]);
    let (low, high) = cables.iter().fold((f32::MAX, 0.0_f32), |m, c| {
        (m.0.min(over(c.0)), m.1.max(over(c.0) + c.1))
    });
    assert!(low < 35.0 && high > 238.0, "from {low} to {high}");
}

/// Both rivers go over the edge above and come down in front of the wall below.
#[test]
fn the_water_falls_where_the_map_has_it() {
    let town = town("waterfall");
    let falls: Vec<&Thing> = sights(&town)
        .into_iter()
        .filter(|s| s.0 == Sight::Falls)
        .map(|s| s.1)
        .collect();
    let rivers = 1 + falls.windows(2).filter(|t| t[1].x - t[0].x > 30.0).count();
    assert!(
        falls.len() > 30 && rivers >= 2,
        "{} in {rivers}",
        falls.len()
    );
    for t in &falls {
        assert!(town.ground.at(t.x, t.z + 14.0).wet(), "{t:?} falls on land");
        let (above, below) = ([t.x, t.z - 10.0], [t.x, t.z + 10.0]);
        assert!(town.ground.at(above[0], above[1]).wet(), "{t:?} is dry");
        assert!(town.rise(above) - town.rise(below) > 215.0, "{t:?}");
    }
    // The walk begins in the city, and not on the ledge of the inn.
    assert!(town.start.0[1] > falls[0].z);
}

/// "Mostly Bruntos with humans coordinating with them" (the World Lore, City.md), and nowhere else.
#[test]
fn bruntos_live_in_endlessfog_among_the_people() {
    let brunto = |b: &town::Beast| matches!(b.animal, Animal::Brunto { .. });
    let at_noon = |t: &Town, at| -> Vec<town::Beast> {
        let all = t.animals(at, 160.0, 500.0, 12.0);
        all.into_iter().filter(brunto).collect()
    };
    let town_ = town("endlessfog");
    let at = town_.start.0;
    let apes = at_noon(&town_, at);
    let people = town_.people(at, 160.0, 500.0, 12.0);
    assert!(
        apes.len() > people.len(),
        "{} Bruntos, {} people",
        apes.len(),
        people.len()
    );
    // Some walk beside a person, and none in a wall.
    let far = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
    let beside = |b: &&town::Beast| people.iter().any(|p| (far(p.at, b.at) - 0.95).abs() < 0.01);
    assert!(apes.iter().filter(beside).count() > 3);
    assert!(apes.iter().all(|b| town_.solids.clear(b.at, 0.3)));
    // At their house there are some too, and at night fewer are out.
    let house = town_
        .spots
        .iter()
        .find(|s| s.id == "endlessfog-house-of-bruntos")
        .unwrap();
    assert!(at_noon(&town_, house.at).len() > 10);
    let night = town_.animals(at, 160.0, 500.0, 2.0);
    assert!(night.iter().filter(|b| brunto(b)).count() * 4 < apes.len());
    let sanbi = town("sanbi");
    assert!(at_noon(&sanbi, sanbi.start.0).is_empty());

    // "20 meters tall", and a field for each guild that harvests Lonllows.
    let statue = sights(&town_)
        .into_iter()
        .find(|s| s.0 == Sight::GreatBrunto)
        .unwrap();
    assert_eq!(statue.1.high, 20.0);
    let lonllow = |t: &&Thing| t.stand == Stand::Sprite(Sprite::Lonllow);
    for month in ["asa", "paulin", "moacir", "adrian"] {
        let id = format!("endlessfog-{month}-lonllow-guild");
        let hall = town_.spots.iter().find(|s| s.id == id).unwrap();
        let own = town_.things.iter().filter(lonllow);
        let own = own.filter(|t| t.source == hall.source).count();
        assert!(own >= 9, "{month}: {own}");
    }
}

/// The pool of the Life 'n' Oasis Resort: one wades into it, in every season, and behind it is the door.
#[test]
fn one_bathes_at_the_resort_all_year() {
    let town = town("flatland");
    let resort = town.spots.iter().find(|s| s.id.ends_with("oasis-resort"));
    let resort = resort.unwrap();
    let guests = town.bathers(resort.at, 160.0, 14.0, false);
    assert_eq!(guests.len(), 9);
    for p in guests {
        assert_eq!(town.ground.at(p.at[0], p.at[1]), Kind::Shallows, "{p:?}");
        assert!(town.solids.clear(p.at, 0.3), "{p:?}");
    }
    let wings = town.things.iter().filter(|t| t.source == resort.source);
    let wings = wings.filter(|t| matches!(t.stand, Stand::Building(_)));
    assert_eq!(wings.count(), 3);
    assert!(town.rooms.iter().any(|r| r.id == resort.id));
    // One looks at it from its gate, but a walk through Flatland still begins on one of the town's streets.
    let (gate, _) = town.visit(&resort.id).unwrap();
    let far = (gate[0] - town.start.0[0]).hypot(gate[1] - town.start.0[1]);
    assert!(far > 200.0, "{far} m from the resort");
}

/// "Every winter, white roundies arrive" at Endlessfog and Triangle, and they come "from Freeish to as far as Sanbi".
#[test]
fn white_roundies_lie_on_four_shores() {
    for id in ["endlessfog", "freeish", "sanbi", "triangle"] {
        let town = town(id);
        let beaches = town.roundie_beaches();
        assert!(!beaches.is_empty(), "{id}");
        for (at, sea) in beaches {
            println!("{id} {at:?} {sea:?}");
            let all = town.roundies(at, 60.0, 0.0);
            let swims = |b: &town::Beast| matches!(b.animal, Animal::Roundie { swims: true, .. });
            assert!(all.iter().filter(|b| !swims(b)).count() >= 5, "{id}");
            for t in 0..120 {
                for b in town.roundies(at, 60.0, 9_000.0 + f64::from(t) * 1.3) {
                    let wet = town.ground.at(b.at[0], b.at[1]) == Kind::Water;
                    assert_eq!(wet, swims(&b), "{id}: {b:?}");
                }
            }
            // People come close to them by day, but not in Triangle.
            let day = town.with_roundies(at, 60.0, 14.0).len();
            assert_eq!(day > 2, id != "triangle", "{id}: {day}");
        }
    }
    assert!(town("cliffbay").roundie_beaches().is_empty());
}

#[test]
fn people_touch_the_original_triangle_by_day() {
    let town = town("triangle");
    let found = sights(&town);
    let (_, stone) = found.iter().find(|(s, _)| *s == Sight::Triangle).unwrap();
    let at = [stone.x, stone.z];
    let there = |hour: f32| -> Vec<f32> {
        let all = town.people(at, 6.0, 0.0, hour);
        let stay = all.iter().filter(|p| p.stays);
        stay.map(|p| (p.at[0] - at[0]).hypot(p.at[1] - at[1]))
            .collect()
    };
    let day = there(14.0);
    assert!(day.len() >= 5, "{day:?}");
    assert!(day.iter().filter(|far| **far < 2.0).count() == 2, "{day:?}");
    assert!(there(3.0).len() < day.len());
    // One walks in between the pillars, on the side of the street.
    let (s, c) = stone.turn.sin_cos();
    for far in [4.0f32, 7.0, 10.0, 13.0] {
        let p = [at[0] + s * far, at[1] - c * far];
        assert!(town.solids.clear(p, 0.4), "{far} metres before it");
    }
    // The hall is where the Atlas has it, or as near as there is room.
    let mark = town.spots.iter().find(|m| m.name == "Triangle Central");
    let mark = mark.unwrap();
    assert!((mark.at[0] - at[0]).hypot(mark.at[1] - at[1]) < 25.0);
}

#[test]
fn gandews_tower_training_is_a_tower() {
    // The Atlas draws it with the same bell as the homestead of Forway's White Bell.
    let town = town("gandew");
    let mark = (town.spots.iter()).find(|m| m.id == "gandew-tower-training");
    let mark = mark.unwrap();
    let own: Vec<&Thing> = (town.things.iter())
        .filter(|t| t.source == mark.source)
        .collect();
    assert_eq!(own.len(), 1);
    assert!(matches!(own[0].stand, Stand::Tower(_)));
    assert!(own[0].high > 12.0);
}

/// "A highly sought-after companion", "worshiped in some sense by the Sundeath citizens" (Fauna.md).
#[test]
fn saynas_walk_with_the_people_of_sundeath() {
    let sayna = |b: &town::Beast| matches!(b.animal, Animal::Sayna { .. });
    let sundeath = town("sundeath");
    let at = sundeath.start.0;
    let people = sundeath.people(at, 160.0, 500.0, 12.0);
    let all = sundeath.animals(at, 160.0, 500.0, 12.0);
    let saynas: Vec<_> = all.into_iter().filter(sayna).collect();
    assert!(saynas.len() > 10);
    let far = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
    let beside = |b: &&town::Beast| people.iter().any(|p| (far(p.at, b.at) - 0.6).abs() < 0.01);
    assert!(saynas.iter().filter(beside).count() > 3);
    assert!(saynas.iter().all(|b| sundeath.solids.clear(b.at, 0.3)));
    let kinds = |male| {
        let same = |b: &&town::Beast| b.animal == Animal::Sayna { male };
        saynas.iter().filter(same).count()
    };
    assert!(kinds(true) > 0 && kinds(false) > 0);
    let sanbi = town("sanbi");
    let there = sanbi.animals(sanbi.start.0, 160.0, 500.0, 12.0);
    assert!(!there.iter().any(sayna));
    // Neither of the two at the inn stands in the way of its door.
    let inn = (sundeath.spots.iter()).find(|m| m.id == "sundeath-fost-eye-inn");
    let inn = inn.unwrap();
    assert!(sundeath.solids.clear(inn.at, 0.4));
}

#[test]
fn guards_are_by_forways_sewer_at_every_hour_and_walk_the_streets_in_groups() {
    let town = town("forway");
    let (at, _) = town.visit("forway-end-lake").unwrap();
    assert!(town.ground.at(at[0], at[1]).walkable());
    let guards = |p: [f32; 2], far, seconds, hour| -> Vec<_> {
        let people = town.people(p, far, seconds, hour);
        people.into_iter().filter(on_guard).collect()
    };
    let pipe = sights(&town).into_iter().find(|s| s.0 == Sight::Outfall);
    let pipe = pipe.unwrap().1;
    for hour in [3.0, 12.0] {
        assert_eq!(guards([pipe.x, pipe.z], 14.0, 0.0, hour).len(), 2);
    }
    // The lake is not blue, and what runs out of the pipe reaches it.
    let (s, c) = pipe.turn.sin_cos();
    for far in [6.0, 14.0, 22.0, 29.0, 60.0] {
        let kind = town.ground.at(pipe.x + s * far, pipe.z - c * far);
        assert_eq!(kind, Kind::Sewage, "{far} metres from the pipe");
    }
    let (from, _) = town.start;
    let far = 2000.0;
    let mut found = guards(from, far, 100.0, 12.0);
    found.retain(|p| !p.stays);
    assert!(found.len() > 12, "{}", found.len());
    let alone = found.iter().filter(|p| {
        let near = |o: &&town::Person| (o.at[0] - p.at[0]).hypot(o.at[1] - p.at[1]) < 4.0;
        found.iter().filter(near).count() < 2
    });
    // A wall or a tree can be in somebody's way, and the edge of the view can cut a group.
    assert!(alone.count() * 10 <= found.len());
}

fn on_guard(p: &town::Person) -> bool {
    p.build.guise.is_some_and(|g| g.guard)
}

/// How many of everybody have each model. Humans have none.
fn models(town: &Town, all: &[town::Person]) -> HashMap<String, usize> {
    let mut found = HashMap::new();
    for p in all {
        let model = p
            .build
            .guise
            .map(|g| town.outfits[usize::from(g.body)].model.clone());
        *found.entry(model.unwrap_or("human".into())).or_default() += 1;
    }
    found
}

#[test]
fn every_kingdom_has_its_own_guards_and_only_forway_a_sewer() {
    for (id, own) in [
        ("sanbi", "guard-sanbi"),
        ("tolerideme", "guard-tolerideme"),
        ("gandew", "guard-gandew"),
        ("freeish", "guard-freeish"),
    ] {
        let town = town(id);
        let mut all = town.people(town.start.0, 9000.0, 0.0, 3.0);
        all.retain(on_guard);
        let models = models(&town, &all);
        assert!(models[own] > 10, "{id}: {models:?}");
        // Forway's are at its embassy, and nowhere else.
        assert!(
            (1..=5).contains(&models["guard-forway"]),
            "{id}: {models:?}"
        );
        for p in all.iter().filter(|p| p.stays) {
            assert!(town.solids.clear(p.at, 0.3), "{id}: {:?}", p.at);
        }
        assert!(town.ground.kinds.iter().all(|k| *k != Kind::Sewage));
    }
    // Two of them are at the gate of Sanbi Castle.
    let sanbi = town("sanbi");
    let gate = sanbi.spots.iter().find(|s| s.id == "sanbi-sanbi-castle");
    let mut there = sanbi.people(gate.unwrap().at, 14.0, 0.0, 12.0);
    there.retain(|p| on_guard(p) && p.stays);
    assert_eq!(there.len(), 2);
}

#[test]
fn a_kingdoms_patrol_comes_by_now_and_then() {
    let mut village = town("sanbi-east");
    let mut days = 0;
    for day in 0..400 {
        village.today = day;
        let mut there = village.people(village.start.0, 900.0, 0.0, 12.0);
        there.retain(on_guard);
        if !there.is_empty() {
            days += 1;
            assert!(
                (3..=5).contains(&there.len()),
                "{} on day {day}",
                there.len()
            );
            assert_eq!(models(&village, &there).len(), 1);
            assert!(models(&village, &there).contains_key("guard-sanbi"));
        }
    }
    // The Atlas has one patrol in ten road circles.
    assert!((20..=60).contains(&days), "on {days} days of 400");
}

#[test]
fn the_races_live_where_the_atlas_says_and_are_as_tall() {
    let who = |id: &str| {
        let town = town(id);
        let mut all = town.people(town.start.0, 9000.0, 60.0, 12.0);
        all.retain(|p| !on_guard(p));
        (models(&town, &all), all)
    };
    let part = |of: &HashMap<String, usize>, begin: &str| {
        let all: usize = of.values().sum();
        let these = of.iter().filter(|(k, _)| k.starts_with(begin));
        these.map(|(_, n)| n).sum::<usize>() as f32 / all as f32
    };
    let (flatland, people) = who("flatland");
    assert!(
        (0.66..0.86).contains(&part(&flatland, "wozefaries")),
        "{flatland:?}"
    );
    assert!(
        (0.05..0.15).contains(&part(&flatland, "sorefaries")),
        "{flatland:?}"
    );
    // Whoever is no taller than a metre flies, and nobody else does.
    assert!(
        people
            .iter()
            .all(|p| (p.build.high < 1.0) == (p.build.lift > 0.0))
    );
    let (gandew, people) = who("gandew");
    assert_eq!(part(&gandew, "darfaries"), 1.0, "{gandew:?}");
    assert!(people.iter().all(|p| (2.2..=3.4).contains(&p.build.high)));
    let (cruro, _) = who("cruro");
    assert_eq!(part(&cruro, "cruros"), 1.0, "{cruro:?}");
    // The same person is there at the next visit, in the same clothes.
    assert_eq!(who("flatland").1[..50], who("flatland").1[..50]);
}

#[test]
fn a_crowd_comes_to_the_arenas_by_day_and_one_can_walk_in() {
    for (id, spot, least) in [
        ("forway", "forway-lonida-stadium", 300),
        ("sundeath", "sundeath-trial-center", 80),
    ] {
        let town = town(id);
        let (at, yaw) = town.visit(spot).unwrap();
        assert!(town.ground.at(at[0], at[1]).walkable());
        let crowd = town.crowd(at, 160.0, 12.0);
        assert!(crowd.len() > least, "{id}: {}", crowd.len());
        assert!(town.crowd(at, 160.0, 2.0).is_empty());
        // Everybody sits on a row, and nobody floats above the highest.
        assert!(crowd.iter().all(|g| (0.5..11.5).contains(&g.up)));
        // From the gate to where one looks from, nothing is in the way.
        for far in 0..20u8 {
            let far = f32::from(far);
            let p = [at[0] - yaw.sin() * far, at[1] + yaw.cos() * far];
            assert!(town.solids.clear(p, 0.4), "{id}: {far} metres back");
        }
        // A town doesn't begin in its arena.
        let (start, _) = town.start;
        assert!((start[0] - at[0]).hypot(start[1] - at[1]) > 60.0);
    }
}

#[test]
fn one_walks_into_outballs_and_inballs_and_sits_in_hot_water_all_year() {
    let town = town("flatland");
    let all = sights(&town);
    let gate = |inner| {
        let gate = all.iter().find(|s| s.0 == Sight::BathGate { inner });
        gate.unwrap().1
    };
    for (inner, name, least) in [(false, "outballs", 11), (true, "inballs", 8)] {
        let baths = town.spots.iter().find(|s| s.id.contains(name)).unwrap();
        let (gate, across) = (gate(inner), gate(!inner));
        assert_eq!(gate.source, baths.source);
        // Each looks at the other one, with a lane between them.
        let to = [across.x - gate.x, across.z - gate.z];
        let far = to[0].hypot(to[1]);
        assert!((40.0..170.0).contains(&far), "{far} metres apart");
        let ahead = (to[0] * gate.turn.sin() - to[1] * gate.turn.cos()) / far;
        assert!(ahead > 0.95, "{name} looks past the other: {ahead}");
        // From three metres before the gate up to the water nothing is in the way.
        let (s, c) = gate.turn.sin_cos();
        let on = |v: f32| [gate.x - v * s, gate.z + v * c];
        let wet = (-6..30i8).map(|n| on(f32::from(n) * 0.5)).find(|p| {
            let kind = town.ground.at(p[0], p[1]);
            assert!(kind.walkable() && town.solids.clear(*p, 0.35), "{p:?}");
            kind == Kind::Spring
        });
        let wet = wet.expect("a hot spring behind the gate");
        for summer in [true, false] {
            let guests = town.bathers(wet, 19.0, 14.0, summer);
            assert!(guests.len() >= least, "{}", guests.len());
            for p in guests {
                assert_eq!(town.ground.at(p.at[0], p.at[1]), Kind::Spring, "{p:?}");
            }
        }
        let (start, _) = town.start;
        assert!((start[0] - baths.at[0]).hypot(start[1] - baths.at[1]) > 60.0);
    }
}

#[test]
fn one_walks_into_the_cake_factory_and_past_the_scale_into_the_300kg_club() {
    for (id, end, sight, wide) in [
        ("waterfall", "finger-cake-factory", Sight::CakeSign, 25.0),
        ("tolerideme", "the-300kg-club", Sight::ScalePlate, 18.0),
    ] {
        let town = town(id);
        let spot = town.spots.iter().find(|s| s.id.ends_with(end)).unwrap();
        let house = town.things.iter().find(|t| t.source == spot.source);
        let house = house.unwrap();
        assert!(matches!(house.stand, Stand::Building(b) if b.door == 0));
        assert!(house.w > wide, "{id}: {}", house.w);
        // The way from where one arrives up to the door is free, and behind it is a room.
        let (from, _) = town.visit(&spot.id).unwrap();
        for n in 0..=20u8 {
            let on = f32::from(n) / 20.0;
            let p = [0, 1].map(|i| from[i] + (spot.at[i] - from[i]) * on);
            assert!(town.ground.at(p[0], p[1]).walkable(), "{id}: {p:?}");
            assert!(town.solids.clear(p, 0.35), "{id}: {p:?}");
        }
        assert!(town.enter(&spot.id).is_some());
        // Nothing of it stands in the water or in a street.
        let own = town.things.iter().filter(|t| t.source == spot.source);
        for t in own {
            let kind = town.ground.at(t.x, t.z);
            assert!(!kind.wet() && !kind.street(), "{id}: {t:?}");
        }
        // One can stand on the scale, and walk under the sign.
        let it = sights(&town).into_iter().find(|s| s.0 == sight).unwrap().1;
        assert!(town.solids.clear([it.x, it.z], 0.1) || sight == Sight::CakeSign);
        let (start, _) = town.start;
        assert!((start[0] - spot.at[0]).hypot(start[1] - spot.at[1]) > 60.0);
    }
}

#[test]
fn each_of_forways_nine_schools_has_a_sign_and_an_open_gate() {
    let town = town("forway");
    let schools: Vec<_> = town
        .spots
        .iter()
        .filter(|s| s.id.ends_with("-school"))
        .collect();
    assert_eq!(schools.len(), 9);
    let mut signs = vec![];
    for spot in schools {
        let own = town.things.iter().filter(|t| t.source == spot.source);
        let sign = own.clone().find_map(|t| match t.stand {
            Stand::Sight(Sight::SchoolSign { n }) => Some(n),
            _ => None,
        });
        signs.push(sign.expect(&spot.id));
        // Black, with red corners, as the Atlas has them.
        let house = own.clone().find_map(|t| match t.stand {
            Stand::Building(b) => Some(b),
            _ => None,
        });
        let house = house.expect(&spot.id);
        let gothic = house.gothic.expect(&spot.id);
        assert_eq!((gothic.walls, gothic.corners), (0x32323c, 0xa01c28));
        assert_eq!(house.floors, 2);
        // Nothing of it stands in the water or in a street, and no tree in the way.
        for t in own {
            let kind = town.ground.at(t.x, t.z);
            assert!(!kind.wet() && !kind.street(), "{}: {t:?}", spot.id);
        }
        let (from, _) = town.visit(&spot.id).unwrap();
        for n in 0..=40u8 {
            let on = f32::from(n) / 40.0;
            let p = [0, 1].map(|i| from[i] + (spot.at[i] - from[i]) * on);
            assert!(town.solids.clear(p, 0.35), "{}: {p:?}", spot.id);
        }
        assert!(town.enter(&spot.id).is_some(), "{}", spot.id);
        assert!(town.people(spot.at, 25.0, 0.0, 12.0).len() >= 6);
    }
    signs.sort_unstable();
    assert_eq!(signs, (0..9).collect::<Vec<u8>>());
}

#[test]
fn triangles_three_guilds_have_mansions() {
    let town = town("triangle");
    let mut roofs = vec![];
    for id in ["ronaldo-lazyeye", "purple-magina", "angry-jin"] {
        let spot = town.spots.iter().find(|s| s.id.ends_with(id)).unwrap();
        let houses: Vec<_> = town
            .things
            .iter()
            .filter(|t| t.source == spot.source)
            .filter_map(|t| match t.stand {
                Stand::Building(b) => Some(b),
                _ => None,
            })
            .collect();
        assert_eq!(houses.len(), 3, "{id}");
        assert_eq!(houses[0].floors, 3);
        assert!(!roofs.contains(&houses[0].roof));
        roofs.push(houses[0].roof);
        assert!(town.enter(&spot.id).is_some(), "{id}");
    }
}

/// "They fight over which one is really called Carbeyland, and neither side will bend the knee."
#[test]
fn both_carbeylands_have_the_same_sign_and_the_same_fields() {
    let town = town("freeish");
    let of = |id: &str| -> Vec<(Sight, [f32; 3])> {
        let spot = town.spots.iter().find(|s| s.id == id).unwrap();
        let own = town.things.iter().filter(|t| t.source == spot.source);
        own.filter_map(|t| match t.stand {
            Stand::Sight(sight) => Some((sight, [t.w, t.d, t.high])),
            _ => None,
        })
        .collect()
    };
    let one = of("freeish-carbeyland");
    assert!(one.iter().any(|(s, _)| *s == Sight::FarmSign));
    assert_eq!(one, of("freeish-carbeyland-2"));
}

#[test]
fn one_can_walk_up_to_every_village_of_freeish() {
    let town = town("freeish");
    let ids = [
        "carbeyland",
        "carbeyland-2",
        "big-gyut",
        "sweet-siguash",
        "peaceful-life",
        "endland",
        "gyut-farming-guild",
        "greenbread-farming-guild",
        "farplace",
        "lishies-eater",
        "two-hearts-guild",
    ];
    for id in ids {
        let spot = format!("freeish-{id}");
        let spot = town.spots.iter().find(|s| s.id == spot).expect(id);
        let own = town.things.iter().filter(|t| t.source == spot.source);
        let house = own
            .clone()
            .find(|t| matches!(t.stand, Stand::Building(_)))
            .expect(id);
        let (from, _) = town.visit(&spot.id).unwrap();
        // From where one arrives nearly to the door.
        for n in 0..=30u8 {
            let on = f32::from(n) / 40.0;
            let p = [
                from[0] + (house.x - from[0]) * on,
                from[1] + (house.z - from[1]) * on,
            ];
            assert!(town.solids.clear(p, 0.35), "{id}: {p:?}");
        }
        for t in own {
            assert!(!town.ground.at(t.x, t.z).wet(), "{id}: {t:?}");
        }
        assert!(town.enter(&spot.id).is_some(), "{id}");
    }
}

#[test]
fn every_tavern_has_its_own_sign_and_a_free_way_to_its_door() {
    let mut signs = vec![];
    for (id, count) in [
        ("forway", 3),
        ("old-fuhrair", 1),
        ("sanbi", 5),
        ("tolerideme", 1),
        ("waterfall", 1),
        ("wingarest", 2),
        ("gandew", 1),
        ("tastyleaf", 1),
    ] {
        let town = town(id);
        let before = signs.len();
        for (sight, sign) in sights(&town) {
            let Sight::TavernSign { n } = sight else {
                continue;
            };
            signs.push(n);
            let spot = town.spots.iter().find(|s| s.source == sign.source).unwrap();
            let own = town.things.iter().filter(|t| t.source == sign.source);
            let mut houses = own.filter(|t| matches!(t.stand, Stand::Building(_)));
            let house = houses.next().expect(&spot.id);
            let (from, _) = town.visit(&spot.id).unwrap();
            for n in 0..=28u8 {
                let on = f32::from(n) / 40.0;
                let p = [
                    from[0] + (house.x - from[0]) * on,
                    from[1] + (house.z - from[1]) * on,
                ];
                assert!(town.solids.clear(p, 0.35), "{}: {p:?}", spot.id);
            }
            assert!(town.enter(&spot.id).is_some(), "{}", spot.id);
        }
        assert_eq!(signs.len() - before, count, "{id}");
    }
    signs.sort_unstable();
    // The guild of the Half-Cruros has a house in two towns.
    let mut all: Vec<u8> = (0..14).collect();
    all.push(13);
    assert_eq!(signs, all);
}

/// "The oldest place in the region. They only open for dinner."
#[test]
fn old_berts_bar_is_only_open_for_dinner() {
    let town = town("wingarest");
    let bar = town.spots.iter().find(|s| s.id.ends_with("old-berts-bar"));
    let from = town.visit(&bar.unwrap().id).unwrap().0;
    let guests = |hour: f32| {
        let all = town.people(from, 24.0, 0.0, hour);
        all.iter().filter(|p| p.stays).count()
    };
    assert_eq!(guests(12.0), 0);
    assert_eq!(guests(19.0), 6);
    assert_eq!(guests(2.0), 0);
}

/// "People basically keep the fire going out of tradition."
#[test]
fn one_walks_into_the_central_hut_and_somebody_is_by_its_fire_at_night() {
    let town = town("ganyrami");
    let hut = sights(&town)
        .into_iter()
        .find(|(s, _)| *s == Sight::CentralHut);
    let hut = hut.unwrap().1;
    let spot = town.spots.iter().find(|s| s.source == hut.source).unwrap();
    let (from, _) = town.visit(&spot.id).unwrap();
    let far = (from[0] - hut.x).hypot(from[1] - hut.z);
    let by_the_fire = 1.0 - 4.0 / far;
    for n in 0..=30u8 {
        let on = f32::from(n) / 30.0 * by_the_fire;
        let p = [
            from[0] + (hut.x - from[0]) * on,
            from[1] + (hut.z - from[1]) * on,
        ];
        assert!(town.solids.clear(p, 0.35), "{p:?}");
        assert!(town.ground.at(p[0], p[1]).walkable(), "{p:?}");
    }
    for (hour, least) in [(3.0, 2), (12.0, 5)] {
        let people = town.people([hut.x, hut.z], 10.0, 0.0, hour);
        assert!(people.iter().filter(|p| p.stays).count() >= least);
    }
}

#[test]
fn schools_factories_and_trades_have_their_names_over_the_door() {
    /// A place, and what is over its doors.
    type Named = (&'static str, &'static [Words]);
    let named: [(&str, &[Named]); 8] = [
        (
            "forway",
            &[
                ("cooking-school", &[Words::CookingSchool]),
                ("tailoring-school", &[Words::TailoringSchool]),
                ("construction-school", &[Words::ConstructionSchool]),
                ("accounting-school", &[Words::AccountingSchool]),
                ("historian-teaching-school", &[Words::HistorianSchool]),
                ("blacksmithign-school", &[Words::BlacksmithingSchool]),
                ("combat-school", &[Words::CombatSchool]),
                ("adventurer-school", &[Words::AdventurerSchool]),
                ("soul-energy-school", &[Words::SoulEnergySchool]),
            ],
        ),
        (
            "waterfall",
            &[("finger-cake-factory", &[Words::CakeFactory])],
        ),
        (
            "tolerideme",
            &[
                ("the-300kg-club", &[Words::HeavyClub]),
                ("the-alcohol-school", &[Words::AlcoholSchool]),
                ("redtree-processing-center", &[Words::Redtree]),
            ],
        ),
        (
            "flatland",
            &[
                ("outballs-spring-resort", &[Words::OutBalls]),
                ("inballs-spring-resort", &[Words::InBalls]),
            ],
        ),
        ("sweetlake", &[("black-gold-trading", &[Words::BlackGold])]),
        ("ganyrami", &[("bunas-fishery", &[Words::Fishery])]),
        (
            "blood",
            &[
                ("nari-extraction-coordination-office", &[Words::NariOffice]),
                ("animal-part-extraction-facility", &[Words::ColdStore]),
            ],
        ),
        (
            "sanbi",
            &[
                ("dockyard", &[Words::Dockyard]),
                ("fish-drier-factory", &[Words::FishDrier]),
                ("fish-oil-extractor", &[Words::FishOil]),
                ("ungandys-factory", &[Words::BombFactory]),
            ],
        ),
    ];
    for (id, places) in named {
        let town = town(id);
        for (place, names) in places {
            let spot = town.spots.iter().find(|s| s.id.ends_with(place));
            let spot = spot.unwrap_or_else(|| panic!("{id} has no {place}"));
            let own = town.things.iter().filter(|t| t.source == spot.source);
            let boards: Vec<_> = own.filter_map(town::says).collect();
            let says: Vec<_> = boards.iter().map(|(says, _)| *says).collect();
            assert_eq!(says, *names, "{place}");
            // One walks through below all of them.
            assert!(boards.iter().all(|(_, up)| up[0] > 2.3), "{boards:?}");
        }
    }
}

/// Where a town has no room for a shop, the Atlas has it sell at the market (`at_market` in shops/shops.json).
#[test]
fn trades_without_a_shop_sell_at_the_market() {
    for (id, count) in [
        ("waterfall", 12),
        ("gandew", 16),
        ("tolerideme", 9),
        // It has no market: each shop is by itself, and a few trades sell at home.
        ("deltacross", 0),
        ("sanbi", 0),
    ] {
        let town = town(id);
        let stalls: Vec<&Thing> = town
            .things
            .iter()
            .filter(|t| matches!(t.stand, Stand::Stall(_)))
            .collect();
        assert_eq!(stalls.len(), count, "{id}");
        for t in &stalls {
            assert!(
                town.ground.at(t.x, t.z).walkable(),
                "{id}: a stall in the water"
            );
            let (says, _) = town.says(t).expect("it has a sign");
            assert_eq!(says, format!("kind-{}", town.source(t.source).item));
            // Its seller stands behind the counter by day, and has gone home at night.
            let seller = |hour: f32| {
                let people = town.people([t.x, t.z], 3.0, 0.0, hour);
                people.iter().filter(|p| p.stays).count()
            };
            assert_eq!([seller(12.0), seller(23.0)], [1, 0], "{id}: {says}");
        }
        if let Some(t) = stalls.first() {
            // One comes in between them, and sees them.
            let (at, _) = town.visit("market-1").expect("it has a market");
            assert!(town.solids.clear(at, 0.3));
            assert!((at[0] - t.x).hypot(at[1] - t.z) < 25.0);
        }
    }
}
/// "We could put each one in a different hill" (Deovandski, 2026-12-31).
#[test]
fn each_bathhouse_has_a_hill_of_its_own() {
    let town = town("flatland");
    assert_eq!(town.hills.len(), 2);
    for (n, name) in ["outballs", "inballs"].into_iter().enumerate() {
        let baths = town.spots.iter().find(|s| s.id.contains(name)).unwrap();
        let hill = &town.hills[n];
        let high = hill.high;
        for t in town.things.iter().filter(|t| t.source == baths.source) {
            // All four corners are on the level top, so nothing leans or hangs in the air.
            let (s, c) = t.turn.sin_cos();
            for (u, v) in [(-0.5, -0.5), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5)] {
                let (u, v) = (u * t.w, v * t.d);
                let p = [t.x + u * c - v * s, t.z + u * s + v * c];
                assert!((hill.rise(p) - high).abs() < 1e-3, "{name}: {t:?}");
            }
        }
        let others = town.things.iter().filter(|t| t.source != baths.source);
        for t in others.filter(|t| matches!(t.stand, Stand::Building(_))) {
            let far = (t.x - hill.at[0]).hypot(t.z - hill.at[1]);
            assert!(far > hill.reach + t.w.min(t.d) / 2.0, "{name}: {t:?}");
        }
    }
    let between = [0, 1].map(|i| (town.hills[0].at[i] + town.hills[1].at[i]) / 2.0);
    assert_eq!(town.rise(between), 0.0, "there is a valley between them");
    let ground = &town.ground;
    for (n, kind) in ground.kinds.iter().enumerate() {
        let uphill = kind.wet() && *kind != Kind::Spring && town.rise(ground.spot(n)) > 0.0;
        assert!(!uphill, "{kind:?} at {:?}", ground.spot(n));
    }
}
