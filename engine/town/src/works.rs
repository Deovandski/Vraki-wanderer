//! Two houses with a trade of their own: Waterfall's Finger Cake Factory, and Tolerideme's 300kg Club.
//!
//! The World Lore says what they are, and not how they look. Their size, the cogs, the trays and the scale are this
//! engine's own.

use crate::folk::Build;
use crate::geometry::V2;
use crate::ground::Kind;
use crate::people::{LOOKS, Person};
use crate::raise::Raising;
use crate::sights::{Sight, beside};
use crate::signs::Words;
use crate::thing::{Building, Roof, SourceId, Stand, Thing};

/// How far a cog reaches from its middle for every tooth it has, so that any two of them fit.
const TOOTH: f32 = 0.165;

/// How wide a cog with so many teeth is.
fn cog_wide(teeth: u8) -> f32 {
    2.0 * TOOTH * f32::from(teeth)
}

impl Raising<'_> {
    pub(crate) fn works_house(
        &mut self,
        at: V2,
        turn: f32,
        size: V2,
        floors: u8,
        roof: Roof,
        from: SourceId,
    ) {
        let mut dice = self.dice("works");
        let wall = self.wall(&mut dice);
        self.things.push(Thing {
            stand: Stand::Building(Building {
                roof,
                wall,
                door: 0,
                floors,
                stilts: false,
                lamp: self.door_lamps(),
                gothic: None,
            }),
            x: at[0],
            z: at[1],
            w: size[0],
            d: size[1],
            turn,
            high: f32::from(floors) * 3.0,
            source: from,
            lot: None,
        });
    }

    /// The name of a house over its door: between the windows of two floors, or before the edge of a low roof, and never
    /// wider than the house.
    pub(crate) fn name_over(
        &mut self,
        says: Words,
        house: V2,
        turn: f32,
        size: V2,
        floors: u8,
        source: SourceId,
    ) {
        let [wide, deep, _] = says.board();
        let (most, top, out) = if floors > 1 {
            (1.0, 3.62, 0.1)
        } else {
            (0.9, 3.4, 0.9)
        };
        let less = (size[0] * 0.96 / wide).min(most);
        let front = beside(house, turn, 0.0, -size[1] / 2.0 - out);
        let board = [wide * less, deep, top];
        self.sight(Sight::Board { says }, front, board, turn, source);
    }

    /// Somebody who stands there by day.
    pub(crate) fn stands_by(&mut self, at: V2, to: V2, look: f32) {
        let way = [to[0] - at[0], to[1] - at[1]];
        let far = way[0].hypot(way[1]).max(1e-3);
        self.visitors.push(Person {
            at,
            way: way.map(|v| v / far),
            look: (look * f32::from(LOOKS)) as u8,
            step: false,
            stays: true,
            build: Build::default(),
        });
    }

    /// "A large factory that makes all kinds of Finger Cakes" (the World Lore, City.md). "After someone lost a finger on
    /// the cogs, they realized a cool cake possibility": so the cogs turn where everybody sees them.
    pub(crate) fn cake_factory(&mut self, at: V2, source: SourceId, roof: Roof) -> V2 {
        let (at, r) = self.meadow(at, [27.0, 24.0, 21.0, 18.0]);
        let size = r / 27.0;
        let turn = self.facing(at).0;
        let spot = |u: f32, v: f32| beside(at, turn, u * size, v * size);
        let (wide, deep) = (39.0 * size, 14.0 * size);
        let yard = [(-20.0, -14.0), (20.0, -14.0), (20.0, 14.0), (-20.0, 14.0)];
        let yard = yard.map(|(u, v)| spot(u, v));
        self.lay_area(source, &yard, Kind::Paving, &|k| !k.wet());
        // The house first: whoever arrives looks at it.
        let house = spot(0.0, 4.0);
        self.works_house(house, turn, [wide, deep], 3, roof, source);
        self.name_over(Words::CakeFactory, house, turn, [wide, deep], 3, source);
        // From here on in metres before its front, whatever its size.
        let front = |u: f32, out: f32| beside(house, turn, u, -deep / 2.0 - out);
        self.sight(
            Sight::CakeSign,
            front(0.0, 0.2),
            [3.6, 0.3, 7.4],
            turn,
            source,
        );
        // Three cogs in a row, each with its teeth in those of the next one.
        let mut u = wide * 0.2;
        let (mut before, middle) = (0.0, 5.2);
        for teeth in [10u8, 18, 12] {
            let r = cog_wide(teeth) / 2.0;
            if before > 0.0 {
                u += (before + r) * 0.93;
            }
            before = r;
            let cog = [2.0 * r, 0.4, middle + r];
            self.sight(Sight::Cog { teeth }, front(u, 0.45), cog, turn, source);
        }
        for side in [-0.32, 0.32] {
            let m = beside(house, turn, side * wide, deep / 2.0 + 1.7);
            self.sight(Sight::Smokestack, m, [2.8, 2.8, 23.0], turn, source);
        }
        // What it makes, for whoever comes by, and what it makes that from.
        let table = front(-wide * 0.26, 4.2);
        self.sight(Sight::Cakes, table, [5.6, 1.3, 1.3], turn, source);
        for (u, out) in [(-0.44, 1.6), (-0.37, 1.5)] {
            let m = front(wide * u, out);
            self.sight(Sight::Sacks, m, [2.3, 1.7, 1.3], turn, source);
        }
        let mut dice = self.dice("cake-factory");
        for (u, out, to) in [
            (-0.24, 3.0, 9.0),
            (-0.29, 5.9, 4.2),
            (-0.23, 6.1, 4.2),
            (-0.17, 5.6, 4.2),
        ] {
            let look = dice.roll();
            self.stands_by(front(wide * u, out), front(wide * u, to), look);
        }
        front(0.0, 1.5)
    }

    /// "Only Toleridieme citizens who weigh more than 300kg can enter the club" (the World Lore, City.md). So a scale
    /// stands before its door.
    pub(crate) fn heavy_club(&mut self, at: V2, source: SourceId, roof: Roof) -> V2 {
        const WIDE: f32 = 24.0;
        const DEEP: f32 = 13.0;
        let (at, r) = self.meadow(at, [19.0, 17.0, 15.0, 13.0]);
        let size = (r / 17.0).min(1.0);
        let turn = self.facing(at).0;
        let deep = DEEP * size;
        let yard = [(-12.0, -14.0), (12.0, -14.0), (12.0, 8.0), (-12.0, 8.0)];
        let yard = yard.map(|(u, v)| beside(at, turn, u * size, v * size));
        self.lay_area(source, &yard, Kind::Paving, &|k| !k.wet());
        let house = beside(at, turn, 0.0, 2.5 * size);
        self.works_house(house, turn, [WIDE * size, deep], 2, roof, source);
        self.name_over(
            Words::HeavyClub,
            house,
            turn,
            [WIDE * size, deep],
            2,
            source,
        );
        let front = |u: f32, out: f32| beside(house, turn, u, -deep / 2.0 - out);
        for side in [-1.0, 1.0] {
            let m = front(side * 3.6, 1.6);
            self.sight(Sight::Weight, m, [1.9, 1.3, 2.1], turn, source);
        }
        let scale = front(6.6, 4.6);
        let plate = [2.6, 2.6, 0.14];
        self.sight(Sight::ScalePlate, scale, plate, turn, source);
        let dial = [2.4, 0.5, 4.6];
        self.sight(Sight::ScaleDial, front(6.6, 3.0), dial, turn, source);
        let first = self.dice("heavy-club").roll();
        // One is on it, and is not heavy enough. The next one waits.
        for (n, u, out, to) in [
            (0.0, 6.6, 4.4, 3.0),
            (1.0, 8.4, 6.6, 3.0),
            (2.0, 2.6, 3.4, 6.0),
        ] {
            // No two of them look alike.
            let look = (first + n / 3.0) % 1.0;
            self.stands_by(front(u, out), front(6.6, to), look);
        }
        front(0.0, 1.5)
    }
}
