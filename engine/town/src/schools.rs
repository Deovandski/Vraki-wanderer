//! Forway's nine specialized schools, each with a yard where one sees what is taught there.
//!
//! What they teach is the World Lore's (Education.md), and how they are built is the Atlas's (`styles` in
//! `models/houses.json`). The yards, the signs and what stands in the yards are this engine's own.

use crate::folk::Build;
use crate::ground::Kind;
use crate::people::{LOOKS, Person};
use crate::raise::Raising;
use crate::sights::{Sight, beside};
use crate::signs::Words;
use crate::thing::{Building, Furniture, Gothic, Roof, SourceId, Sprite, Stand, Thing};
use std::f32::consts::{FRAC_PI_2, PI};

use crate::geometry::V2;

/// The Atlas's ids, in the order of the World Lore's numbers, E1 to E9.
const SCHOOLS: [&str; 9] = [
    "cooking-school",
    "tailoring-school",
    "construction-school",
    "accounting-school",
    "historian-teaching-school",
    // The Atlas spells it so.
    "blacksmithign-school",
    "combat-school",
    "adventurer-school",
    "soul-energy-school",
];

/// What is over their doors, in the same order.
const NAMES: [Words; 9] = [
    Words::CookingSchool,
    Words::TailoringSchool,
    Words::ConstructionSchool,
    Words::AccountingSchool,
    Words::HistorianSchool,
    Words::BlacksmithingSchool,
    Words::CombatSchool,
    Words::AdventurerSchool,
    Words::SoulEnergySchool,
];

/// Which of them an id of the Atlas is, from 0.
pub(crate) fn number(id: &str) -> Option<u8> {
    let n = SCHOOLS.iter().position(|s| *s == id)?;
    u8::try_from(n).ok()
}

/// Half as wide as a yard is, how deep it is, and half as wide as its gate.
const HALF: f32 = 13.0;
const DEEP: f32 = 15.0;
const GATE: f32 = 2.6;

/// What stands in a yard: along the front of the house from its middle, how far before it, its size, and how it is turned.
type Piece = (Stand, f32, f32, [f32; 3], f32);

fn pieces(n: u8) -> Vec<Piece> {
    let sight = |s, u, out, size, lean| (Stand::Sight(s), u, out, size, lean);
    let piece = |f, u, out, size, lean| (Stand::Furniture(f), u, out, size, lean);
    let desk = [1.6, 0.7, 0.78];
    match n {
        // Three fires, and what one cuts on.
        0 => {
            let bench = [2.6, 0.9, 0.95];
            vec![
                sight(Sight::Cauldron, -6.0, 5.0, [1.5, 1.5, 1.5], 0.0),
                sight(Sight::Cauldron, -9.5, 6.5, [1.5, 1.5, 1.5], 0.0),
                sight(Sight::Cauldron, -6.5, 9.5, [1.5, 1.5, 1.5], 0.0),
                piece(Furniture::Counter, -10.0, 11.0, bench, FRAC_PI_2),
                piece(Furniture::Barrel, -11.6, 3.0, [0.8, 0.8, 1.0], 0.0),
                piece(Furniture::Barrel, -10.6, 2.6, [0.8, 0.8, 1.0], 0.0),
            ]
        }
        1 => vec![
            sight(Sight::Cloths { n: 0 }, -7.5, 4.0, [6.0, 0.3, 2.3], 0.0),
            sight(Sight::Cloths { n: 1 }, -7.5, 7.5, [6.0, 0.3, 2.3], 0.0),
            sight(Sight::Cloths { n: 2 }, -7.5, 11.0, [6.0, 0.3, 2.3], 0.0),
        ],
        2 => vec![
            sight(Sight::Crane, -7.0, 6.5, [2.4, 2.4, 9.0], 0.0),
            sight(Sight::Blocks, -10.0, 10.5, [3.2, 2.2, 1.8], 0.3),
            sight(Sight::Blocks, -5.5, 11.5, [2.6, 2.0, 1.3], -0.2),
        ],
        3 => vec![
            piece(Furniture::Table, -5.5, 6.0, desk, 0.0),
            piece(Furniture::Table, -8.5, 6.0, desk, 0.0),
            piece(Furniture::Table, -5.5, 9.0, desk, 0.0),
            piece(Furniture::Table, -8.5, 9.0, desk, 0.0),
            piece(Furniture::Stool, -5.5, 7.0, [0.4, 0.4, 0.46], 0.0),
            piece(Furniture::Stool, -8.5, 7.0, [0.4, 0.4, 0.46], 0.0),
            piece(Furniture::Stool, -5.5, 10.0, [0.4, 0.4, 0.46], 0.0),
            piece(Furniture::Stool, -8.5, 10.0, [0.4, 0.4, 0.46], 0.0),
            piece(Furniture::Blackboard, -7.0, 2.6, [3.4, 0.2, 2.2], 0.0),
        ],
        // "Often, archaeologists pair up with Adventurers": something to dig up.
        4 => vec![
            (Stand::Ruin, -7.5, 7.5, [6.5, 5.0, 2.2], 0.25),
            piece(Furniture::Blackboard, 9.0, 2.6, [3.4, 0.2, 2.2], 0.0),
        ],
        5 => vec![
            sight(Sight::Fireplace, -8.0, 5.0, [3.6, 3.6, 2.4], 0.0),
            sight(Sight::Anvil, -5.6, 8.6, [1.1, 0.5, 0.95], 0.0),
            sight(Sight::Anvil, -8.4, 9.4, [1.1, 0.5, 0.95], 0.3),
            sight(Sight::Anvil, -10.8, 8.2, [1.1, 0.5, 0.95], -0.2),
        ],
        6 => (0..4u8)
            .map(|k| {
                let u = -4.8 - f32::from(k) * 2.1;
                sight(Sight::Dummy, u, 3.6, [0.9, 0.9, 1.9], 0.0)
            })
            .collect(),
        7 => vec![
            sight(Sight::Tent, -10.0, 5.0, [3.0, 3.8, 2.3], 0.5),
            sight(Sight::Tent, -10.0, 11.0, [3.0, 3.8, 2.3], 1.9),
            sight(Sight::Campfire, -6.2, 8.0, [1.4, 1.4, 0.9], 0.0),
            piece(Furniture::Quests, 9.0, 2.6, [3.4, 0.2, 2.2], 0.0),
        ],
        // Forway is lit by such stones.
        _ => [
            (-5.0, 5.0),
            (-10.0, 5.0),
            (-7.5, 7.8),
            (-5.0, 10.6),
            (-10.0, 10.6),
        ]
        .map(|(u, out)| sight(Sight::FostStone, u, out, [1.2, 1.2, 2.5], 0.0))
        .into(),
    }
}

impl Raising<'_> {
    pub(crate) fn school(&mut self, at: V2, source: SourceId, roof: Option<Roof>, n: u8) -> V2 {
        const LONG: f32 = 24.0;
        const THICK: f32 = 11.0;
        // Where there is less room, all of it is a little smaller.
        let (at, r) = self.meadow(at, [19.0, 17.0, 15.0, 13.0]);
        let size = r / 19.0;
        let turn = self.facing(at).0;
        let spot = |u: f32, v: f32| beside(at, turn, u * size, v * size);
        let mut dice = self.dice(SCHOOLS[usize::from(n)]);
        let roof = roof.unwrap_or(*dice.pick(&self.roofs));
        let wall = self.wall(&mut dice);
        // "Should be more Forway architecture" (Deovandski, 2026-12-31, issue 118): black, with red corners.
        let full = format!("{}-{}", self.layout.id, SCHOOLS[usize::from(n)]);
        let manner = self.country.houses.manner(&self.layout.id, &full);
        let floors = manner.as_ref().and_then(|m| m.storeys).map_or(2, |s| s[0]);
        let gothic = manner.as_ref().and_then(Gothic::of);
        let front = 1.5;
        let on = |u: f32, out: f32| spot(u, front - out);
        let yard = [(-HALF, 0.0), (HALF, 0.0), (HALF, DEEP), (-HALF, DEEP)];
        let yard = yard.map(|(u, out)| on(u, out));
        self.lay_area(source, &yard, Kind::Paving, &|k| !k.wet());
        let house = spot(0.0, front + THICK / 2.0);
        self.things.push(Thing {
            stand: Stand::Building(Building {
                roof,
                wall,
                door: 0,
                floors,
                stilts: false,
                lamp: self.door_lamps(),
                gothic,
            }),
            x: house[0],
            z: house[1],
            w: LONG * size,
            d: THICK * size,
            turn,
            high: 3.0 * f32::from(floors),
            source,
            lot: None,
        });
        self.name_over(
            NAMES[usize::from(n)],
            house,
            turn,
            [LONG * size, THICK * size],
            floors,
            source,
        );
        // A fence around the yard, open in the middle of its front.
        let wide = HALF - GATE;
        for (u, out, long, lean) in [
            (-HALF, DEEP / 2.0, DEEP, FRAC_PI_2),
            (HALF, DEEP / 2.0, DEEP, FRAC_PI_2),
            (-HALF + wide / 2.0, DEEP, wide, 0.0),
            (HALF - wide / 2.0, DEEP, wide, 0.0),
        ] {
            let fence = [long * size, 0.25, 1.2];
            self.sight(Sight::Fence, on(u, out), fence, turn + lean, source);
        }
        let sign = on(GATE + 1.3, DEEP - 0.9);
        self.sight(Sight::SchoolSign { n }, sign, [1.9, 0.3, 3.9], turn, source);
        for (stand, u, out, [w, d, high], lean) in pieces(n) {
            let [x, z] = on(u, out);
            self.things.push(Thing {
                stand,
                x,
                z,
                w: w * size.max(0.85),
                d: d * size.max(0.85),
                turn: turn + lean,
                high,
                source,
                lot: None,
            });
        }
        // A teacher, and pupils who listen.
        let teacher = on(9.0, 4.2);
        let first = dice.roll();
        for (k, (u, out)) in [
            (9.0, 4.2),
            (7.0, 7.6),
            (9.1, 7.3),
            (11.2, 7.7),
            (8.0, 9.8),
            (10.3, 9.9),
        ]
        .into_iter()
        .enumerate()
        {
            let p = on(u, out);
            let to = if k == 0 { on(9.1, 9.0) } else { teacher };
            let way = [to[0] - p[0], to[1] - p[1]];
            let far = way[0].hypot(way[1]).max(1e-3);
            self.visitors.push(Person {
                at: p,
                way: way.map(|v| v / far),
                look: ((first + k as f32 / 6.0) % 1.0 * f32::from(LOOKS)) as u8,
                step: false,
                stays: true,
                build: Build::default(),
            });
        }
        on(0.0, 1.4)
    }

    /// "The mansion for one of the guilds controlling the island" (the World Lore, City.md, of Triangle's three): a house
    /// with two wings, and a bed of flowers with three sides before it. The colour of its roof is the Atlas's, and how it
    /// looks is this engine's.
    pub(crate) fn mansion(&mut self, at: V2, source: SourceId, roof: Roof) -> V2 {
        let (at, size, turn) = self.homestead(at, source, roof);
        let spot = |u: f32, v: f32| beside(at, turn, u * size, v * size);
        for k in 0..3u8 {
            for part in 0..3u8 {
                let corner = |k: u8| {
                    let a = f32::from(k) / 3.0 * 2.0 * PI;
                    [a.sin() * 4.6, -7.0 + a.cos() * 4.6]
                };
                let (a, b) = (corner(k), corner(k + 1));
                let on = f32::from(part) / 3.0;
                let m = [0, 1].map(|i| a[i] + (b[i] - a[i]) * on);
                let [x, z] = spot(m[0], m[1]);
                self.things.push(Thing {
                    stand: Stand::Sprite(Sprite::Flowers),
                    x,
                    z,
                    w: 2.6,
                    d: 0.0,
                    turn: 0.0,
                    high: 1.2,
                    source,
                    lot: None,
                });
            }
        }
        spot(0.0, -24.0)
    }
}
