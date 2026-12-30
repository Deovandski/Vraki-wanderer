//! The names of the island's inns, hostels and hotels, which hang over their doors.
//!
//! They are the Atlas's own names. A test holds this list and the Atlas together, so a new inn there is found here.

use crate::geometry::V2;
use crate::raise::Raising;
use crate::signs::Words;
use crate::thing::{SourceId, Stand};

/// All of them, by town.
pub(crate) const NAMES: [&str; 54] = [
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
];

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
