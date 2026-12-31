//! Fost lamps along the streets.
//!
//! Where the Atlas has the lamps of a town, one by one with their model (`made/street-lamps.json`), they stand there and
//! nowhere else. Everything below is for the towns that it doesn't tell about.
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

use crate::geometry::{V2, gap, nearest_on, walk};
use crate::models;
use crate::raise::{BODY, Mark, Raising};
use crate::steps::pause;
use crate::thing::{Source, Sprite, Stand, Thing};
use atlas::{Origin, Part};

/// How far it is from one lamp to the next, which stands on the other side.
const APART: f32 = 26.0;
pub(crate) const HIGH: f32 = 3.4;
const TREE: f32 = 9.5;
/// "In the Freeish Kingdom and around."
const TRUNK_PEOPLE: [&str; 2] = ["freeish", "new-freeish"];

/// Stands the lamps that the Atlas has up, and says whether it has any.
async fn told(r: &mut Raising<'_>) -> bool {
    let (layout, country) = (r.layout, r.country);
    let mut any = false;
    for row in country.rows.of(&layout.id) {
        let Some(shape) = country.models.get(&row.model) else {
            continue;
        };
        any = true;
        let way = layout.ways.iter().find(|w| w.id == row.way);
        let basis = way.and_then(|w| w.lamps_basis.clone());
        let source = r.add_source(Source {
            part: Some(Part::Ways),
            item: row.way.clone(),
            label: "the lamps in the middle of a street".into(),
            origin: Origin {
                line: way.map_or(0, |w| w.origin.line),
                basis: basis.unwrap_or_default(),
                source: layout.roads.lamps.source.clone(),
            },
            rule: None,
            file: None,
        });
        let at = row
            .at
            .iter()
            .map(|[x, y, faces]| (r.plan.ground([*x, *y]), *faces as f32));
        // One in the sea would have nothing to stand on. The Atlas had 32 of those once.
        let at: Vec<_> = at.filter(|(p, _)| !r.ground.at(p[0], p[1]).wet()).collect();
        models::line_up(r, "lamp", shape, at.into_iter(), source).await;
        let [low, high] = shape.model.bounds();
        let middle = [low[0], low[2], high[0], high[2]].map(f32::abs);
        let middle = middle.into_iter().fold(0.0, f32::max);
        if let Some(s) = r.streets.iter_mut().find(|s| s.id == row.way) {
            s.middle = middle;
        }
    }
    any
}

/// Lamps in the middle of a street stand right before the eyes of whoever begins there. So they take a step to the side,
/// and look the same way.
fn step_aside(r: &Raising<'_>, spots: &mut [Mark]) {
    let solids = r.solids();
    let lamps: Vec<V2> = r
        .things
        .iter()
        .filter_map(|t| match t.stand {
            Stand::Model(n) if r.models[usize::from(n)].row => Some([t.x, t.z]),
            _ => None,
        })
        .collect();
    let free = |[from, sight]: [V2; 2]| {
        let before = |l: &&V2| gap(from, **l) < 30.0;
        let near = |l: &V2| nearest_on(&[from, sight], *l).is_some_and(|n| n.1 < 1.6);
        !lamps.iter().filter(before).any(near) && solids.clear(from, 2.0 * BODY)
    };
    for begin in spots.iter_mut().filter_map(|m| m.begin.as_mut()) {
        let (from, sight) = *begin;
        let long = gap(from, sight).max(0.1);
        let right = [(from[1] - sight[1]) / long, (sight[0] - from[0]) / long];
        let to = |v: f32| [from, sight].map(|p| [p[0] + right[0] * v, p[1] + right[1] * v]);
        let steps = [0.0, 2.2, -2.2, 3.5, -3.5];
        if let Some([from, sight]) = steps.into_iter().map(to).find(|b| free(*b)) {
            *begin = (from, sight);
        }
    }
}

pub(crate) async fn light(r: &mut Raising<'_>, spots: &mut [Mark]) {
    if told(r).await {
        step_aside(r, spots);
        return;
    }
    let trees = TRUNK_PEOPLE.contains(&r.layout.id.as_str());
    let (sprite, high, room) = if trees {
        (Sprite::SoulTree, TREE, 1.6)
    } else if r.habits.fire {
        (Sprite::Torch, HIGH, 0.3)
    } else {
        (Sprite::Lamp, HIGH, 0.3)
    };
    let solids = r.solids();
    let mut lamps: Vec<Thing> = vec![];
    let streets = r.streets.clone();
    for s in streets.iter().filter(|s| s.is_street()) {
        pause().await;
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
                && !kind.street()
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
            } else if r.habits.fire {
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
