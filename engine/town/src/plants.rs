//! Trees and bushes, wherever the country is open.
//!
//! The Atlas says what kind of land it is and how wild; which spot has a tree is this engine's own rule, and each spot
//! throws its own dice.

use crate::bruntos::{self, LONLLOW};
use crate::geometry::{V2, gap, nearest_on};
use crate::ground::{Ground, Kind};
use crate::raise::{BODY, Mark, Raising, Town};
use crate::steps::pause;
use crate::thing::{SourceId, Sprite, Stand, Thing};
use crate::{Dice, Sight, Solids, stings};

/// How full of trees each kind of land is (1 is a closed forest), and which ones grow there. The shares are the Atlas's
/// own (`COUNTRY` in `src/atlas/pixel/nature.ts`).
pub fn grows(kind: Kind) -> Option<(f32, &'static [Sprite])> {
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

/// Stands one up, as large as chance has it.
pub fn tree(sprite: Sprite, [x, z]: V2, dice: &mut Dice, source: SourceId) -> Thing {
    let high = match sprite {
        Sprite::Lonllow => dice.between(LONLLOW[0], LONLLOW[1]),
        Sprite::Bush => dice.between(0.9, 1.5),
        Sprite::DeadTree | Sprite::DryTree => dice.between(4.0, 6.0),
        _ => dice.between(5.5, 9.0),
    };
    Thing {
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
    }
}

/// Which spot of a town's country has a tree.
#[derive(Debug, Clone)]
pub(crate) struct Wood {
    family: Dice,
    /// How wide a square is that can have one tree.
    apart: f32,
    /// How many of them there are from west to east.
    across: i64,
    wild: f32,
    red: bool,
    lonllows: bool,
    source: SourceId,
    /// Where none grows, and how far around that.
    kept: Vec<(V2, f32)>,
    /// The squares far from a city's streets that may have one. There are too many of those to stand them all up: they grow
    /// when somebody comes near ([`Town::wild_trees`]).
    beyond: Vec<bool>,
    /// Where those are: see [`Town::wilds`].
    wilds: Vec<V2>,
}

impl Wood {
    /// The dice of a square, and the spot in it.
    fn spot(&self, ground: &Ground, i: i64, j: i64) -> (Dice, V2) {
        let mut dice = self.family.numbered([i, j, 0]);
        let x = ground.x0 + (i as f32 + dice.between(0.15, 0.85)) * self.apart;
        let z = ground.z0 + (j as f32 + dice.between(0.15, 0.85)) * self.apart;
        (dice, [x, z])
    }

    /// What grows in a square, if anything does.
    fn grows(&self, ground: &Ground, i: i64, j: i64) -> Option<(Dice, V2, &'static [Sprite])> {
        let (mut dice, at) = self.spot(ground, i, j);
        let (full, sprites) = grows(ground.at(at[0], at[1]))?;
        let kept = || self.kept.iter().any(|(m, far)| gap(*m, at) < *far);
        (dice.chance(full * self.wild) && !kept()).then_some((dice, at, sprites))
    }

    /// Stands it up, where the country is open.
    fn stand(
        &self,
        ground: &Ground,
        solids: &Solids,
        (mut dice, [x, z], sprites): (Dice, V2, &[Sprite]),
    ) -> Option<Thing> {
        let open = [[1.6, 0.0], [-1.6, 0.0], [0.0, 1.6], [0.0, -1.6]]
            .iter()
            .all(|o| ground.at(x + o[0], z + o[1]).country());
        if !open || !solids.clear([x, z], 2.0 + BODY) {
            return None;
        }
        let mut sprite = *dice.pick(sprites);
        if self.red && matches!(sprite, Sprite::RoundTree | Sprite::Pine) {
            sprite = Sprite::Redtree;
        }
        // "Endlessfog primarily" (the World Lore, Flora.md).
        if self.lonllows && sprite == Sprite::RoundTree && dice.chance(0.6) {
            sprite = Sprite::Lonllow;
        }
        Some(tree(sprite, [x, z], &mut dice, self.source))
    }
}

impl Town {
    /// The trees far from the streets of a city, between two corners.
    pub fn wild_trees(&self, low: V2, high: V2) -> Vec<Thing> {
        let Some(wood) = self.wood.as_ref().filter(|w| !w.beyond.is_empty()) else {
            return vec![];
        };
        let g = &self.ground;
        let down = wood.beyond.len() as i64 / wood.across;
        let cells = |from: f32, to: f32, zero: f32, most: i64| {
            let cell = |v: f32| ((v - zero) / wood.apart).floor() as i64;
            cell(from).max(0)..(cell(to) + 1).min(most)
        };
        let across = cells(low[0], high[0], g.x0, wood.across);
        cells(low[1], high[1], g.z0, down)
            .flat_map(|j| across.clone().map(move |i| (i, j)))
            .filter(|(i, j)| wood.beyond[(j * wood.across + i) as usize])
            .filter_map(|(i, j)| wood.stand(g, &self.solids, wood.grows(g, i, j)?))
            .filter(|t| t.x >= low[0] && t.z >= low[1] && t.x < high[0] && t.z < high[1])
            .collect()
    }

    /// The spots far from the streets that may have a tree. Of those in one square of 16 metres one is enough.
    pub fn wilds(&self) -> impl Iterator<Item = V2> {
        self.wood.iter().flat_map(|w| w.wilds.iter().copied())
    }
}

/// Plants the trees that stand near somebody's street, and tells which others there may be.
pub(crate) async fn plant(r: &mut Raising<'_>, spots: &[Mark]) -> Wood {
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
    let solids = r.solids();
    let near_town = match village {
        true => None,
        false => Some(r.ground.far(|k| k.street() || k == Kind::Floor).await),
    };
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
    let (across, down) = ((w / apart) as i64, (h / apart) as i64);
    let mut wood = Wood {
        family: Dice::new(&format!("{}/trees", r.layout.id)),
        apart,
        across,
        wild: r.look.wild.unwrap_or(1.0),
        red: r.look.trees.as_deref() == Some("redtree"),
        lonllows: bruntos::home(&r.layout.id),
        source,
        kept,
        beyond: vec![],
        wilds: vec![],
    };
    let mut beyond = vec![false; if village { 0 } else { (across * down) as usize }];
    let mut trees = vec![];
    let mut last = None;
    for j in 0..down {
        pause().await;
        for i in 0..across {
            let Some(found) = wood.grows(&r.ground, i, j) else {
                continue;
            };
            let at = found.1;
            let blocks = |v: &[V2; 2]| nearest_on(v, at).is_some_and(|n| n.1 < VIEW);
            if views.iter().any(blocks) {
                continue;
            }
            if let (Some(far), Some(n)) = (&near_town, r.ground.index(at[0], at[1]))
                && far[n] > IN_SIGHT_OF_CITY
            {
                beyond[(j * across + i) as usize] = true;
                let square = at.map(|v| (v / 16.0).floor());
                if last.replace(square) != Some(square) {
                    wood.wilds.push(at);
                }
                continue;
            }
            trees.extend(wood.stand(&r.ground, &solids, found));
        }
    }
    r.things.append(&mut trees);
    wood.beyond = beyond;
    wood
}
