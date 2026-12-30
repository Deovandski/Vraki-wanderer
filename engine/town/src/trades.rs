//! More houses with a trade of their own: Tolerideme's Alcohol School, its Alcohol District and its Redtree Processing
//! Center, Sweetlake's Black Gold Trading, Ganyrami's fishery, and two of Blood City's offices.
//!
//! The World Lore says what each of them does (City.md and Kingdoms.md). What stands in their yards is this engine's own.

use crate::geometry::V2;
use crate::ground::Kind;
use crate::raise::Raising;
use crate::sights::{Sight, beside};
use crate::signs::Words;
use crate::thing::{Roof, SourceId};
use std::f32::consts::{FRAC_PI_2, PI};

/// One of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Trade {
    /// "They teach workers about the safe handling of beer, test alcohol, provide input on taste".
    AlcoholSchool,
    /// "A large area where many small beer, ale & spirit crafting companies [...] compete for the popular vote".
    AlcoholDistrict,
    /// "The biggest place to buy Wood People-related paraphernalia".
    Redtree,
    /// "Growing to be one of the biggest trading companies." What Sweetlake sells is black honey.
    BlackGold,
    /// "An old place that somehow never got robbed."
    Fishery,
    /// "A building that investigates and prosecutes anyone involved in harming Nari worms".
    NariOffice,
    /// Where parts of animals are kept as fresh as can be.
    ColdStore,
}

/// The trade of a place, by the Atlas's own id for it without its town's name.
pub(crate) fn of(id: &str) -> Option<Trade> {
    Some(match id {
        "the-alcohol-school" => Trade::AlcoholSchool,
        "the-alcohol-district" => Trade::AlcoholDistrict,
        "redtree-processing-center" => Trade::Redtree,
        "black-gold-trading" => Trade::BlackGold,
        "bunas-fishery" => Trade::Fishery,
        "nari-extraction-coordination-office" => Trade::NariOffice,
        "animal-part-extraction-facility" => Trade::ColdStore,
        _ => return None,
    })
}

/// What stands in a yard: what it is, how far to the side and behind the middle, how large, and how it is turned.
type Piece = (Sight, f32, f32, [f32; 3], f32);
/// Who stands there by day, and what they look at.
type Visitor = (V2, V2);

const VAT: [f32; 3] = [3.4, 3.4, 4.2];
const STILL: [f32; 3] = [2.4, 2.4, 3.6];
const BARRELS: [f32; 3] = [3.0, 2.0, 2.0];
const TABLE: [f32; 3] = [4.6, 1.2, 1.0];
const LOGS: [f32; 3] = [3.2, 9.0, 1.9];
const JARS: [f32; 3] = [3.4, 2.2, 2.4];
const RACK: [f32; 3] = [6.4, 0.5, 2.6];

impl Raising<'_> {
    pub(crate) fn trade(&mut self, trade: Trade, at: V2, source: SourceId, roof: Roof) -> V2 {
        // Its name, the house, how far around it is free, where its door is, and what stands before it.
        let (says, house, room, door, yard, people): (Words, _, _, f32, &[Piece], &[Visitor]) =
            match trade {
                Trade::AlcoholDistrict => return self.breweries(at, source, roof).0,
                Trade::AlcoholSchool => (
                    Words::AlcoholSchool,
                    ([22.0, 10.0, 7.0], 2),
                    [19.0, 17.0, 15.0, 13.0],
                    0.6,
                    &[
                        (Sight::Still, -10.0, -3.0, STILL, 0.0),
                        (Sight::Still, -6.8, -3.4, STILL, 0.0),
                        (Sight::Tasting, 6.0, -5.2, TABLE, 0.0),
                        (Sight::Barrels, 11.0, -1.4, BARRELS, 0.0),
                    ],
                    // One teaches, and three taste.
                    &[
                        ([6.0, -3.6], [6.0, -9.0]),
                        ([4.4, -7.4], [4.8, -4.0]),
                        ([6.2, -7.6], [6.0, -4.0]),
                        ([7.9, -7.3], [7.4, -4.0]),
                        ([-8.2, -6.0], [-8.4, -3.0]),
                    ],
                ),
                Trade::Redtree => (
                    Words::Redtree,
                    ([28.0, 12.0, 9.0], 1),
                    [23.0, 21.0, 18.0, 15.0],
                    1.0,
                    &[
                        (Sight::RedTimber, -14.0, -4.4, LOGS, 0.0),
                        (Sight::RedTimber, -9.6, -4.4, LOGS, 0.0),
                        (Sight::RedTimber, 13.6, -4.4, LOGS, 0.0),
                        (Sight::RedPlanks, 7.0, -5.4, [3.6, 2.2, 1.4], 0.0),
                        (Sight::RedPlanks, 7.4, -9.4, [3.6, 2.2, 1.0], 0.2),
                    ],
                    &[
                        ([4.0, -6.0], [7.0, -5.4]),
                        ([10.0, -7.6], [7.4, -9.4]),
                        ([-6.6, -6.0], [-9.6, -5.0]),
                    ],
                ),
                Trade::BlackGold => (
                    Words::BlackGold,
                    ([26.0, 12.0, 8.0], 3),
                    [21.0, 19.0, 17.0, 14.0],
                    0.4,
                    &[
                        (Sight::Jars, -10.6, -2.6, JARS, 0.0),
                        (Sight::Jars, -6.4, -2.6, JARS, 0.0),
                        (Sight::Jars, -8.6, -6.2, JARS, 0.0),
                        (Sight::Barrels, 7.4, -2.6, BARRELS, 0.0),
                        (Sight::Jars, 11.4, -2.6, JARS, 0.0),
                    ],
                    &[
                        ([-5.4, -6.4], [-8.6, -6.2]),
                        ([5.0, -4.6], [7.4, -2.6]),
                        ([6.2, -6.0], [4.0, -4.4]),
                    ],
                ),
                Trade::Fishery => (
                    Words::Fishery,
                    ([24.0, 11.0, 7.0], 1),
                    [20.0, 18.0, 15.0, 13.0],
                    0.0,
                    &[
                        (Sight::FishRack, -8.6, -3.0, RACK, 0.0),
                        (Sight::FishRack, -8.6, -6.0, RACK, 0.0),
                        (Sight::FishRack, -8.6, -9.0, RACK, 0.0),
                        (Sight::Rowboat, 9.4, -6.4, [1.9, 5.0, 0.9], 0.6),
                        (Sight::Baskets, 6.0, -1.8, [2.6, 1.6, 0.9], 0.0),
                    ],
                    // Two who make sure that it stays that way.
                    &[
                        ([-2.2, 0.4], [-2.2, -20.0]),
                        ([2.2, 0.4], [2.2, -20.0]),
                        ([5.6, -4.0], [6.0, -1.8]),
                    ],
                ),
                Trade::NariOffice => (
                    Words::NariOffice,
                    ([20.0, 11.0, 6.0], 3),
                    [17.0, 15.0, 13.0, 11.0],
                    0.0,
                    &[
                        (Sight::Notices, -6.6, -4.4, [3.6, 0.4, 2.8], 0.0),
                        (Sight::Notices, 6.6, -4.4, [3.6, 0.4, 2.8], 0.0),
                    ],
                    &[([-5.8, -7.0], [-6.4, -4.4]), ([2.0, -1.6], [2.0, -12.0])],
                ),
                Trade::ColdStore => (
                    Words::ColdStore,
                    ([26.0, 12.0, 8.0], 1),
                    [21.0, 19.0, 17.0, 14.0],
                    0.4,
                    &[
                        (Sight::Ice, -10.4, -2.4, [3.0, 2.6, 2.8], 0.0),
                        (Sight::Ice, -6.6, -3.0, [2.6, 2.2, 2.2], 1.1),
                        (Sight::Ice, 10.2, -2.6, [3.0, 2.6, 2.6], 0.5),
                        (Sight::Barrels, 6.0, -2.2, BARRELS, 0.0),
                    ],
                    &[([-8.4, -6.0], [-8.4, -3.0]), ([4.0, -4.4], [6.0, -2.2])],
                ),
            };
        let (at, turn, size) = self.plant(at, source, roof, house, room, says);
        let spot = |u: f32, v: f32| beside(at, turn, u * size, v * size);
        for (sight, u, v, large, lean) in yard {
            self.sight(*sight, spot(*u, *v), *large, turn + lean, source);
        }
        let first = self.dice("trades").roll();
        for (n, (at, to)) in people.iter().enumerate() {
            // No two of them look alike.
            let look = (first + n as f32 / people.len() as f32) % 1.0;
            self.stands_by(spot(at[0], at[1]), spot(to[0], to[1]), look);
        }
        spot(0.0, door)
    }

    /// Four small breweries around a square, each with its vat and its own table. It says where one stands to see them, and
    /// what one looks at.
    pub(crate) fn breweries(&mut self, at: V2, source: SourceId, roof: Roof) -> (V2, V2) {
        const SIZE: V2 = [10.0, 8.0];
        let (at, r) = self.meadow(at, [27.0, 24.0, 21.0, 18.0]);
        let size = (r / 27.0).min(1.0);
        let turn = self.facing(at).0;
        let spot = |u: f32, v: f32| beside(at, turn, u * size, v * size);
        let square = [(-20.0, -19.0), (20.0, -19.0), (20.0, 19.0), (-20.0, 19.0)];
        let square = square.map(|(u, v)| spot(u, v));
        self.lay_area(source, &square, Kind::Paving, &|k| !k.wet());
        let first = self.dice("breweries").roll();
        for (n, (u, v, lean)) in [
            (-7.4, 14.0, 0.0),
            (7.4, 14.0, 0.0),
            (-15.6, 0.0, FRAC_PI_2),
            (15.6, 0.0, -FRAC_PI_2),
        ]
        .into_iter()
        .enumerate()
        {
            let (m, turn) = (spot(u, v), turn + lean);
            let house = SIZE.map(|s| s * size);
            self.works_house(m, turn, house, 2, roof, source);
            let own = |u: f32, out: f32| beside(m, turn, u * size, -house[1] / 2.0 - out * size);
            // The table to one side of the door, and the vat to the other.
            let table = own(-3.0, 3.4);
            self.sight(Sight::Tasting, table, [3.4, 1.1, 1.0], turn, source);
            let vat = VAT.map(|s| s * 0.72);
            self.sight(Sight::Vat, own(3.6, 1.7), vat, turn, source);
            let look = (first + n as f32 / 4.0) % 1.0;
            self.stands_by(own(-3.0, 1.9), own(-3.0, 9.0), look);
            if n % 2 == 0 {
                self.stands_by(own(-2.4, 5.2), table, (look + 0.4) % 1.0);
            }
        }
        for (u, v) in [(-13.0, 10.6), (13.0, 10.6)] {
            self.sight(Sight::Barrels, spot(u, v), BARRELS, turn + PI, source);
        }
        (spot(0.0, -20.0), spot(0.0, 8.0))
    }
}
