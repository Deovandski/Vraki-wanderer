//! Flatland's Life 'n' Oasis Resort: "a large resort frequented by rich people" (the World Lore, City.md).
//!
//! That is all the World Lore tells of how it looks, and the Atlas draws a large inn. The two wings, the pool between
//! them and the palms are this engine's own.

use crate::folk::Build;
use crate::geometry::V2;
use crate::ground::Kind;
use crate::people::{LOOKS, Person};
use crate::raise::Raising;
use crate::sights::{Sight, beside};
use crate::thing::{Building, Roof, SourceId, Sprite, Stand, Thing};
use std::f32::consts::{FRAC_PI_2, TAU};

/// The two rounds that the pool is made of: where they are, and how wide.
const POOL: [(V2, f32); 2] = [([-4.5, 2.5], 7.0), ([5.0, -1.0], 5.6)];
/// How many people are in it.
const GUESTS: u8 = 9;

impl Raising<'_> {
    pub(crate) fn resort(&mut self, at: V2, source: SourceId, roof: Roof) -> V2 {
        let (at, r) = self.meadow(at, [36.0, 31.0, 26.0, 21.0]);
        let size = r / 36.0;
        let turn = self.facing(at).0;
        let spot = |u: f32, v: f32| beside(at, turn, u * size, v * size);
        // The main house first: it is the one with a room behind its door.
        let mut dice = self.dice("resort");
        let wall = self.wall(&mut dice);
        for (u, v, w, d, lean, floors) in [
            (0.0, 21.0, 34.0, 11.0, 0.0, 3),
            (-21.5, 1.0, 24.0, 10.0, FRAC_PI_2, 2),
            (21.5, 1.0, 24.0, 10.0, -FRAC_PI_2, 2),
        ] {
            let m = spot(u, v);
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
                x: m[0],
                z: m[1],
                w: w * size,
                d: d * size,
                turn: turn + lean,
                high: f32::from(floors) * 3.0,
                source,
                lot: None,
            });
        }
        let court = [(-16.0, -20.0), (16.0, -20.0), (16.0, 15.0), (-16.0, 15.0)];
        let court = court.map(|(u, v)| spot(u, v));
        self.lay_area(source, &court, Kind::Paving, &|k| !k.wet());
        for (m, wide) in POOL {
            let round: Vec<V2> = (0..20u8)
                .map(|k| (f32::from(k) / 20.0 * TAU).sin_cos())
                .map(|(s, c)| spot(m[0] + c * wide, m[1] + s * wide))
                .collect();
            self.lay_area(source, &round, Kind::Shallows, &|_| true);
        }
        // A bar in the smaller round.
        let bar = spot(POOL[1].0[0] + 1.2, POOL[1].0[1]);
        self.sight(Sight::BarStand, bar, [2.2, 2.2, 2.8], turn, source);
        for (u, v, lean) in [
            (-12.8, 9.0, 0.4),
            (-13.0, -4.5, 1.2),
            (-5.0, -9.0, 0.1),
            (6.0, -10.5, -0.2),
            (12.8, 5.5, -1.0),
            (4.5, 9.0, 2.9),
        ] {
            let wide = [3.0, 3.0, 2.6];
            self.sight(Sight::Sunshade, spot(u, v), wide, turn + lean, source);
        }
        for (u, v) in [
            (-14.5, -18.5),
            (14.5, -18.5),
            (-14.0, 13.0),
            (14.0, 13.0),
            (-14.6, 2.5),
            (14.6, -3.5),
            (-9.0, -18.5),
            (9.0, -18.5),
        ] {
            let m = spot(u, v);
            let high = dice.between(5.0, 7.0);
            self.things.push(Thing {
                stand: Stand::Sprite(Sprite::Palm),
                x: m[0],
                z: m[1],
                w: high * 0.9,
                d: 0.0,
                turn: 0.0,
                high,
                source,
                lot: None,
            });
        }
        for n in 0..GUESTS {
            // Some at the bar, the others around the larger round.
            let (m, wide) = if n < 4 {
                (bar, 2.0)
            } else {
                (spot(-4.5, 2.5), 4.6 * size)
            };
            let a = f32::from(n) * 1.35 + dice.between(-0.25, 0.25);
            let far = wide * dice.between(0.85, 1.05);
            let to = if dice.chance(0.6) { 1.0 } else { -1.0 };
            self.bathers.push(Person {
                at: [m[0] + a.cos() * far, m[1] + a.sin() * far],
                way: [-a.cos() * to, -a.sin() * to],
                look: (dice.roll() * f32::from(LOOKS)) as u8,
                step: false,
                stays: true,
                build: Build::default(),
            });
        }
        // It is warm here in every season.
        self.bathes_all_year = true;
        spot(0.0, -21.0)
    }
}
