//! The names of the island's inns, hostels and hotels, which hang over their doors.
//!
//! They are the Atlas's own names. A test holds this list and the Atlas together, so a new inn there is found here.

use crate::geometry::V2;
use crate::raise::Raising;
use crate::signs::Words;
use crate::thing::{Building, Roof, SourceId, Stand, Thing, Wall};
use crate::{Dice, Sight};

/// All of them, by town.
pub(crate) const NAMES: [&str; 62] = [
    // aldemeri
    "Burnt Barn Too Inn",
    // bahyum
    "Castle Mood Hostel",
    "Good Mood Inn",
    // blood
    "Warm Ash Hostel",
    "Bone Meal Inn",
    "Great Hunter Hotel",
    // cocona-island
    "Cocona Inn",
    // deltacross
    "The Floating Egua Hotel",
    "The Sunken Egua Hotel",
    "Two Pearl Hostel",
    // endlessfog
    "Damp Blanket Hostel",
    "Lonllow Breadcake Inn",
    "Fogged Window Hotel",
    // flatland
    "Geyser Side Hostel",
    "Boiling Ramen Inn",
    // forway
    "The Stamped Form Inn",
    "Red Corner Hotel",
    // fostwater
    "Glowing Harbor Inn",
    // freeish
    "Wrong Feet Hostel",
    "FoodShare Inn",
    "Green Circle Hotel",
    "Half Face Hotel",
    // gandew
    "Sandal Rack Hostel",
    "Two-Handed Bowl Inn",
    "Both Tusks Hotel",
    // ganyrami
    "No Badge Hostel",
    "New Name Inn",
    "Never Robbed Hotel",
    // long-bridge
    "Long Bridge Rest",
    // old-fuhrair
    "All In Inn",
    "Spent Sapphire Hotel",
    // sanbi
    "Broken Beak Hotel",
    "Fish Gut Hostel",
    "Lime White Hotel",
    // sundeath
    "Pathway Hostel",
    "Fost Eye Inn",
    "Drenched in Perfume Hotel",
    // sweetlake
    "Sticky Floor Hostel",
    "Black Mead Inn",
    "Hive View Hotel",
    // tastyleaf
    "WhiteLeaf Hotel/Tavern",
    "Fallen Leaf Hostel",
    "Glowing Tree Hotel",
    // tolerideme
    "Fixed Price Hostel",
    "On Time Inn",
    "Empty Glass Hotel",
    // triangle
    "Third Corner Hostel",
    "Same Hour Inn",
    "Storm-Proof Hotel",
    // waterfall
    "Above the Clouds Hotel",
    "Longing for Sun Hotel",
    "Halfway Inn",
    // wingarest
    "Mud Hole Hostel",
    "Lazy Morning Hotel",
    // Beside the roads, outside of every town.
    "To Bed Inn",
    "North Light Inn",
    "Shore Cast Inn",
    "First Steam Inn",
    "Banhia Traveler's Inn",
    "Blocked Road Inn",
    "Dry Wagon Inn",
    // Where the desert guides are.
    "Sunpathing Tower",
];

/// Those of them that stand beside a road.
pub const ROAD_INNS: &[&str] = {
    let (_, outside) = NAMES.split_at(54);
    outside.split_at(7).0
};

/// How wide and how deep a road inn is, in metres.
pub const ROAD_INN: V2 = [15.0, 9.0];

/// An inn beside a road, that no town has: its house, and its name over the door. `turn` 0 looks to the north. What it
/// looks like is this engine's own.
pub fn road_inn(name: &str, turn: f32, stilts: bool) -> Vec<Thing> {
    const ROOFS: [Roof; 6] = [
        Roof::Red,
        Roof::Brown,
        Roof::Blue,
        Roof::Moss,
        Roof::Straw,
        Roof::Slate,
    ];
    const FLOORS: u8 = 2;
    let mut dice = Dice::new(name);
    let stand = |stand, z, [w, d]: V2, high| Thing {
        stand,
        x: -turn.sin() * z,
        z: turn.cos() * z,
        w,
        d,
        turn,
        high,
        source: 0,
        lot: None,
    };
    let house = Stand::Building(Building {
        roof: *dice.pick(&ROOFS),
        wall: Wall::Cream,
        door: 0,
        floors: FLOORS,
        stilts,
        lamp: true,
        gothic: None,
    });
    let mut all = vec![stand(house, 0.0, ROAD_INN, f32::from(FLOORS) * 3.0)];
    // Under stilts nobody could read it.
    if let Some(says) = named(name).filter(|_| !stilts) {
        let [wide, deep, _] = says.board();
        let less = (ROAD_INN[0] * 0.96 / wide).min(1.0);
        let front = -ROAD_INN[1] / 2.0 - 0.1;
        let board = Stand::Sight(Sight::Board { says });
        all.push(stand(board, front, [wide * less, deep], 3.62));
    }
    all
}

/// The words for an inn of this name.
pub(crate) fn named(name: &str) -> Option<Words> {
    let n = NAMES.iter().position(|n| *n == name)?;
    u8::try_from(n).ok().map(|n| Words::Inn { n })
}

impl Raising<'_> {
    /// Hangs a name over the door of the house that a place got.
    pub(crate) fn name_inn(&mut self, says: Words, source: SourceId) {
        let house = self.things.iter().rev().find_map(|t| match t.stand {
            Stand::Building(b) if t.source == source => Some((*t, b.floors)),
            _ => None,
        });
        if let Some((t, floors)) = house {
            let (at, size): (V2, V2) = ([t.x, t.z], [t.w, t.d]);
            self.name_over(says, at, t.turn, size, floors, source);
        }
    }
}
