//! What Sanbi lives from: its dockyard, its Old Wharf, and the factories that dry its fish, press oil from that, and make
//! nari bombs.
//!
//! The World Lore says what each of them does, and the Atlas where it stands. How the ships, the greenhouses and the vats
//! look, and how many there are, is this engine's own.

use crate::geometry::V2;
use crate::ground::Kind;
use crate::raise::Raising;
use crate::sights::{Sight, beside};
use crate::signs::Words;
use crate::thing::{Roof, SourceId};
use std::f32::consts::{PI, TAU};

/// A spot on the shore, with open water behind it for whoever comes from the land.
#[derive(Clone, Copy)]
struct Shore {
    at: V2,
    turn: f32,
}

impl Shore {
    /// So far to the side, and so far out.
    fn spot(self, u: f32, out: f32) -> V2 {
        beside(self.at, self.turn, u, out)
    }

    /// What lies between two sides and two distances from the shore.
    fn piece(self, [a, b]: [f32; 2], [near, far]: [f32; 2]) -> [V2; 4] {
        [(a, near), (b, near), (b, far), (a, far)].map(|(u, v)| self.spot(u, v))
    }
}

/// What a yard may be laid on: nobody loses a street to it.
fn yard(k: Kind) -> bool {
    !k.wet() && !matches!(k, Kind::Street | Kind::Lane)
}

impl Raising<'_> {
    /// The shore nearest to a spot that has room for so much: half as wide, as far out, and as far back.
    fn shore_near(&self, at: V2, [half, deep, back]: [f32; 3]) -> Option<Shore> {
        const STEP: f32 = 4.0;
        let wet = |s: Shore, from: f32, to: f32| {
            let (across, along) = ((half / STEP) as i16, ((to - from) / STEP) as i16);
            let all = (-across..=across).flat_map(|u| (0..=along).map(move |v| (u, v)));
            let (mut n, mut floats) = (0.0, 0.0);
            for (u, v) in all {
                let p = s.spot(f32::from(u) * STEP, from + f32::from(v) * STEP);
                n += 1.0;
                floats += f32::from(u8::from(self.ground.at(p[0], p[1]).floats()));
            }
            floats / n
        };
        (0..100u8).find_map(|ring| {
            let far = f32::from(ring) * 2.0;
            let mut best: Option<(f32, Shore)> = None;
            for n in 0..48u8 {
                let (s, c) = (f32::from(n) / 48.0 * TAU).sin_cos();
                let at = [at[0] + s * far, at[1] - c * far];
                if self.ground.at(at[0], at[1]).wet() {
                    continue;
                }
                for k in 0..32u8 {
                    let shore = Shore {
                        at,
                        turn: f32::from(k) / 32.0 * TAU,
                    };
                    let out = shore.spot(0.0, 3.0);
                    if !self.ground.at(out[0], out[1]).floats() {
                        continue;
                    }
                    let (sea, land) = (wet(shore, 6.0, deep), wet(shore, -back, -4.0));
                    let good = sea - land;
                    if sea > 0.96 && land < 0.2 && best.is_none_or(|b| good > b.0) {
                        best = Some((good, shore));
                    }
                }
            }
            best.map(|b| b.1)
        })
    }

    /// Posts at these spots: so far to the side, and so far out.
    fn moorings(&mut self, shore: Shore, source: SourceId, at: impl Iterator<Item = (f32, f32)>) {
        for (n, (u, out)) in at.enumerate() {
            // Old ones: no two are of one height.
            let high = 1.1 + 0.2 * ((n * 5) % 4) as f32;
            let size = [0.42, 0.42, high];
            self.sight(Sight::Mooring, shore.spot(u, out), size, shore.turn, source);
        }
    }

    /// "Where ships get built & repaired" (the World Lore, Kingdoms.md): one on the stocks, and one at the quay. It says
    /// where one stands, and what one looks at.
    pub(crate) fn dockyard(&mut self, at: V2, source: SourceId, roof: Roof) -> Option<(V2, V2)> {
        let shore = self.shore_near(at, [18.0, 40.0, 18.0])?;
        let spot = |u: f32, v: f32| shore.spot(u, v);
        self.lay_area(
            source,
            &shore.piece([-18.0, 18.0], [-16.0, -4.0]),
            Kind::Paving,
            &yard,
        );
        let quay = [([-18.0, 18.0], [-5.0, 3.0]), ([-18.0, 5.0], [2.0, 35.0])];
        for (across, along) in quay {
            self.lay_area(source, &shore.piece(across, along), Kind::Planks, &|_| true);
        }
        self.kept.push((spot(0.0, -8.0), 19.0));
        let edge = (0..5u8).map(|k| (4.6, 6.0 + 7.0 * f32::from(k)));
        let other = (0..5u8).map(|k| (-17.6, 6.0 + 7.0 * f32::from(k)));
        self.moorings(shore, source, edge.chain(other));
        let turn = shore.turn;
        let mut put = |sight, u, v, size, lean: f32| {
            self.sight(sight, spot(u, v), size, turn + lean, source);
        };
        put(Sight::Stocks, -6.5, 18.0, [8.0, 27.0, 9.0], 0.0);
        put(Sight::Ship, 9.4, 18.5, [7.0, 28.0, 19.0], 0.0);
        put(Sight::Crane, 1.8, 9.0, [2.4, 2.4, 9.0], 0.0);
        put(Sight::Timber, -14.6, 8.0, [3.2, 9.0, 1.9], 0.0);
        put(Sight::Timber, -14.6, 20.0, [3.2, 9.0, 1.9], 0.0);
        put(Sight::Timber, 13.0, -2.5, [3.2, 8.0, 1.9], PI / 2.0);
        // The house where the plans are drawn looks at the ships, wherever there is room for one.
        if let Some(m) = self.room_for(spot(0.0, -27.0), 11.0) {
            self.works_house(m, turn + PI, [19.0, 10.0], 2, roof, source);
            self.name_over(Words::Dockyard, m, turn + PI, [19.0, 10.0], 2, source);
        }
        let mut dice = self.dice("dockyard");
        for ([u, v], to) in [
            ([-1.2, 7.0], [-6.5, 14.0]),
            ([-0.9, 21.0], [-6.5, 20.0]),
            ([-12.0, 14.0], [-14.6, 10.0]),
            ([3.8, 14.0], [9.4, 16.0]),
            ([3.2, 23.5], [-0.9, 21.0]),
            ([-10.0, 1.0], [-6.5, 6.0]),
        ] {
            let look = dice.roll();
            self.stands_by(spot(u, v), spot(to[0], to[1]), look);
        }
        Some((spot(3.0, -13.0), spot(0.0, 16.0)))
    }

    /// "Old dock, now used chiefly by smaller boats to be taken ashore" (the World Lore, Kingdoms.md).
    pub(crate) fn old_wharf(&mut self, at: V2, source: SourceId) -> Option<(V2, V2)> {
        let shore = self.shore_near(at, [8.0, 30.0, 10.0])?;
        let spot = |u: f32, v: f32| shore.spot(u, v);
        for (across, along) in [
            ([-1.7, 1.7], [-5.0, 26.0]),
            ([-7.0, 7.0], [22.0, 26.5]),
            ([1.0, 5.5], [10.0, 12.4]),
        ] {
            self.lay_area(source, &shore.piece(across, along), Kind::Planks, &|_| true);
        }
        self.kept.push((spot(0.0, -7.0), 12.0));
        for (u, v, lean) in [
            // In the water.
            (3.4, 5.4, 0.05),
            (-3.4, 13.0, -0.06),
            (3.5, 17.0, 0.02),
            // Ashore.
            (6.2, -4.4, 0.5),
            (9.4, -5.8, 0.7),
            (-6.4, -5.0, -0.4),
        ] {
            self.sight(
                Sight::Rowboat,
                spot(u, v),
                [1.9, 5.0, 0.9],
                shore.turn + lean,
                source,
            );
        }
        let along = (0..5u8).flat_map(|k| [-1.6, 1.6].map(|u| (u, 1.0 + 5.0 * f32::from(k))));
        let end = [-6.8, -2.4, 2.4, 6.8].map(|u| (u, 26.2));
        self.moorings(shore, source, along.chain(end));
        let mut dice = self.dice("old-wharf");
        for ([u, v], to) in [
            ([0.9, 14.0], [3.5, 16.0]),
            ([-3.0, 24.6], [-3.0, 40.0]),
            ([4.0, -2.4], [6.2, -4.4]),
        ] {
            let look = dice.roll();
            self.stands_by(spot(u, v), spot(to[0], to[1]), look);
        }
        Some((spot(-2.4, -13.0), spot(1.0, 10.0)))
    }

    /// A house with room before it: where its yard begins to count from, which way it looks, and how large all of it is.
    pub(crate) fn plant(
        &mut self,
        at: V2,
        source: SourceId,
        roof: Roof,
        ([wide, deep, back], floors): ([f32; 3], u8),
        room: [f32; 4],
        says: Words,
    ) -> (V2, f32, f32) {
        let (at, r) = self.meadow(at, room);
        let size = (r / room[0]).min(1.0);
        let turn = self.facing(at).0;
        let spot = |u: f32, v: f32| beside(at, turn, u * size, v * size);
        let half = room[0] * 0.76;
        let ground = [(-half, -half), (half, -half), (half, half), (-half, half)];
        let ground = ground.map(|(u, v)| spot(u, v));
        self.lay_area(source, &ground, Kind::Paving, &|k| !k.wet());
        // The house first: whoever arrives looks at it.
        let house = spot(0.0, back);
        let large = [wide * size, deep * size];
        self.works_house(house, turn, large, floors, roof, source);
        self.name_over(says, house, turn, large, floors, source);
        (at, turn, size)
    }

    /// "A large factory with tons of glass greenhouses used to dry fish in the sun" (the World Lore, Kingdoms.md).
    pub(crate) fn fish_drier(&mut self, at: V2, source: SourceId, roof: Roof) -> V2 {
        let house = ([34.0, 11.0, 14.0], 2);
        let (at, turn, size) = self.plant(
            at,
            source,
            roof,
            house,
            [28.0, 25.0, 22.0, 19.0],
            Words::FishDrier,
        );
        let spot = |u: f32, v: f32| beside(at, turn, u * size, v * size);
        for u in [-17.0, -8.6, 8.6, 17.0] {
            let glass = [6.4 * size, 21.0 * size, 4.4];
            self.sight(Sight::Greenhouse, spot(u, -6.0), glass, turn, source);
        }
        for (u, v) in [(-3.6, 5.6), (4.0, 5.4)] {
            self.sight(Sight::Baskets, spot(u, v), [2.6, 1.6, 0.9], turn, source);
        }
        let mut dice = self.dice("fish-drier");
        for ([u, v], to) in [
            ([-1.6, 4.4], [-3.6, 5.6]),
            ([3.2, -8.0], [8.0, -8.0]),
            ([-3.4, -12.0], [-8.0, -10.0]),
        ] {
            let look = dice.roll();
            self.stands_by(spot(u, v), spot(to[0], to[1]), look);
        }
        spot(0.0, 6.0)
    }

    /// "A large factory used to extract fish oil prior to sending the fish to the Drier Factory. Often hire scientists to
    /// perform Elemental Ice" (the World Lore, Kingdoms.md).
    pub(crate) fn fish_oil(&mut self, at: V2, source: SourceId, roof: Roof) -> V2 {
        let house = ([28.0, 11.0, 9.0], 2);
        let (at, turn, size) = self.plant(
            at,
            source,
            roof,
            house,
            [23.0, 21.0, 18.0, 16.0],
            Words::FishOil,
        );
        let spot = |u: f32, v: f32| beside(at, turn, u * size, v * size);
        for (u, v) in [(-14.0, -3.0), (-8.6, -3.0), (-11.3, -8.4)] {
            let vat = [4.4 * size, 4.4 * size, 5.2];
            self.sight(Sight::Vat, spot(u, v), vat, turn, source);
        }
        self.sight(
            Sight::Smokestack,
            spot(-9.0, 16.6),
            [2.4, 2.4, 17.0],
            turn,
            source,
        );
        let ice = [2.6, 2.2, 2.7];
        self.sight(Sight::Ice, spot(7.4, -5.0), ice, turn + 0.3, source);
        for (u, v) in [(13.0, -1.6), (13.4, -6.4)] {
            self.sight(Sight::Barrels, spot(u, v), [3.0, 2.0, 2.0], turn, source);
        }
        let mut dice = self.dice("fish-oil");
        for ([u, v], to) in [
            ([4.6, -5.4], [7.4, -5.0]),
            ([11.0, -4.0], [13.0, -3.0]),
            ([-5.4, -5.6], [-8.6, -4.0]),
        ] {
            let look = dice.roll();
            self.stands_by(spot(u, v), spot(to[0], to[1]), look);
        }
        spot(0.0, 2.0)
    }

    /// "Most are known for making Deep blue non-explosive nari bombs" (the World Lore, Kingdoms.md).
    pub(crate) fn bomb_factory(&mut self, at: V2, source: SourceId, roof: Roof) -> V2 {
        let house = ([26.0, 11.0, 7.0], 2);
        let (at, turn, size) = self.plant(
            at,
            source,
            roof,
            house,
            [20.0, 18.0, 16.0, 14.0],
            Words::BombFactory,
        );
        let spot = |u: f32, v: f32| beside(at, turn, u * size, v * size);
        for (u, v) in [(-10.4, -3.4), (-6.6, -3.4), (-8.5, -6.6), (8.0, -3.6)] {
            self.sight(Sight::Bombs, spot(u, v), [2.8, 1.7, 1.5], turn, source);
        }
        let mut dice = self.dice("bomb-factory");
        for ([u, v], to) in [([-6.0, -6.0], [-8.5, -6.6]), ([6.0, -5.0], [8.0, -3.6])] {
            let look = dice.roll();
            self.stands_by(spot(u, v), spot(to[0], to[1]), look);
        }
        spot(0.0, 0.0)
    }
}
