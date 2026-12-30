//! Forway's End Lake: "It is a man-made lake where sewage from Forway is dumped" (the World Lore, City.md).
//!
//! The World Lore shows the pipe that it comes out of, in a wall, with two of Forway's guards before it. Where on the bank
//! that stands, and how large it is, is this engine's: the Atlas has a spot for the lake and none for the pipe.

use crate::folk::Build;
use crate::geometry::{V2, gap};
use crate::ground::Kind;
use crate::people::{LOOKS, Person};
use crate::raise::Raising;
use crate::sights::{Sight, beside};
use crate::thing::{SourceId, Sprite, Stand, Thing};
use std::f32::consts::TAU;

/// How far the wall is from the water.
const BACK: f32 = 27.0;
/// How far the mud goes around the lake.
const RIM: f32 = 11.0;

impl Raising<'_> {
    /// Turns a piece of water into what a city wants to be rid of, with mud around it.
    pub(crate) fn foul(&mut self, points: &[V2]) {
        let mut line = points.to_vec();
        line.extend(points.first());
        let muddy = |k: Kind| (k.country() || k == Kind::Shore).then_some(Kind::Muck);
        self.ground.line(&line, RIM, &muddy);
        let foul = |k: Kind| matches!(k, Kind::Water | Kind::Muck).then_some(Kind::Sewage);
        self.ground.area(points, &foul);
    }

    /// The first of the lake that one comes to from a spot.
    fn nearest_sewage(&self, at: V2) -> Option<V2> {
        (1..=160u16).find_map(|ring| {
            (0..48u8)
                .map(|n| (f32::from(n) / 48.0 * TAU).sin_cos())
                .map(|(s, c)| {
                    let far = f32::from(ring) * 1.5;
                    [at[0] + s * far, at[1] - c * far]
                })
                .find(|p| self.ground.at(p[0], p[1]) == Kind::Sewage)
        })
    }

    /// The pipe, the ditch from there to the lake, and who is there. It says where one stands, and what one looks at.
    pub(crate) fn end_lake(&mut self, at: V2, source: SourceId) -> Option<(V2, V2)> {
        let shore = self.nearest_sewage(at)?;
        let far = gap(at, shore).max(1e-3);
        let way = [(shore[0] - at[0]) / far, (shore[1] - at[1]) / far];
        let m = [shore[0] - way[0] * BACK, shore[1] - way[1] * BACK];
        // Its front looks at the lake.
        let turn = way[0].atan2(-way[1]);
        let spot = |u: f32, v: f32| beside(m, turn, u, v);
        let dry = |k: Kind| !k.wet();
        let yard: Vec<V2> = (0..24u8)
            .map(|k| (f32::from(k) / 24.0 * TAU).sin_cos())
            .map(|(s, c)| spot(s * 17.0, c * 19.0 - 13.0))
            .collect();
        self.lay_area(source, &yard, Kind::Muck, &dry);
        let pool: Vec<V2> = (0..12u8)
            .map(|k| (f32::from(k) / 12.0 * TAU).sin_cos())
            .map(|(s, c)| spot(s * 4.0, c * 3.2 - 6.0))
            .collect();
        self.lay_area(source, &pool, Kind::Sewage, &|_| true);
        let ditch = [
            spot(0.0, -6.0),
            spot(1.2, -BACK * 0.6),
            spot(0.0, -BACK - 4.0),
        ];
        self.lay_line(source, &ditch, 2.3, Kind::Sewage, &|_| true);
        self.sight(Sight::Outfall, m, [26.0, 4.0, 9.0], turn, source);
        self.kept.push((m, 22.0));
        for (u, wide) in [(-12.2, 2.6), (-7.0, 1.8), (8.4, 2.2), (12.4, 2.8)] {
            let p = spot(u, -3.4);
            self.things.push(Thing {
                stand: Stand::Sprite(Sprite::Bush),
                x: p[0],
                z: p[1],
                w: wide,
                d: 0.0,
                turn: 0.0,
                high: wide * 0.7,
                source,
                lot: None,
            });
        }
        for (u, v) in [(5.6, -5.6), (7.9, -7.2)] {
            self.posts.push(Person {
                at: spot(u, v),
                way,
                look: 0,
                step: false,
                stays: true,
                build: Build::default(),
            });
        }
        // "Some fishers try it anyway."
        let mut dice = self.dice("end-lake");
        for u in [-19.0, 15.0, 27.0] {
            let on = |v: f32| self.ground.at(spot(u, v)[0], spot(u, v)[1]);
            let water = (0..160u8)
                .map(|n| -f32::from(n) * 0.5)
                .find(|v| on(*v) == Kind::Sewage);
            let Some(v) = water.map(|v| v + 1.6) else {
                continue;
            };
            self.visitors.push(Person {
                at: spot(u, v),
                way,
                look: (dice.roll() * f32::from(LOOKS)) as u8,
                step: false,
                stays: true,
                build: Build::default(),
            });
            self.sight(Sight::Rod, spot(u + 0.7, v), [0.4, 0.4, 2.8], turn, source);
        }
        Some((spot(-8.0, -21.0), spot(1.0, 0.0)))
    }
}
