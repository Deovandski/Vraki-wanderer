//! Endlessfog: its Bruntos, their house, and the Lonllows they taught people to plant.
//!
//! "Mostly Bruntos with humans coordinating with them" (the World Lore, City.md). What they look like is in Beasts.md.
//! How many there are and where each one goes is this engine's own rule, as with the people and the other animals.

use crate::animals::{Animal, Beast, Herd};
use crate::geometry::{V2, gap};
use crate::ground::Kind;
use crate::people;
use crate::raise::{BODY, Raising, Town};
use crate::sights::{Sight, beside};
use crate::thing::{Building, Roof, SourceId, Sprite, Stand, Thing};

/// The only town they live in.
const HOME: &str = "endlessfog";
/// How many metres of street there are for each Brunto that is out alone.
const APART: f32 = 13.0;
/// How many of the people have bonded with one, and how far beside them it walks.
const BONDED: f32 = 0.6;
const BESIDE: f32 = 0.95;
/// "It is 20 meters tall and made out of wood" (City.md).
const STATUE: f32 = 20.0;
/// How far apart Lonllows are planted: from row to row, and in a row.
const ROWS: V2 = [3.6, 2.7];
/// How far from a guild's door the first one stands.
const DOOR: f32 = 9.0;

/// Does this town have Bruntos and Lonllows?
pub(crate) fn home(town: &str) -> bool {
    town == HOME
}

/// How high a Lonllow grows, from its picture in the World Lore.
pub(crate) const LONLLOW: V2 = [2.3, 2.9];

impl Town {
    /// The Bruntos in the streets: some beside a person they have bonded with, the others on their own.
    pub(crate) fn bruntos(&self, from: V2, far: f32, seconds: f64, awake: f32) -> Vec<Beast> {
        if !home(&self.id) {
            return vec![];
        }
        let mut found = vec![];
        for p in self
            .paths
            .iter()
            .filter(|p| people::near(&p.line, from, far))
        {
            let bonded = (0..p.count(p.apart)).filter_map(|n| {
                let friend = p.family.numbered([n, 3, 0]).chance(BONDED);
                let w = p.walker(n, people::PERSON, seconds, awake)?;
                // On the inner side of the street, so that no wall comes between the two.
                let side = if w.side > 0.0 { -BESIDE } else { BESIDE };
                let at = [w.at[0] - w.way[1] * side, w.at[1] + w.way[0] * side];
                friend.then_some((n, people::Walker { at, ..w }))
            });
            let alone = (0..p.count(APART)).filter_map(|n| {
                let w = p.walker(n, people::BRUNTO, seconds, awake)?;
                Some((n + 1, w))
            });
            for (n, w) in bonded.chain(alone) {
                let free = self.ground.at(w.at[0], w.at[1]).walkable();
                if gap(w.at, from) < far && free && self.solids.clear(w.at, BODY) {
                    found.push(Beast {
                        animal: Animal::Brunto { male: n % 2 == 0 },
                        at: w.at,
                        high: 0.0,
                        way: w.way,
                        step: Some((w.gone / 1.1).fract()),
                    });
                }
            }
        }
        found
    }
}

impl Raising<'_> {
    /// "A house where unbounded Bruntos have all to themselves", and beside it the statue of the one "who taught us to
    /// plant Lonllows and hide from Lishies" (City.md).
    pub(crate) fn house_of_bruntos(&mut self, at: V2, source: SourceId, roof: Roof) -> V2 {
        let (at, r) = self.meadow(at, [23.0, 20.0, 17.0, 14.0]);
        let size = r / 23.0;
        let turn = self.facing(at).0;
        let spot = |u: f32, v: f32| beside(at, turn, u * size, v * size);
        let part = std::f32::consts::TAU / 16.0;
        let garden: Vec<V2> = (0..16u8)
            .map(|k| (f32::from(k) * part).sin_cos())
            .map(|(s, c)| [at[0] + c * r, at[1] + s * r])
            .collect();
        self.lay_area(source, &garden, Kind::Grass, &|k| !k.wet());
        // The way in, from the street to the door.
        let way = [spot(-4.0, -24.0), spot(-4.0, 6.0)];
        self.lay_line(source, &way, 1.8, Kind::Lane, &|k| !k.wet());
        // The statue first: whoever arrives looks at it.
        let wide = 10.6;
        self.sight(
            Sight::GreatBrunto,
            spot(9.5, -3.0),
            [wide, wide, STATUE],
            turn,
            source,
        );
        let mut dice = self.dice("house-of-bruntos");
        let house = Stand::Building(Building {
            roof,
            wall: self.wall(&mut dice),
            door: 0,
            floors: 2,
            stilts: false,
        });
        let m = spot(-4.0, 11.5);
        self.things.push(Thing {
            stand: house,
            x: m[0],
            z: m[1],
            w: 20.0 * size,
            d: 10.0 * size,
            turn,
            high: 6.0,
            source,
            lot: None,
        });
        for (u, v) in [
            (16.5, 5.0),
            (15.0, 9.5),
            (11.5, 13.0),
            (17.5, -5.0),
            (-17.0, 3.0),
        ] {
            self.lonllow(spot(u, v), source);
        }
        for (u, n) in [(-12.0, 7), (-1.4, 3)] {
            self.herds.push(Herd {
                animal: Animal::Brunto { male: true },
                at: spot(u, -7.0),
                r: if n > 4 { 6.5 } else { 3.4 } * size,
                count: n,
                family: self.dice(&format!("bruntos/{n}")),
            });
        }
        spot(-4.0, -21.0)
    }

    /// The field of a guild "responsible to coordinate harvest during a specific month of the year" (City.md).
    pub(crate) fn lonllows(&mut self, door: V2, source: SourceId) {
        let sizes = [17.0, 14.0, 11.0, 8.0];
        // Beside the hall, so that one sees both from its street.
        let next = (self.things.last()).map_or(door, |t| {
            beside([t.x, t.z], t.turn, t.w / 2.0 + sizes[0], 0.0)
        });
        if sizes.iter().all(|r| self.room_for(next, *r).is_none()) {
            return;
        }
        let (at, r) = self.meadow(next, sizes);
        let turn = self.facing(at).0;
        // As large a square as there is room for.
        let half = r * std::f32::consts::FRAC_1_SQRT_2;
        let field = [(-half, -half), (half, -half), (half, half), (-half, half)];
        let field = field.map(|(u, v)| beside(at, turn, u, v));
        self.lay_area(source, &field, Kind::Field, &|k| !k.wet());
        let [across, along] = ROWS.map(|apart| ((half - 1.0) / apart) as i8);
        for i in -across..=across {
            for j in -along..=along {
                let [u, v] = [f32::from(i) * ROWS[0], f32::from(j) * ROWS[1]];
                let m = beside(at, turn, u, v);
                // None in front of the door.
                if gap(m, door) > DOOR {
                    self.lonllow(m, source);
                }
            }
        }
    }

    fn lonllow(&mut self, at: V2, source: SourceId) {
        let mut dice = self.dice(&format!("lonllow/{:.0}/{:.0}", at[0], at[1]));
        let high = dice.between(LONLLOW[0], LONLLOW[1]);
        self.things.push(Thing {
            stand: Stand::Sprite(Sprite::Lonllow),
            x: at[0],
            z: at[1],
            w: high,
            d: 0.0,
            turn: 0.0,
            high,
            source,
            lot: None,
        });
    }
}
