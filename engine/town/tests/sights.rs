//! What only a town or two have stands there, and can be walked to.

use atlas::{Layout, Looks, Scenery, Sides, View, WorldMap};
use town::{Country, Kind, Sight, Stand, Thing, Town, raise};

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
        ("flatland", Sight::Mine { cold: false }, 1),
        ("blood", Sight::Fireplace, 5),
        ("blood", Sight::Crane, 4),
        ("old-fuhrair", cold, 2),
        ("wingarest", Sight::RedWinga, 1),
        ("gandew", Sight::Ballista, 1),
        ("fork-point", Sight::Tent, 3),
        ("sanbi", Sight::Geyser, 0),
    ] {
        let town = town(id);
        let found = sights(&town);
        let n = found.iter().filter(|(s, _)| *s == sight).count();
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
