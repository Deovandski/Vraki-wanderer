//! Flatland's bathhouses: the OutBalls Spring Resort, "a male-centered spring resort around the biggest hot spring", and
//! the InBalls Spring Resort, which is "female-centered instead" (the World Lore, City.md).
//!
//! The Atlas has one spot for both, so they stand side by side. Their size, their screens and what is on their banners is
//! this engine's own. That the children of the Hot Skin guild renamed the banner is the World Lore's.

use crate::folk::Build;
use crate::geometry::V2;
use crate::ground::Kind;
use crate::people::{LOOKS, Person};
use crate::raise::Raising;
use crate::sights::{Sight, beside};
use crate::signs::Words;
use crate::thing::{Building, Roof, SourceId, Sprite, Stand, Thing};
use std::f32::consts::{FRAC_PI_2, TAU};

/// One of the two, in metres from the middle between them.
struct Court {
    u: f32,
    /// Half as wide as it is.
    half: f32,
    pool: f32,
    guests: u8,
    /// Is it InBalls?
    inner: bool,
}

const COURTS: [Court; 2] = [
    Court {
        u: -15.5,
        half: 15.5,
        pool: 8.6,
        guests: 11,
        inner: false,
    },
    Court {
        u: 14.5,
        half: 12.5,
        pool: 6.2,
        guests: 8,
        inner: true,
    },
];
/// Where their screens begin, on the side of the street, and where their houses do.
const FRONT: f32 = -16.0;
const BACK: f32 = 11.5;
/// How wide a gate is.
const GATE: f32 = 4.6;
const DEEP: f32 = 9.0;

impl Raising<'_> {
    /// It says where the larger one's gate is, where one stands to look in, and at what.
    pub(crate) fn baths(&mut self, at: V2, source: SourceId, roof: Roof) -> (V2, V2, V2) {
        // The map has them on a cliff, with no way to them. This engine makes one, and notes it as for any other house.
        if self.ground.at(at[0], at[1]) == Kind::Cliff {
            self.led.push(source);
        }
        let (at, r) = self.meadow(at, [37.0, 33.0, 29.0, 25.0]);
        let size = r / 37.0;
        let turn = self.facing(at).0;
        let spot = |u: f32, v: f32| beside(at, turn, u * size, v * size);
        let mut dice = self.dice("baths");
        let wall = self.wall(&mut dice);
        for c in &COURTS {
            let m = spot(c.u, BACK + DEEP / 2.0);
            self.things.push(Thing {
                stand: Stand::Building(Building {
                    roof,
                    wall,
                    door: 0,
                    floors: 2,
                    stilts: false,
                    lamp: self.door_lamps(),
                }),
                x: m[0],
                z: m[1],
                w: (2.0 * c.half - 1.0) * size,
                d: DEEP * size,
                turn,
                high: 6.0,
                source,
                lot: None,
            });
            let (left, right) = (c.u - c.half, c.u + c.half);
            let court = [(left, FRONT), (right, FRONT), (right, BACK), (left, BACK)];
            let court = court.map(|(u, v)| spot(u, v));
            self.lay_area(source, &court, Kind::Paving, &|k| !k.wet());
            let pool = spot(c.u, -1.5);
            let wide = c.pool * size;
            let round: Vec<V2> = (0..20u8)
                .map(|k| (f32::from(k) / 20.0 * TAU).sin_cos())
                .map(|(s, c)| [pool[0] + c * wide, pool[1] + s * wide])
                .collect();
            self.lay_area(source, &round, Kind::Spring, &|_| true);
            let rim = [2.0 * wide, 2.0 * wide, 0.4];
            self.sight(Sight::Spring, pool, rim, turn, source);
            let high = 2.7;
            // Screens along both sides, and to both sides of the gate.
            let (long, front) = (BACK - FRONT, c.half - GATE / 2.0);
            for (u, v, w, lean) in [
                (left, (FRONT + BACK) / 2.0, long, FRAC_PI_2),
                (right, (FRONT + BACK) / 2.0, long, FRAC_PI_2),
                (left + front / 2.0, FRONT, front, 0.0),
                (right - front / 2.0, FRONT, front, 0.0),
            ] {
                let wide = [w * size, 0.25, high];
                self.sight(Sight::Screen, spot(u, v), wide, turn + lean, source);
            }
            let gate = [GATE * size + 0.4, 0.5, 5.4];
            let sign = Sight::BathGate { inner: c.inner };
            self.sight(sign, spot(c.u, FRONT), gate, turn, source);
            // Its name stands on the roof of the gate.
            let says = if c.inner {
                Words::InBalls
            } else {
                Words::OutBalls
            };
            let [wide, deep, high] = says.board();
            let less = (gate[0] / wide).min(1.0);
            let board = [wide * less, deep, gate[2] + high * less];
            self.sight(Sight::Board { says }, spot(c.u, FRONT), board, turn, source);
            for (side, v) in [(-1.0, 8.0), (1.0, 8.0), (-1.0, FRONT + 2.4)] {
                let m = spot(c.u + side * (c.half - 2.4), v);
                let high = dice.between(4.5, 6.0);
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
            let first = dice.roll() * TAU;
            for n in 0..c.guests {
                // Along the edge, with the last few farther in.
                let a = first + f32::from(n) * 2.4 + dice.between(-0.2, 0.2);
                let far = wide
                    * if n % 3 == 2 {
                        0.4
                    } else {
                        dice.between(0.78, 0.86)
                    };
                let out = if dice.chance(0.3) { 1.0 } else { -1.0 };
                self.bathers.push(Person {
                    at: [pool[0] + a.cos() * far, pool[1] + a.sin() * far],
                    way: [a.cos() * out, a.sin() * out],
                    look: (dice.roll() * f32::from(LOOKS)) as u8,
                    step: false,
                    stays: true,
                    build: Build::default(),
                });
            }
        }
        // It is always hot.
        self.bathes_all_year = true;
        let u = COURTS[0].u;
        // "Having to go to every house and distribute ball-shaped soap": what is left of it stands by the gate.
        let soap = spot(u + GATE / 2.0 + 2.2, FRONT - 1.4);
        self.sight(Sight::Soap, soap, [1.5, 0.9, 1.3], turn, source);
        let before = spot(u, FRONT - 11.0);
        let open = |k: Kind| k.country() && !k.wet();
        let both = COURTS.map(|c| spot(c.u, FRONT - 3.0));
        self.lay_line(source, &both, 3.0, Kind::Lane, &open);
        if let Some((street, ..)) = self.nearest_street(before) {
            let way = [spot(u, FRONT), before, street];
            self.lay_line(source, &way, 3.0, Kind::Lane, &open);
        }
        (spot(u, FRONT - 3.0), before, spot(u, 0.0))
    }
}
