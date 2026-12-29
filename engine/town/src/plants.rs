//! Trees and bushes, wherever the country is open.
//!
//! The Atlas says what kind of land it is and how wild; which spot has a tree is this engine's own rule, and each spot
//! throws its own dice.

use crate::bruntos::{self, LONLLOW};
use crate::geometry::{V2, gap, nearest_on};
use crate::ground::Kind;
use crate::raise::{BODY, Mark, Raising};
use crate::solid::Solids;
use crate::thing::{Sprite, Stand, Thing};
use crate::{Dice, Sight, stings};

/// How full of trees each kind of land is (1 is a closed forest), and which ones grow there. The shares are the Atlas's
/// own (`COUNTRY` in `src/atlas/pixel/nature.ts`).
fn grows(kind: Kind) -> Option<(f32, &'static [Sprite])> {
    use Sprite::*;
    Some(match kind {
        Kind::Forest => (0.86, &[RoundTree, Pine, RoundTree, Pine, Bush]),
        Kind::Redtree => (0.86, &[Redtree, Redtree, Redtree, Bush]),
        Kind::Grass => (0.2, &[RoundTree, RoundTree, Bush]),
        Kind::Savanna => (0.12, &[DryTree, DryTree, Bush]),
        Kind::Desert => (0.05, &[Palm, DryTree]),
        Kind::Mountain => (0.06, &[Pine]),
        Kind::Snow => (0.12, &[SnowPine]),
        Kind::Rock => (0.04, &[Pine]),
        Kind::DeadGround | Kind::Ash => (0.12, &[DeadTree]),
        _ => return None,
    })
}

/// How far apart trees stand in a closed forest, and how far from a city's streets they are worth standing up.
const APART_IN_VILLAGE: f32 = 6.5;
const APART_IN_CITY: f32 = 8.5;
const IN_SIGHT_OF_CITY: f32 = 220.0;

/// How wide the view from the street to a named house stays free of trees, on either side.
const VIEW: f32 = 4.5;

/// What one looks at who arrives at one of the town's own spots, from where to where.
fn views(r: &Raising<'_>, spots: &[Mark]) -> Vec<[V2; 2]> {
    spots
        .iter()
        .filter_map(|s| {
            if let Some((from, seen)) = s.begin {
                return Some([from, seen]);
            }
            let house = r.things.iter().find(|t| t.source == s.source)?;
            let way = [s.at[0] - house.x, s.at[1] - house.z];
            let long = way[0].hypot(way[1]).max(1e-3);
            // As far as `Town::visit` goes back.
            let far = (house.w.max(house.d) * 0.8 + house.high).clamp(12.0, 45.0) + 3.0;
            Some([s.at, [0, 1].map(|i| s.at[i] + way[i] / long * far)])
        })
        .collect()
}

pub(crate) fn plant(r: &mut Raising<'_>, spots: &[Mark]) {
    let source = r.rule(
        None,
        "trees",
        "a tree",
        "one chance in every square of open country, by how wild the Atlas says the land is",
    );
    let village = r.village();
    let apart = if village {
        APART_IN_VILLAGE
    } else {
        APART_IN_CITY
    };
    let wild = r.look.wild.unwrap_or(1.0);
    let red = r.look.trees.as_deref() == Some("redtree");
    let lonllows = bruntos::home(&r.layout.id);
    let solids = Solids::new(&r.things);
    let near_town = (!village).then(|| r.ground.far(|k| matches!(k, Kind::Street | Kind::Floor)));
    let family = Dice::new(&format!("{}/trees", r.layout.id));
    let (w, h) = (
        r.ground.w as f32 * r.ground.cell,
        r.ground.h as f32 * r.ground.cell,
    );
    // No wood hides a nest of the Sweet Stings: the Atlas draws only flowers around them. Nor does one hide a sight.
    let mut kept: Vec<(V2, f32)> = stings::nests(r)
        .iter()
        .map(|n| ([n.x, n.z], stings::GARDEN))
        .collect();
    kept.extend(r.things.iter().filter_map(|t| match t.stand {
        Stand::Sight(Sight::Tent | Sight::Campfire) => None,
        // One sees all of this one, and its garden.
        Stand::Sight(Sight::GreatBrunto) => Some(([t.x, t.z], 34.0)),
        Stand::Sight(_) => Some(([t.x, t.z], t.w * 0.7 + 11.0)),
        _ => None,
    }));
    kept.extend(r.line.iter().flat_map(|l| l.low()));
    let views = views(r, spots);
    let mut trees = vec![];
    for j in 0..(h / apart) as i64 {
        for i in 0..(w / apart) as i64 {
            let mut dice = family.numbered([i, j, 0]);
            let x = r.ground.x0 + (i as f32 + dice.between(0.15, 0.85)) * apart;
            let z = r.ground.z0 + (j as f32 + dice.between(0.15, 0.85)) * apart;
            let kind = r.ground.at(x, z);
            let Some((full, sprites)) = grows(kind) else {
                continue;
            };
            if !dice.chance(full * wild) {
                continue;
            }
            if kept.iter().any(|(at, far)| gap(*at, [x, z]) < *far) {
                continue;
            }
            if views
                .iter()
                .any(|v| nearest_on(v, [x, z]).is_some_and(|n| n.1 < VIEW))
            {
                continue;
            }
            if let (Some(far), Some(i)) = (&near_town, r.ground.index(x, z))
                && far[i] > IN_SIGHT_OF_CITY
            {
                continue;
            }
            let open = [[1.6, 0.0], [-1.6, 0.0], [0.0, 1.6], [0.0, -1.6]]
                .iter()
                .all(|o| r.ground.at(x + o[0], z + o[1]).country());
            if !open || !solids.clear([x, z], 2.0 + BODY) {
                continue;
            }
            let mut sprite = *dice.pick(sprites);
            if red && matches!(sprite, Sprite::RoundTree | Sprite::Pine) {
                sprite = Sprite::Redtree;
            }
            // "Endlessfog primarily" (the World Lore, Flora.md).
            if lonllows && sprite == Sprite::RoundTree && dice.chance(0.6) {
                sprite = Sprite::Lonllow;
            }
            let high = match sprite {
                Sprite::Lonllow => dice.between(LONLLOW[0], LONLLOW[1]),
                Sprite::Bush => dice.between(0.9, 1.5),
                Sprite::DeadTree | Sprite::DryTree => dice.between(4.0, 6.0),
                _ => dice.between(5.5, 9.0),
            };
            trees.push(Thing {
                stand: Stand::Sprite(sprite),
                x,
                z,
                w: high
                    * match sprite {
                        Sprite::Bush => 1.3,
                        Sprite::Lonllow => 1.0,
                        _ => 0.9,
                    },
                d: 0.0,
                turn: 0.0,
                high,
                source,
                lot: None,
            });
        }
    }
    r.things.append(&mut trees);
}
