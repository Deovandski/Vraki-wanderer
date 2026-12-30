//! Shops: a house with an awning over its door and a board beside it, so that one knows from across the street what is
//! sold there. Which kinds there are, their colours and the picture on the board come from the Atlas (`shops/shops.json`),
//! and so does the spot of each. How large the awning and the board are, is this engine's.

use crate::geometry::V2;
use crate::raise::Raising;
use crate::sights::{Sight, beside};
use crate::thing::{SourceId, Stand, Thing};
use atlas::Shop;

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

impl Raising<'_> {
    /// Hangs the awning and the board of a shop on the house that its place got.
    pub(crate) fn shop_front(&mut self, shop: &Shop, source: SourceId) {
        let Some(front) = &shop.front else { return };
        let house = self.things.iter().rev().find_map(|t| match t.stand {
            Stand::Building(_) if t.source == source => Some(*t),
            _ => None,
        });
        let Some(house) = house else { return };
        let n = self.fronts.iter().position(|(id, _)| *id == shop.id);
        let n = n.unwrap_or_else(|| {
            self.fronts.push((shop.id.clone(), front.clone()));
            self.fronts.len() - 1
        });
        let (m, turn): (V2, f32) = ([house.x, house.z], house.turn);
        let at = beside(m, turn, 0.0, -(house.d / 2.0));
        self.things.push(Thing {
            stand: Stand::Shop(n as u16),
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
