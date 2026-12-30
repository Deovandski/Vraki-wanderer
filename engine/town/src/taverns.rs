//! Taverns, bars, places to sleep and guilds with a sign: each has a picture of its name over its door, and its guests
//! before it.
//!
//! What each of them is, is the World Lore's (City.md and Kingdoms.md). It has no word on how they look: the signs and
//! what stands before the doors are this engine's own.

use crate::geometry::V2;
use crate::ground::Kind;
use crate::people::{LOOKS, Person};
use crate::raise::Raising;
use crate::sights::{Sight, beside};
use crate::signs::Words;
use crate::thing::{Furniture, Roof, SourceId, Stand, Thing};

/// Somebody who is only there at some hours, from one to another. The second is smaller where that is after midnight.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Regular {
    /// Who, and where.
    pub(crate) who: Person,
    hours: [f32; 2],
}

impl Regular {
    /// Is it there at this hour?
    pub(crate) fn there(&self, hour: f32) -> bool {
        let [from, to] = self.hours;
        if from < to {
            (from..to).contains(&hour)
        } else {
            hour >= from || hour < to
        }
    }
}

/// Their names, in the order of their signs.
pub(crate) const NAMES: [Words; 14] = [
    Words::BrokenKnuckle,
    Words::BlackBathtub,
    Words::WoodPeoplePicker,
    Words::FallingRock,
    Words::DeadWozen,
    Words::Miirin,
    Words::ShavedBagarisa,
    Words::BiggestCatch,
    Words::CorkscrewAndShovel,
    Words::DrunkStep,
    Words::OldBert,
    Words::SleepyJona,
    Words::Payupfront,
    Words::HalfCruros,
];

/// What stands before a door.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Yard {
    /// Tables with mugs, and barrels.
    Tables,
    /// "Famous tavern where people who just came from underground go to get lit up": beside one of the rocks.
    Rock,
    /// "Only certain ranks get in": two who look at everybody who comes, and the tub.
    Bathtub,
    /// "A tea-girly place turned into dinner."
    Tea,
    /// The catch, on a frame.
    Fish,
    /// "Such an old bar", at the foot of "the massive stairs".
    Steps,
    /// "A famous guild for crafting the most comfortable beds in the kingdoms."
    Beds,
    /// "You pay at the front and drink whatever you want."
    Till,
    /// The guild of the Cruros who left their land, with "private rides by boat".
    Boat,
}

/// One of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Tavern {
    /// Its picture's number.
    sign: u8,
    floors: u8,
    yard: Yard,
    hours: [u8; 2],
}

/// From before lunch until long after midnight. The World Lore only has hours for one of them.
const LATE: [u8; 2] = [11, 2];

/// Which one it is, by the Atlas's own id for it without its town's name.
pub(crate) fn of(id: &str) -> Option<Tavern> {
    let (sign, floors, yard, hours) = match id {
        "broken-knuckle" => (0, 2, Yard::Tables, LATE),
        "the-black-bathtub" => (1, 3, Yard::Bathtub, LATE),
        "the-wood-people-picker" => (2, 2, Yard::Tables, LATE),
        "falling-rock-tavern" => (3, 2, Yard::Rock, LATE),
        "the-dead-wozen" => (4, 2, Yard::Tables, LATE),
        "miirins-cookery" => (5, 2, Yard::Tea, [9, 23]),
        "shaved-bagarisa" => (6, 2, Yard::Tables, LATE),
        "the-biggest-catch" => (7, 3, Yard::Fish, LATE),
        "the-corkscrew-and-shovel" => (8, 3, Yard::Tables, LATE),
        "drunk-step-bar" => (9, 2, Yard::Steps, LATE),
        // "They only open for dinner."
        "old-berts-bar" => (10, 1, Yard::Tables, [17, 23]),
        "sleepy-jona" => (11, 2, Yard::Beds, [8, 19]),
        "randys-payupfront" => (12, 1, Yard::Till, LATE),
        "half-cruros" => (13, 2, Yard::Boat, [8, 20]),
        _ => return None,
    };
    Some(Tavern {
        sign,
        floors,
        yard,
        hours,
    })
}

/// What stands where: across the yard and into it, and its size.
type Piece = (Stand, f32, f32, [f32; 3]);

const TABLE: [f32; 3] = [2.6, 0.9, 0.95];
const BARREL: [f32; 3] = [0.8, 0.8, 1.05];

const fn sight(s: Sight, u: f32, v: f32, size: [f32; 3]) -> Piece {
    (Stand::Sight(s), u, v, size)
}
const fn piece(f: Furniture, u: f32, v: f32, size: [f32; 3]) -> Piece {
    (Stand::Furniture(f), u, v, size)
}

const LEFT: Piece = sight(Sight::Tasting, 5.4, -3.6, TABLE);
const RIGHT: Piece = sight(Sight::Tasting, -5.4, -3.6, TABLE);
const BARRELS: [Piece; 2] = [
    piece(Furniture::Barrel, 6.6, 0.1, BARREL),
    piece(Furniture::Barrel, 5.7, 0.1, BARREL),
];

/// Who stands where, and what they look at.
type Stander = (V2, V2);

const AT_LEFT: [Stander; 3] = [
    ([4.6, -4.8], [5.0, -3.6]),
    ([6.2, -4.7], [5.8, -3.6]),
    ([5.4, -2.4], [5.4, -3.6]),
];
const AT_RIGHT: [Stander; 3] = [
    ([-5.0, -4.8], [-5.2, -3.6]),
    ([-6.5, -2.5], [-5.6, -3.6]),
    ([-4.4, -2.4], [-5.0, -3.6]),
];

impl Yard {
    fn pieces(self) -> Vec<Piece> {
        let more: &[Piece] = match self {
            Yard::Tables => &[LEFT, RIGHT, BARRELS[0], BARRELS[1]],
            Yard::Rock => &[
                RIGHT,
                sight(Sight::Boulder, 5.8, -4.0, [3.6, 3.2, 2.9]),
                BARRELS[0],
                BARRELS[1],
            ],
            Yard::Bathtub => &[sight(Sight::BlackTub, 5.4, -4.4, [3.6, 2.0, 0.85]), RIGHT],
            Yard::Tea => &[
                sight(Sight::TeaTable, 4.4, -2.6, [1.3, 1.3, 0.9]),
                sight(Sight::TeaTable, 6.6, -4.6, [1.3, 1.3, 0.9]),
                sight(Sight::TeaTable, -5.4, -3.4, [1.3, 1.3, 0.9]),
            ],
            Yard::Fish => &[sight(Sight::GreatFish, 5.6, -2.8, [6.4, 0.5, 3.9]), RIGHT],
            Yard::Steps => &[
                LEFT,
                RIGHT,
                BARRELS[0],
                BARRELS[1],
                piece(Furniture::Barrel, -6.6, 0.1, BARREL),
            ],
            Yard::Beds => &[
                piece(Furniture::Bed, 4.0, -3.0, [1.2, 2.1, 0.6]),
                piece(Furniture::Bed, 6.2, -3.0, [1.2, 2.1, 0.6]),
                piece(Furniture::Bed, -4.6, -3.0, [1.7, 2.1, 0.6]),
            ],
            Yard::Till => &[
                piece(Furniture::Counter, 3.4, -5.6, [2.4, 0.7, 1.05]),
                RIGHT,
                BARRELS[0],
                BARRELS[1],
            ],
            Yard::Boat => &[
                sight(Sight::Rowboat, 5.6, -3.6, [1.9, 5.0, 0.9]),
                sight(Sight::Notices, -4.8, -1.2, [2.6, 0.3, 2.2]),
            ],
        };
        more.to_vec()
    }

    fn people(self) -> Vec<Stander> {
        match self {
            Yard::Tables | Yard::Steps => [AT_LEFT, AT_RIGHT].concat(),
            Yard::Rock => {
                let mut all = vec![([3.4, -5.0], [5.8, -4.0]), ([5.4, -6.5], [5.8, -4.0])];
                all.extend(AT_RIGHT);
                all
            }
            Yard::Bathtub => {
                let mut all = vec![([1.7, -0.2], [1.7, -9.0]), ([-1.7, -0.2], [-1.7, -9.0])];
                all.extend(AT_RIGHT);
                all
            }
            Yard::Tea => vec![
                ([4.4, -3.9], [4.4, -2.6]),
                ([5.6, -2.0], [4.4, -2.6]),
                ([6.6, -5.9], [6.6, -4.6]),
                ([-5.4, -4.7], [-5.4, -3.4]),
                ([-6.6, -2.9], [-5.4, -3.4]),
            ],
            Yard::Fish => {
                let mut all = vec![([4.0, -4.6], [4.6, -2.8]), ([7.4, -4.4], [6.6, -2.8])];
                all.extend(AT_RIGHT);
                all
            }
            Yard::Beds => vec![([5.1, -4.9], [5.6, -3.0]), ([-3.0, -3.4], [-4.6, -3.0])],
            Yard::Till => {
                // One takes the money, and two wait.
                let mut all = vec![
                    ([3.4, -4.7], [3.4, -9.0]),
                    ([3.2, -6.8], [3.4, -5.0]),
                    ([3.6, -8.2], [3.4, -5.0]),
                ];
                all.extend(AT_RIGHT);
                all
            }
            Yard::Boat => vec![([3.6, -4.4], [5.6, -3.6]), ([-4.8, -2.8], [-4.8, -1.2])],
        }
    }
}

impl Raising<'_> {
    /// Raises it. Answers with where one stands to see all of it, and with its house.
    pub(crate) fn tavern(
        &mut self,
        tavern: Tavern,
        at: V2,
        source: SourceId,
        roof: Roof,
    ) -> (V2, V2) {
        let (at, r) = self.meadow(at, [14.0, 12.5, 11.0, 9.5]);
        let part = r / 14.0;
        let turn = self.facing(at).0;
        let spot = |u: f32, v: f32| beside(at, turn, u * part, v * part);
        let yard = [(-9.0, -8.6), (9.0, -8.6), (9.0, 10.0), (-9.0, 10.0)];
        let yard = yard.map(|(u, v)| spot(u, v));
        self.lay_area(source, &yard, Kind::Paving, &|k| !k.wet());
        // The house first: whoever arrives looks at it.
        // It is never so shallow that no bed fits upstairs.
        let size = [16.0 * part, (10.0 * part).max(9.4)];
        let house = beside(at, turn, 0.0, part + size[1] / 2.0);
        self.works_house(house, turn, size, tavern.floors, roof, source);
        let sign = Sight::TavernSign { n: tavern.sign };
        self.sight(sign, spot(-3.0, -5.6), [2.0, 0.3, 4.3], turn, source);
        let says = NAMES[usize::from(tavern.sign)];
        let [wide, deep, _] = says.board();
        // Between the windows of two floors, or before the edge of a low roof, and never wider than the house.
        let (most, top, out) = if tavern.floors > 1 {
            (1.0, 3.62, 0.1)
        } else {
            (0.9, 3.4, 0.9)
        };
        let less = (size[0] * 0.96 / wide).min(most);
        let front = beside(house, turn, 0.0, -size[1] / 2.0 - out);
        let board = [wide * less, deep, top];
        self.sight(Sight::Board { says }, front, board, turn, source);
        for (stand, u, v, [w, d, high]) in tavern.yard.pieces() {
            let [x, z] = spot(u, v);
            // Smaller where there is less room, but not so small that nobody could use it.
            let size = part.max(0.85);
            self.things.push(Thing {
                stand,
                x,
                z,
                w: w * size,
                d: d * size,
                turn,
                high,
                source,
                lot: None,
            });
        }
        let people = tavern.yard.people();
        let first = self.dice("tavern").roll();
        for (n, (at, to)) in people.iter().enumerate() {
            let (at, to) = (spot(at[0], at[1]), spot(to[0], to[1]));
            let way = [to[0] - at[0], to[1] - at[1]];
            let far = way[0].hypot(way[1]).max(1e-3);
            // No two of them look alike.
            let look = (first + n as f32 / people.len() as f32) % 1.0;
            self.regulars.push(Regular {
                who: Person {
                    at,
                    way: way.map(|v| v / far),
                    look: (look * f32::from(LOOKS)) as u8,
                    step: false,
                    stays: true,
                },
                hours: tavern.hours.map(f32::from),
            });
        }
        (spot(1.0, -16.0), house)
    }

    /// "One of the biggest Lishies huts ever seen", where "people basically keep the fire going out of tradition" (the
    /// World Lore, City.md). It is open all around, because the fire "used to be a massive beacon", so one walks in.
    pub(crate) fn central_hut(&mut self, at: V2, source: SourceId) -> (V2, V2) {
        let (at, r) = self.meadow(at, [20.0, 17.0, 14.0, 12.0]);
        let part = r / 20.0;
        let turn = self.facing(at).0;
        let spot = |u: f32, v: f32| beside(at, turn, u * part, v * part);
        let (wide, high) = (24.0 * part, 15.0 * part);
        self.sight(Sight::CentralHut, at, [wide, wide, high], turn, source);
        let fire = [4.4 * part, 4.4 * part, 2.4];
        self.sight(Sight::Campfire, at, fire, turn, source);
        // The wood for it.
        for (u, v) in [(-7.6, 2.0), (-7.0, 4.4)] {
            let pile = [2.6, 1.6, 1.1];
            self.sight(Sight::Timber, spot(u, v), pile, turn, source);
        }
        // "The leader basically is whoever feels like keeping up the fire", at every hour.
        let first = self.dice("hut").roll();
        let around = [0.5_f32, 1.4, 2.6, 3.9, 5.0];
        for (n, a) in around.into_iter().enumerate() {
            let (s, c) = a.sin_cos();
            let who = Person {
                at: spot(c * 4.6, s * 4.6),
                way: {
                    let (from, to) = (spot(c, s), spot(0.0, 0.0));
                    [(to[0] - from[0]) / part, (to[1] - from[1]) / part]
                },
                look: ((first + n as f32 / 5.0) % 1.0 * f32::from(LOOKS)) as u8,
                step: false,
                stays: true,
            };
            let hours = if n < 2 { [0.0, 24.0] } else { [9.0, 23.0] };
            self.regulars.push(Regular { who, hours });
        }
        (spot(0.0, -27.0), at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_regular_can_stay_past_midnight() {
        let who = Person {
            at: [0.0; 2],
            way: [0.0, 1.0],
            look: 0,
            step: false,
            stays: true,
        };
        let late = Regular {
            who,
            hours: [11.0, 2.0],
        };
        assert!(late.there(12.0) && late.there(23.9) && late.there(1.0));
        assert!(!late.there(3.0) && !late.there(10.9));
        let dinner = Regular {
            who,
            hours: [17.0, 23.0],
        };
        assert!(dinner.there(18.0) && !dinner.there(12.0) && !dinner.there(23.5));
    }
}
