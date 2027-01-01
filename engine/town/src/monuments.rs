//! Two great houses: the hall that Triangle City is built around, and the homestead of Forway's White Bell.

use crate::folk::Build;
use crate::geometry::V2;
use crate::ground::Kind;
use crate::people::{LOOKS, Person};
use crate::raise::Raising;
use crate::sights::{Sight, beside};
use crate::thing::{Building, Roof, SourceId, Sprite, Stand, Thing, Wall};
use std::f32::consts::{FRAC_PI_2, TAU};

/// How many people are in the hall by day.
const VISITORS: u8 = 7;

impl Raising<'_> {
    /// "The original triangle is held in the Triangle Hall. People come here to touch it in hopes of good luck and health"
    /// (the World Lore, City.md). It has no word on how the hall looks. This engine gives it three sides, and pillars
    /// instead of walls, because everybody may come in.
    pub(crate) fn triangle_hall(&mut self, at: V2, source: SourceId) -> V2 {
        /// How long a side is, for the largest round.
        const SIDE: f32 = 30.0;
        let (at, r) = self.meadow(at, [20.0, 17.5, 15.0, 13.0]);
        let turn = self.facing(at).0;
        let side = SIDE * r / 20.0;
        // From the middle to a side, and to a corner.
        let (near, far) = (side * 3f32.sqrt() / 6.0, side / 3f32.sqrt());
        let corners = [(-side / 2.0, -near), (side / 2.0, -near), (0.0, far)];
        let corner = |k: usize, out: f32| {
            let (u, v) = corners[k % 3];
            beside(at, turn, u * out, v * out)
        };
        let floor = [0, 1, 2].map(|k| corner(k, 1.16));
        self.lay_area(source, &floor, Kind::Paving, &|k| !k.wet());
        // The roof first: whoever arrives stands so far away that they see all of the hall.
        let size = [side, near + far, 21.0 * r / 20.0];
        self.sight(Sight::TriangleRoof, at, size, turn, source);
        self.sight(Sight::Triangle, at, [2.4, 1.2, 3.8], turn, source);
        let high = size[2] * 0.36;
        for k in 0..3 {
            let (a, b) = (corner(k, 1.0), corner(k + 1, 1.0));
            self.sight(Sight::Pillar, a, [2.0, 2.0, high], turn, source);
            for part in 1..4u8 {
                // The street comes to the first side: there the one in the middle is left out.
                if (k, part) == (0, 2) {
                    continue;
                }
                let on = f32::from(part) / 4.0;
                let m = [a[0] + (b[0] - a[0]) * on, a[1] + (b[1] - a[1]) * on];
                self.sight(Sight::Pillar, m, [1.3, 1.3, high], turn, source);
            }
        }
        let mut dice = self.dice("triangle-hall");
        for n in 0..VISITORS {
            let a = turn + TAU * (f32::from(n) + 0.5 + dice.between(-0.2, 0.2)) / 7.0;
            // The first two touch it.
            let far = if n < 2 { 1.75 } else { dice.between(2.8, 4.6) };
            let (s, c) = a.sin_cos();
            self.visitors.push(Person {
                at: [at[0] + s * far, at[1] - c * far],
                way: [-s, c],
                look: (dice.roll() * f32::from(LOOKS)) as u8,
                step: false,
                stays: true,
                build: Build::default(),
            });
        }
        beside(at, turn, 0.0, -near - 4.0)
    }

    /// "She has a big well known homestead where some parties occur" (the World Lore, City.md). The Atlas draws a bell. That
    /// it is white and hangs before the house, and how the house looks, is this engine's.
    pub(crate) fn white_bell(&mut self, at: V2, source: SourceId, roof: Roof) -> V2 {
        let (at, size, turn) = self.homestead(at, source, roof);
        let bell = beside(at, turn, 0.0, -7.0 * size);
        self.sight(Sight::WhiteBell, bell, [5.6, 1.8, 6.4], turn, source);
        beside(at, turn, 0.0, -24.0 * size)
    }

    /// A great house with two wings and a garden before it. It says where its middle is, how large it is as a part of the
    /// largest, and which way it is turned. Before the house, from 14 metres to where it begins, is a round place.
    pub(crate) fn homestead(&mut self, at: V2, source: SourceId, roof: Roof) -> (V2, f32, f32) {
        let (at, r) = self.meadow(at, [28.0, 25.0, 22.0, 18.0]);
        let size = r / 28.0;
        let turn = self.facing(at).0;
        let spot = |u: f32, v: f32| beside(at, turn, u * size, v * size);
        let way = [spot(0.0, -29.0), spot(0.0, 6.0)];
        self.lay_line(source, &way, 2.2, Kind::Paving, &|k| !k.wet());
        let round: Vec<V2> = (0..20u8)
            .map(|k| (f32::from(k) / 20.0 * TAU).sin_cos())
            .map(|(s, c)| spot(c * 7.0, s * 7.0 - 7.0))
            .collect();
        self.lay_area(source, &round, Kind::Paving, &|k| !k.wet());
        // The house first: whoever arrives looks at it.
        for (u, v, w, d, lean, floors) in [
            (0.0, 11.0, 26.0, 11.0, 0.0, 3u8),
            (-17.5, 6.5, 15.0, 9.0, FRAC_PI_2, 2),
            (17.5, 6.5, 15.0, 9.0, -FRAC_PI_2, 2),
        ] {
            let m = spot(u, v);
            self.things.push(Thing {
                stand: Stand::Building(Building {
                    roof,
                    wall: Wall::White,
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
        for side in [-1.0, 1.0] {
            for (u, v, sprite, w, high) in [
                (5.5, -21.0, Sprite::Flowers, 3.0, 1.5),
                (5.5, -17.0, Sprite::Flowers, 3.0, 1.5),
                (9.0, -4.0, Sprite::Flowers, 3.0, 1.5),
                (9.0, -10.0, Sprite::Flowers, 3.0, 1.5),
                (11.0, -14.5, Sprite::Bush, 2.4, 1.9),
                (14.5, -11.0, Sprite::Bush, 2.4, 1.9),
            ] {
                let m = spot(side * u, v);
                self.things.push(Thing {
                    stand: Stand::Sprite(sprite),
                    x: m[0],
                    z: m[1],
                    w,
                    d: 0.0,
                    turn: 0.0,
                    high,
                    source,
                    lot: None,
                });
            }
        }
        (at, size, turn)
    }
}
