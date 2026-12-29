//! Animals that walk beside people: Endlessfog's Bruntos and Sundeath's Saynas.
//!
//! Where they live and what they are to people is the World Lore's (City.md, Beasts.md and Fauna.md). How many there are
//! and where each one goes is this engine's own rule, as with the people and the other animals.

use crate::animals::{Animal, Beast};
use crate::geometry::{V2, gap};
use crate::people;
use crate::raise::{BODY, Raising, Town};
use crate::sights::{Sight, beside};
use crate::thing::SourceId;

/// How the animals of one kind go about in the only town that they live in.
struct Company {
    home: &'static str,
    /// Which animal it is, for a male and for a female.
    animal: fn(bool) -> Animal,
    /// How many metres of street there are for each that is out alone.
    apart: f32,
    /// How many of the people have one with them, and how far beside them it walks.
    bonded: f32,
    beside: f32,
    /// How long its step is, in metres.
    stride: f32,
}

const COMPANIES: [Company; 2] = [
    Company {
        home: "endlessfog",
        animal: |male| Animal::Brunto { male },
        apart: 13.0,
        bonded: 0.6,
        beside: 0.95,
        stride: 1.1,
    },
    // "A highly sought-after companion for adventurers and traders alike", "worshiped in some sense by the Sundeath
    // citizens" (Fauna.md).
    Company {
        home: "sundeath",
        animal: |male| Animal::Sayna { male },
        apart: 26.0,
        bonded: 0.4,
        beside: 0.6,
        stride: 0.34,
    },
];

impl Town {
    /// Those in the streets: some beside a person they have bonded with, the others on their own.
    pub(crate) fn companions(&self, from: V2, far: f32, seconds: f64, awake: f32) -> Vec<Beast> {
        let Some(company) = COMPANIES.iter().find(|c| c.home == self.id) else {
            return vec![];
        };
        let mut found = vec![];
        for p in self
            .paths
            .iter()
            .filter(|p| people::near(&p.line, from, far))
        {
            let bonded = (0..p.count(p.apart)).filter_map(|n| {
                let friend = p.family.numbered([n, 3, 0]).chance(company.bonded);
                let w = p.walker(n, people::PERSON, seconds, awake)?;
                // On the inner side of the street, so that no wall comes between the two.
                let side = if w.side > 0.0 { -1.0 } else { 1.0 } * company.beside;
                let at = [w.at[0] - w.way[1] * side, w.at[1] + w.way[0] * side];
                friend.then_some((n, people::Walker { at, ..w }))
            });
            let alone = (0..p.count(company.apart)).filter_map(|n| {
                let w = p.walker(n, people::ALONE, seconds, awake)?;
                Some((n + 1, w))
            });
            for (n, w) in bonded.chain(alone) {
                let free = self.ground.at(w.at[0], w.at[1]).walkable();
                if gap(w.at, from) < far && free && self.solids.clear(w.at, BODY) {
                    found.push(Beast {
                        animal: (company.animal)(n % 2 == 0),
                        at: w.at,
                        high: 0.0,
                        way: w.way,
                        step: Some((w.gone / company.stride).fract()),
                    });
                }
            }
        }
        found
    }
}

impl Raising<'_> {
    /// "Its mud protectors are Saynas: mud figures with Fost stone eyes" (City.md, the Fost Eye Inn). They stand to both
    /// sides of the door of the house that was built last.
    pub(crate) fn mud_protectors(&mut self, source: SourceId) {
        /// How far they are from the middle of the door, and how large.
        const ASIDE: f32 = 2.5;
        const SIZE: [f32; 3] = [1.3, 2.2, 3.0];
        let Some(house) = self.things.iter().rfind(|t| t.source == source) else {
            return;
        };
        let (at, turn) = ([house.x, house.z], house.turn);
        let before = -house.d / 2.0 - SIZE[1] / 2.0 - 0.3;
        for side in [-1.0, 1.0] {
            let m = beside(at, turn, side * ASIDE, before);
            if self.ground.at(m[0], m[1]).walkable() {
                self.sight(Sight::MudSayna, m, SIZE, turn, source);
                self.kept.push((m, 1.5));
            }
        }
    }
}
