//! The mountain around the steps that a town has cut into it: Gandew.
//!
//! "Near 90-degree steps cut into the mountain, each one a massive circle around it" (Kingdoms.md). The steps themselves
//! are the town's ground (`town/src/terraces.rs`). Here is the rock between them: under the edge of a step it falls away,
//! and from there it goes down to the top of the wall behind the step below. So whoever flies over an edge has a mountain
//! under them, and no end of the world before them.

use crate::Spot;
use crate::relief::{Relief, ease};
use serde::{Deserialize, Serialize};
use town::{BRINK, Kind, Ledge, WALL};

/// How much higher the mountain is than the wall behind its highest step: "just a little bit more mountain on top"
/// (Kingdoms.md). In metres, as all that follows.
const OVER: f64 = 30.0;
/// How far under a step its rock lies, so that it never comes through.
const UNDER: f64 = 2.0;
/// So far from where its height changes all at once a corner of a piece has to be, so that no slope comes through the
/// ground of a step: two squares of a piece, from corner to corner.
const CLEAR: f64 = 25.0;
/// How far out from its foot the mountain is as the map has it again.
const FOOT: f64 = 500.0;
/// How far around the highest step snow lies.
const SNOW: f64 = 60.0;

/// A step: how far its parts are from the middle of the mountain, and how high it lies over the lowest one, in metres.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Tier {
    /// Where the level top of the wall behind it begins.
    pub shoulder: f64,
    /// Where that wall stands.
    pub wall: f64,
    /// Where it ends.
    pub edge: f64,
    /// How high it lies.
    pub up: f64,
}

impl Tier {
    pub(crate) fn of(ledge: &Ledge) -> Tier {
        let round = |v: f32| (f64::from(v) * 100.0).round() / 100.0;
        Tier {
            shoulder: round(ledge.shoulder),
            wall: round(ledge.wall),
            edge: round(ledge.edge),
            up: round(ledge.up),
        }
    }

    fn top(&self) -> f64 {
        self.up + f64::from(WALL)
    }
}

fn far(own: Spot) -> f64 {
    own[0].hypot(own[1])
}

/// How far a spot is from the ground of the nearest step: less than nothing on it.
pub(crate) fn off(tiers: &[Tier], own: Spot) -> f64 {
    let far = far(own);
    let off = tiers.iter().map(|t| (t.shoulder - far).max(far - t.edge));
    off.fold(f64::INFINITY, f64::min)
}

/// Does a spot lie on the mountain, or under it, and not before its foot?
pub(crate) fn on_the_mountain(tiers: &[Tier], own: Spot) -> bool {
    tiers.iter().any(|t| far(own) < t.edge)
}

/// What the mountain is made of: nothing before its foot, where the map says it.
pub(crate) fn kind(tiers: &[Tier], own: Spot) -> Option<Kind> {
    let top = tiers.last()?;
    on_the_mountain(tiers, own).then(|| {
        if far(own) < top.edge + SNOW && tiers.len() > 1 {
            Kind::Snow
        } else {
            Kind::Mountain
        }
    })
}

/// How high the mountain is, counted from the lowest step. `natural` is how high the map has it.
pub(crate) fn height(tiers: &[Tier], own: Spot, at: Spot, natural: f64, relief: &Relief) -> f64 {
    let far = far(own);
    let brink = f64::from(BRINK);
    let Some(lowest) = tiers.first() else {
        return natural;
    };
    // Before its foot the land is as the map has it, but not so high that the edge isn't one any more.
    if far > lowest.edge - CLEAR {
        let most = lowest.up - f64::from(WALL);
        let over = (natural - most).max(0.0);
        return natural - over * (1.0 - ease((far - lowest.edge) / FOOT));
    }
    for (n, t) in tiers.iter().enumerate() {
        if far > t.wall - CLEAR {
            return t.up - UNDER;
        }
        // From the top of its wall to the foot of the next one, or to the top of the mountain.
        let (to, foot, hills) = match tiers.get(n + 1) {
            Some(next) if far <= next.edge - CLEAR => continue,
            Some(next) => (next.edge, next.up - brink, 5.0),
            None => (0.0, t.top() + OVER, 12.0),
        };
        let part = ((t.shoulder - far) / (t.shoulder - to)).clamp(0.0, 1.0);
        let between = (part * std::f64::consts::PI).sin();
        let hills = relief.hills(at, 90.0) * hills * between;
        return t.top() + (foot - t.top()) * ease(part) + hills;
    }
    natural
}
