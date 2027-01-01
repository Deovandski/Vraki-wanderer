//! Flatland's bathhouses: the OutBalls Spring Resort, "a male-centered spring resort around the biggest hot spring", and
//! the InBalls Spring Resort, which is "female-centered instead" (the World Lore, City.md).
//!
//! They face each other, each on its own spot: "Separate. Have them face each other in the same hill or opposite hills"
//! (Deovandski, 2026-12-31). Their size, their screens and what is on their banners is this engine's own. That the children of the Hot Skin guild renamed the banner is the World Lore's.

use crate::folk::Build;
use crate::geometry::{V2, along, gap};
use crate::ground::Kind;
use crate::hills::BATHS;
use crate::people::{LOOKS, Person};
use crate::raise::Raising;
use crate::sights::{Sight, beside};
use crate::signs::Words;
use crate::thing::{Building, Roof, SourceId, Sprite, Stand, Thing};
use std::f32::consts::{FRAC_PI_2, TAU};

/// One of the two, in metres.
struct Court {
    /// Half as wide as it is.
    half: f32,
    pool: f32,
    guests: u8,
}

const OUTBALLS: Court = Court {
    half: 15.5,
    pool: 8.6,
    guests: 11,
};
const INBALLS: Court = Court {
    half: 12.5,
    pool: 6.2,
    guests: 8,
};
/// How far a court reaches around its middle.
const ROUND: f32 = 26.5;
/// Where their screens begin, on the side of the gate, and where their houses do.
const FRONT: f32 = -16.0;
const BACK: f32 = 11.5;
/// How wide a gate is.
const GATE: f32 = 4.6;
/// How deep a house is, in every size of a court: upstairs are the rooms of the guests, and their beds need this.
const DEEP: f32 = 10.0;

impl Raising<'_> {
    /// One of the two, with its gate toward the other one: `inner` is InBalls. It says where its gate is, where one stands
    /// to look in, and at what.
    pub(crate) fn bath(
        &mut self,
        at: V2,
        inner: bool,
        source: SourceId,
        roof: Roof,
    ) -> (V2, V2, V2) {
        // Where the map has one on a cliff, with no way to it, this engine makes one, and notes it as for any other house.
        if self.ground.at(at[0], at[1]) == Kind::Cliff {
            self.led.push(source);
        }
        let other = self.other_bath(inner);
        let (at, r) = self.meadow(at, [ROUND, 23.5, 21.0, 18.0]);
        let size = r / ROUND;
        let turn = other.map_or_else(
            || self.facing(at).0,
            |to| (to[0] - at[0]).atan2(at[1] - to[1]),
        );
        let spot = |u: f32, v: f32| beside(at, turn, u * size, v * size);
        let c = if inner { INBALLS } else { OUTBALLS };
        // "We could put each one in a different hill" (Deovandski, 2026-12-31). Before the gate there is room for the soap.
        let reach = [c.half * size, 3.0 - FRONT * size, BACK * size + DEEP];
        self.hill(at, turn, reach, &BATHS, source);
        let mut dice = self.dice(if inner { "inballs" } else { "outballs" });
        let wall = self.wall(&mut dice);
        let house = beside(at, turn, 0.0, BACK * size + DEEP / 2.0);
        self.things.push(Thing {
            stand: Stand::Building(Building {
                roof,
                wall,
                door: 0,
                floors: 2,
                stilts: false,
                lamp: self.door_lamps(),
                gothic: None,
            }),
            x: house[0],
            z: house[1],
            w: (2.0 * c.half - 1.0) * size,
            d: DEEP,
            turn,
            high: 6.0,
            source,
            lot: None,
        });
        let (left, right) = (-c.half, c.half);
        let court = [(left, FRONT), (right, FRONT), (right, BACK), (left, BACK)];
        let court = court.map(|(u, v)| spot(u, v));
        self.lay_area(source, &court, Kind::Paving, &|k| !k.wet());
        let pool = spot(0.0, -1.5);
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
        self.sight(
            Sight::BathGate { inner },
            spot(0.0, FRONT),
            gate,
            turn,
            source,
        );
        // Its name stands on the roof of the gate.
        let says = if inner {
            Words::InBalls
        } else {
            Words::OutBalls
        };
        let [broad, deep, up] = says.board();
        let less = (gate[0] / broad).min(1.0);
        let board = [broad * less, deep, gate[2] + up * less];
        self.sight(Sight::Board { says }, spot(0.0, FRONT), board, turn, source);
        for (side, v) in [(-1.0, 8.0), (1.0, 8.0), (-1.0, FRONT + 2.4)] {
            let m = spot(side * (c.half - 2.4), v);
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
        // It is always hot.
        self.bathes_all_year = true;
        if !inner {
            // "Having to go to every house and distribute ball-shaped soap": what is left of it stands by the gate.
            let soap = spot(GATE / 2.0 + 2.2, FRONT - 1.4);
            self.sight(Sight::Soap, soap, [1.5, 0.9, 1.3], turn, source);
        }
        let before = spot(0.0, FRONT - 11.0);
        let open = |k: Kind| k.country() && !k.wet();
        if let Some((street, ..)) = self.nearest_street(before) {
            let way = [spot(0.0, FRONT), before, street];
            self.lay_line(source, &way, 3.0, Kind::Lane, &open);
        }
        // The lane between the two gates, once both stand. No house may take it from then on.
        if let Some(gate) = self.bath_gate(!inner) {
            let way = [spot(0.0, FRONT), gate];
            self.lay_line(source, &way, 3.0, Kind::Lane, &open);
            let far = gap(way[0], gate);
            for n in 0..(far / 4.0).ceil() as u8 {
                let on = along(way[0], gate, f32::from(n) * 4.0 / far);
                self.kept.push((on, 6.0));
            }
        }
        (spot(0.0, FRONT - 3.0), before, spot(0.0, 0.0))
    }

    /// Where the gate of one of the two stands, once it does.
    fn bath_gate(&self, inner: bool) -> Option<V2> {
        let gate = |t: &&Thing| t.stand == Stand::Sight(Sight::BathGate { inner });
        self.things.iter().find(gate).map(|t| [t.x, t.z])
    }

    /// Where the one across is: its pool, or the Atlas's spot for it as long as it doesn't stand yet.
    fn other_bath(&self, inner: bool) -> Option<V2> {
        let of = |t: &&Thing| t.stand == Stand::Sight(Sight::Spring);
        let pool = self.things.iter().find(of).map(|t| [t.x, t.z]);
        pool.or_else(|| {
            let id = if inner { "outballs" } else { "inballs" };
            let spot = self.layout.places.iter().find(|p| p.id.contains(id));
            spot.map(|p| self.plan.ground(p.at))
        })
    }
}
