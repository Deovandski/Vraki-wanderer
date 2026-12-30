//! `models/creatures.json`: how large a creature is that a game shows in three dimensions, how it moves, and which models
//! show it. What it looks like is in `models/made/`.

use crate::{Refused, read_format};
use serde::{Deserialize, Serialize};

/// Every creature with a model.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Creatures {
    #[serde(default)]
    format: u32,
    creatures: Vec<Creature>,
}

/// One of them.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Creature {
    /// Its id.
    pub id: String,
    /// What it looks like, by what it does.
    pub models: Vec<Pose>,
    /// Where its wings turn.
    #[serde(default)]
    pub wings: Vec<Hinge>,
    #[serde(default)]
    facts: Vec<Fact>,
}

/// What it looks like while it does something.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pose {
    /// What it does: `stands` or `flies`.
    pub does: String,
    /// The model of it.
    pub model: String,
    /// The model of what a rider needs on it, with the same zero.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rider: Option<String>,
}

/// Where a wing turns, in the model that flies.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Hinge {
    /// How the ids of the parts of the wing begin.
    pub parts: String,
    /// The spot that they turn around, in the metres of the model.
    pub at: [f32; 3],
}

/// One number.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Fact {
    about: String,
    is: f64,
}

impl Creatures {
    /// Reads the file.
    pub fn read(file: &str, text: &str) -> Result<Creatures, Refused> {
        read_format(file, text, 1)
    }

    /// One of them, by its id.
    pub fn of(&self, id: &str) -> Option<&Creature> {
        self.creatures.iter().find(|c| c.id == id)
    }
}

impl Creature {
    /// A number of metres, or of metres a second: `tall`, `wings`, `eyes`, `speed`, `climb` and so on.
    pub fn is(&self, about: &str) -> Option<f64> {
        let mut facts = self.facts.iter();
        facts.find(|f| f.about == about).map(|f| f.is)
    }

    /// What it looks like while it does this.
    pub fn pose(&self, does: &str) -> Option<&Pose> {
        self.models.iter().find(|p| p.does == does)
    }
}
