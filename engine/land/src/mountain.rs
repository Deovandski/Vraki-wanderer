//! The mountain over a town that lies inside of one: Sundeath.
//!
//! "A lot of Sundeath is inside the mountain, roads included. It has a main door on the front of the mountain" (the World
//! Lore, City.md). The front itself is the town's (`town/src/outside.rs`), and so is the desert before it. Here is the
//! rest of that mountain: from the top of its front back over the cavern, and down to the land on the other three sides.
//! So whoever walks or flies out of that desert has land before them on every side. How high a mountain is over its town,
//! the Atlas doesn't say.

use crate::Spot;
use crate::relief::ease;
use serde::{Deserialize, Serialize};
use town::{FOOT, Kind, LEAN, Town, ridge};

/// How high the mountain is behind its front, in metres, as all that follows. The roof of a cavern is 68 metres high.
const OVER: f64 = 110.0;
/// How much its hills add to that.
const HILLS: f64 = 14.0;
/// How far behind the top of its front it is as high as that.
const BACK: f64 = 300.0;
/// How far in from its other sides it is, and how round its corners are.
const SIDES: f64 = 260.0;
const ROUND: f64 = 700.0;
/// How far behind the front the land lies, so that it never comes through.
const UNDER: f64 = 12.0;
/// The level ground of the town goes on under the land, which lies this much higher.
const ABOVE: f64 = 0.06;

/// Where the front of the mountain is, in the town's own metres.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Front {
    /// The main door, inside the mountain.
    pub door: Spot,
    /// Which way that leads in: along one of the two axes.
    pub into: Spot,
}

impl Front {
    pub(crate) fn of(town: &Town) -> Option<Front> {
        let [door, into] = town.main_door()?;
        let round = |v: f32| (f64::from(v) * 100.0).round() / 100.0;
        Some(Front {
            door: door.map(round),
            into: into.map(round),
        })
    }

    /// How far behind the foot of the front a spot is: less than nothing before it.
    pub(crate) fn behind(&self, own: Spot) -> f64 {
        let d = [own[0] - self.door[0], own[1] - self.door[1]];
        d[0] * self.into[0] + d[1] * self.into[1] + f64::from(FOOT)
    }

    /// How high the front is there, going back from its foot.
    fn ridge(&self, own: Spot) -> f64 {
        let d = [own[0] - self.door[0], own[1] - self.door[1]];
        f64::from(ridge((d[0] * self.into[1] - d[1] * self.into[0]) as f32))
    }

    /// The part of a town's ground that lies open before the mountain: its corners in the north west and the south east.
    pub(crate) fn open(&self, [mut low, mut high]: [Spot; 2]) -> [Spot; 2] {
        let k = usize::from(self.into[1] != 0.0);
        let foot = self.door[k] - self.into[k] * f64::from(FOOT);
        if self.into[k] < 0.0 {
            low[k] = foot;
        } else {
            high[k] = foot;
        }
        [low, high]
    }

    /// How high the mountain is over the town's ground. `hills` is from -1 to 1.
    pub(crate) fn height(&self, own: Spot, ground: [Spot; 2], hills: f64) -> f64 {
        let (behind, ridge) = (self.behind(own), self.ridge(own));
        let under = UNDER * ease(ridge / 20.0);
        let top = ridge * f64::from(LEAN) + under;
        let front = ((behind - under).max(0.0) / f64::from(LEAN)).min(ridge);
        let back = (OVER + HILLS * hills) * ease(self.inside(own, ground) / SIDES);
        ABOVE + front + (back - front) * ease((behind - top) / BACK)
    }

    /// How far a spot is from the sides of the mountain besides its front, as if its corners were round.
    fn inside(&self, own: Spot, [low, high]: [Spot; 2]) -> f64 {
        let k = usize::from(self.into[1] != 0.0);
        let aside = (own[1 - k] - low[1 - k]).min(high[1 - k] - own[1 - k]);
        let back = if self.into[k] < 0.0 {
            own[k] - low[k]
        } else {
            high[k] - own[k]
        };
        if aside < ROUND && back < ROUND {
            ROUND - (ROUND - aside).hypot(ROUND - back)
        } else {
            aside.min(back)
        }
    }

    /// What it is made of: the sandstone of its front, where nobody climbs, and sand on top of that.
    pub(crate) fn kind(&self, own: Spot) -> Kind {
        let (behind, ridge) = (self.behind(own), self.ridge(own));
        if behind > 0.0 && ridge > 2.0 && behind < ridge * f64::from(LEAN) + UNDER {
            Kind::Cliff
        } else {
            Kind::Desert
        }
    }
}
