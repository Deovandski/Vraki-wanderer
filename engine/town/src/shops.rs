//! Shops: a house with an awning over its door and a board beside it, so that one knows from across the street what is
//! sold there. Which kinds there are, their colours and the picture on the board come from the Atlas (`shops/shops.json`),
//! and so does the spot of each. How large the awning and the board are, is this engine's.

use crate::folk::Build;
use crate::geometry::V2;
use crate::people::{LOOKS, Person};
use crate::raise::Raising;
use crate::sights::{Sight, beside};
use crate::taverns::Regular;
use crate::thing::{Source, SourceId, Stand, Thing};
use atlas::{Front, Origin, Shop};
use std::f32::consts::{PI, TAU};

/// How wide the awning is and how far it reaches out, and how high its two edges hang, in metres.
pub const AWNING: [f32; 2] = [4.4, 1.3];
/// Its outer edge, and the one at the wall.
pub const EDGES: [f32; 2] = [2.35, 2.85];
/// How wide and how high the board is.
pub const BOARD: f32 = 1.1;
/// How far beside the middle of the house its middle is.
pub const ASIDE: f32 = 3.0;
/// How high its foot is.
pub const FOOT: f32 = 1.35;

/// The house of a shop: how wide and how deep, and with how many floors.
pub(crate) const HOUSE: ([f32; 2], u8) = ([9.0, 8.5], 2);

/// A stall at a market: how wide and how deep it is, and how high its cloth is in front and behind.
pub const STALL: [f32; 2] = [3.0, 2.0];
/// Its cloth, in front and behind.
pub const CLOTH: [f32; 2] = [2.15, 2.6];
/// The board stands on the front edge of the cloth. How wide and high it is.
pub const STALL_BOARD: f32 = 0.95;

impl Raising<'_> {
    /// The stalls of the trades that sell at this town's market, in a ring that looks inwards, each with its seller. Says
    /// where somebody stands who comes there, in the gap in the south, and what they look at. Nothing where the Atlas has none.
    pub(crate) fn market(&mut self, at: V2, market: SourceId) -> Option<(V2, V2)> {
        let (shops, id) = (&self.country.shops, &self.layout.id);
        let trades: Vec<&Shop> = shops.at_market(id).filter(|s| s.front.is_some()).collect();
        if trades.is_empty() {
            return None;
        }
        let r = 8.0 + trades.len() as f32 / 6.0;
        let at = self.settle(at, r + STALL[1]);
        for (n, shop) in trades.iter().enumerate() {
            let Some(front) = &shop.front else { continue };
            // None of them stands right in the south, where one comes in.
            let a = (n as f32 + 0.5) / trades.len() as f32 * TAU + PI;
            let (s, c) = a.sin_cos();
            let m = [at[0] + s * r, at[1] - c * r];
            let origin = self.sources[market as usize].origin.clone();
            let source = self.add_source(Source {
                part: None,
                item: shop.id.clone(),
                label: format!("{} at the market", shop.name),
                origin: Origin { line: 0, ..origin },
                rule: Some("one stall for each trade that has no shop in this town"),
                file: Some("shops/shops.json".into()),
            });
            let stall = Thing {
                stand: Stand::Stall(self.front(&shop.id, front)),
                x: m[0],
                z: m[1],
                w: STALL[0],
                d: STALL[1],
                turn: a + PI,
                high: CLOTH[0] + STALL_BOARD,
                source,
                lot: None,
            };
            self.things.push(stall);
            let mut dice = self.dice(&format!("market/{}", shop.id));
            self.regulars.push(Regular {
                who: Person {
                    at: beside(m, stall.turn, 0.0, 0.5),
                    way: [-s, c],
                    look: (dice.roll() * f32::from(LOOKS)) as u8,
                    step: false,
                    stays: true,
                    build: Build::default(),
                },
                hours: [7.0, 19.0],
            });
        }
        Some(([at[0], at[1] + r - 1.5], at))
    }

    /// The number of what a kind of shop looks like.
    fn front(&mut self, id: &str, front: &Front) -> u16 {
        let n = self.fronts.iter().position(|(known, _)| known == id);
        let n = n.unwrap_or_else(|| {
            self.fronts.push((id.into(), front.clone()));
            self.fronts.len() - 1
        });
        n as u16
    }

    /// Hangs the awning and the board of a shop on the house that its place got.
    pub(crate) fn shop_front(&mut self, shop: &Shop, source: SourceId) {
        let Some(front) = &shop.front else { return };
        let house = self.things.iter().rev().find_map(|t| match t.stand {
            Stand::Building(_) if t.source == source => Some(*t),
            _ => None,
        });
        let Some(house) = house else { return };
        let n = self.front(&shop.id, front);
        let (m, turn): (V2, f32) = ([house.x, house.z], house.turn);
        let at = beside(m, turn, 0.0, -(house.d / 2.0));
        self.things.push(Thing {
            stand: Stand::Shop(n),
            x: at[0],
            z: at[1],
            w: AWNING[0].max(2.0 * (ASIDE + BOARD / 2.0)),
            d: 2.0 * AWNING[1],
            turn,
            high: EDGES[1],
            source,
            lot: None,
        });
        if front.chimney {
            // On the ridge, a little beside the middle, and higher than the roof is.
            let top = beside(m, turn, house.w * 0.3, 0.0);
            let high = house.high + house.d.min(house.w) * 0.42 + 1.2;
            self.sight(Sight::Smokestack, top, [1.1, 1.1, high], turn, source);
        }
    }
}
