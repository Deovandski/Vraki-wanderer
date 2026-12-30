//! What one can ride through the air: a creature of the Atlas (`models/creatures.json`), with its models.

use crate::Country;
use crate::models::Shape;
use atlas::{Creature, Hinge};
use std::sync::Arc;

/// The creature that everybody can ride: a Big Winga, as the guards of Forway do.
pub const BIG_WINGA: &str = "big-winga";

/// A creature that somebody can ride, and what it looks like in the air.
#[derive(Debug, Clone)]
pub struct Steed {
    /// What the Atlas says about it.
    pub creature: Creature,
    /// It, with its wings spread.
    pub model: Arc<Shape>,
    /// The seat and the reins on it. Both have the same zero, on the ground under the creature.
    pub gear: Arc<Shape>,
}

impl Steed {
    /// The creature with this id. Nothing while its models aren't loaded, or where the Atlas has none.
    pub fn of(country: &Country, id: &str) -> Option<Steed> {
        let creature = country.creatures.of(id)?;
        let pose = creature.pose("flies")?;
        Some(Steed {
            model: country.models.get(&pose.model)?.clone(),
            gear: country.models.get(pose.rider.as_ref()?)?.clone(),
            creature: creature.clone(),
        })
    }

    /// Where its wings turn.
    pub fn wings(&self) -> &[Hinge] {
        &self.creature.wings
    }
}
