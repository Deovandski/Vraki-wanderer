//! Forway's guards. "Their shiny armor and respectable funding from Forway make them rather visible and somewhat slow, but
//! they always travel in groups" (the World Lore, City.md). How many groups there are and where they go is this engine's.

use crate::geometry::{V2, gap};
use crate::people::{LOOKS, Person, near};
use crate::raise::{BODY, Town};

/// Their look: it comes after those that everybody else has.
pub const GUARD: u8 = LOOKS;
/// Where they are.
const HOME: &str = "forway";
/// How many metres of a wide street there are for each group.
const APART: f32 = 260.0;
/// Which dice a group throws.
const GROUP: i64 = 5;
/// Where everybody in a group walks: so far behind its first, and so far to the side.
const PLACES: [V2; 4] = [[0.0, 0.0], [1.0, 0.95], [1.3, -0.9], [2.5, 0.1]];
/// "Somewhat slow": how much of anybody else's pace is theirs.
const SLOW: f64 = 0.75;
/// How long a step is.
const STRIDE: f32 = 0.7;

impl Town {
    /// Those within `far` metres of a spot, `seconds` after the visit began. They are on duty at every hour.
    pub(crate) fn guards(&self, from: V2, far: f32, seconds: f64) -> Vec<Person> {
        let posts = self.posts.iter().filter(|p| gap(p.at, from) < far);
        let mut found: Vec<Person> = posts.copied().collect();
        if self.id != HOME {
            return found;
        }
        let streets = self.paths.iter().filter(|p| p.carts);
        for p in streets.filter(|p| near(&p.line, from, far)) {
            let groups =
                (0..p.count(APART)).filter_map(|n| p.walker(n, GROUP, seconds * SLOW, 1.0));
            for w in groups {
                // In the middle of the street, between the wagons that come and those that go.
                for [back, side] in PLACES.map(|[back, side]| [back, side - w.side]) {
                    let at = [
                        w.at[0] - w.way[0] * back - w.way[1] * side,
                        w.at[1] - w.way[1] * back + w.way[0] * side,
                    ];
                    let free = self.ground.at(at[0], at[1]).walkable();
                    if gap(at, from) < far && free && self.solids.clear(at, BODY) {
                        found.push(Person {
                            at,
                            way: w.way,
                            look: GUARD,
                            step: ((w.gone + back) / STRIDE) as i64 % 2 == 0,
                            stays: false,
                        });
                    }
                }
            }
        }
        found
    }
}
