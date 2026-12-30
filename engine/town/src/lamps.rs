//! Fost lamps along the streets.
//!
//! The World Lore has the lamps (Natural and Crafted Resources.md: fost stones in glass and wood, lit by salt water, used
//! at night, and beasts keep away from them). That a city sets them along its streets is this engine's own rule.
//!
//! Gandew and Sundeath light theirs with torches of animal fat: they are far from the mines, and in Gandew "public settings
//! mostly rely on fire for light/heat as tradition demands", with fost stones inside the homes (Kingdoms.md).
//!
//! Beside the door of every other house hangs one too, as in the villages around Sanbi (Vol 2, picture 2_3; Deovandski,
//! 2026-12-30: "houses in villages and the city too have fost stone lamps").
//!
//! In Freeish it is the Trunk People who light the streets, from old Soul Wood trees "amongst the roads" (the World
//! Lore, Beasts.md and Kingdoms.md).

use crate::geometry::{gap, nearest_on, walk};
use crate::raise::{BODY, Mark, Raising};
use crate::solid::Solids;
use crate::thing::{Sprite, Stand, Thing};

/// How far it is from one lamp to the next, which stands on the other side.
const APART: f32 = 26.0;
pub(crate) const HIGH: f32 = 3.4;
const TREE: f32 = 9.5;
/// "In the Freeish Kingdom and around."
const TRUNK_PEOPLE: [&str; 2] = ["freeish", "new-freeish"];

/// "Gandew and Sundeath use more torches than elsewhere" (Natural and Crafted Resources.md).
const TORCHES: [&str; 2] = ["gandew", "sundeath"];

/// Does a town light its streets with fire?
pub(crate) fn burns(town: &str) -> bool {
    TORCHES.contains(&town)
}

pub(crate) fn light(r: &mut Raising<'_>, spots: &[Mark]) {
    let trees = TRUNK_PEOPLE.contains(&r.layout.id.as_str());
    let (sprite, high, room) = if trees {
        (Sprite::SoulTree, TREE, 1.6)
    } else if burns(&r.layout.id) {
        (Sprite::Torch, HIGH, 0.3)
    } else {
        (Sprite::Lamp, HIGH, 0.3)
    };
    let solids = Solids::new(&r.things);
    let mut lamps: Vec<Thing> = vec![];
    let streets = r.streets.clone();
    for s in streets.iter().filter(|s| s.is_street()) {
        let mut found = vec![];
        let mut left = false;
        walk(&s.line, APART, |p, way, _| {
            left = !left;
            let out = (s.half + 0.4 + room) * if left { 1.0 } else { -1.0 };
            found.push([p[0] - way[1] * out, p[1] + way[0] * out]);
        });
        let fits = |at: &[f32; 2]| {
            let kind = r.ground.at(at[0], at[1]);
            // Off the wagons' way, and with room to walk around it.
            kind.walkable()
                && kind != crate::Kind::Street
                && solids.clear(*at, 2.0 * BODY + room)
                // Nor right before the eyes of somebody whose walk begins there.
                && spots
                    .iter()
                    .filter_map(|m| m.begin)
                    .all(|(from, sight)| {
                        let near = nearest_on(&[from, sight], *at);
                        gap(from, *at) > 9.0 && near.is_none_or(|n| n.1 > 4.0)
                    })
                && lamps
                    .iter()
                    .all(|l| (l.x - at[0]).hypot(l.z - at[1]) > APART * 0.4)
        };
        let found: Vec<_> = found.into_iter().filter(fits).collect();
        if found.is_empty() {
            continue;
        }
        let source = r.rule(
            None,
            &s.id,
            if trees {
                "one of the Trunk People, in a Soul Wood tree"
            } else if burns(&r.layout.id) {
                "a torch"
            } else {
                "a fost lamp"
            },
            "one every 26 metres, on both sides of a city's streets in turn",
        );
        lamps.extend(found.into_iter().map(|[x, z]| Thing {
            stand: Stand::Sprite(sprite),
            x,
            z,
            w: high,
            d: 0.0,
            turn: 0.0,
            high,
            source,
            lot: None,
        }));
    }
    r.things.extend(lamps);
}
