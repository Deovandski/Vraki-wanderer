//! Sanbi Castle, by the Atlas's plan of its grounds.
//!
//! The plan is `sanbi-castle-grounds` in the Atlas (`drafts/sides.json`, and `src/atlas/pixel/castle.ts`, which draws it
//! from Deovandski's floor plans): walls around it, one gate in the north by Sanbi's Fountain, a long white house of two
//! floors with three doors on each long side and a chimney at its east end, three round towers in a row on its south
//! side, and paths between them. The numbers below are the plan's own, in its units. How many metres a unit is, and how high
//! a floor, the Atlas says with its `measures`: the house is 40 metres long (Deovandski, 2026-12-30).

use crate::chart::Chart;
use crate::geometry::{V2, gap};
use crate::ground::Kind;
use crate::raise::Raising;
use crate::thing::{SourceId, Sprite, Stand, Thing};
use std::f32::consts::TAU;

/// The plan's id, and that of the house's first floor.
const GROUNDS: &str = "sanbi-castle-grounds";
const FLOOR: &str = "sanbi-castle-1";
/// "5 floor tall (5th floor is the triangle top)" (the World Lore, Kingdoms.md, of the three towers).
const TOWER_FLOORS: f32 = 4.0;

/// How large the castle is, by the Atlas.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Scale {
    /// Metres in one unit of the plan.
    pub unit: f32,
    /// The height of a floor, up to the next.
    pub storey: f32,
}

impl Scale {
    /// Without a measure of the Atlas it is as large as it was before there was one.
    pub fn of(sides: &atlas::Sides) -> Scale {
        Scale {
            unit: sides.metres_per_unit(GROUNDS).unwrap_or(0.2),
            storey: sides.storey(FLOOR).unwrap_or(4.0),
        }
    }
}

/// How far along each long side of the house its three doors are.
pub const DOORS: [f32; 3] = [0.118, 0.488, 0.859];
/// The middle of the plan.
const MIDDLE: V2 = [320.0, 204.0];
/// Half as wide and half as deep as the walls go. They are an oval with full corners: a power of 3 where a circle has 2.
const WALLS: V2 = [304.0, 188.0];
/// The gatehouse and how wide it is.
const GATE: V2 = [320.0, 17.0];
const GATE_WIDE: f32 = 74.0;
/// Half as wide as one of the gate's two towers.
const GATE_TOWER: f32 = 12.0;
/// The house: its middle and its size.
const HOUSE: V2 = [320.0, 138.0];
const HOUSE_SIZE: V2 = [340.0, 124.0];
const CHIMNEY: V2 = [495.0, 138.0];
const CHIMNEY_WIDE: f32 = 22.0;
const TOWERS: [V2; 3] = [[316.0, 302.0], [190.0, 302.0], [442.0, 302.0]];
/// How wide they are where the Atlas has no measure of them.
const TOWER_WIDE: f32 = 68.0;
/// The paths: west, north, east and south edge.
const PATHS: [[f32; 4]; 8] = [
    [308.0, 0.0, 334.0, 62.0],
    [118.0, 54.0, 528.0, 70.0],
    [118.0, 54.0, 136.0, 230.0],
    [118.0, 214.0, 528.0, 230.0],
    [512.0, 54.0, 530.0, 230.0],
    [181.0, 228.0, 199.0, 268.0],
    [307.0, 228.0, 325.0, 268.0],
    [433.0, 228.0, 451.0, 268.0],
];
/// Bushes in flower on the lawn.
const BUSHES: [V2; 7] = [
    [92.0, 150.0],
    [96.0, 250.0],
    [126.0, 262.0],
    [250.0, 300.0],
    [380.0, 320.0],
    [560.0, 130.0],
    [560.0, 250.0],
];
/// How far on the other side of the fountain a walk begins, in metres.
const BEFORE_FOUNTAIN: f32 = 21.0;
/// How wide the grass along the wall is where the Atlas has a road around it, in metres. The Atlas says it beside that road.
const STRIP: f32 = 1.5;

/// Where one stands at the castle, and where a walk begins: the spot, and what one looks at from it.
pub(crate) struct Front {
    pub gate: V2,
    pub begin: Option<(V2, V2)>,
}

/// A spot on the walls' line, `out` metres outside of it, at a turn from the middle.
fn on_walls(turn: f32, unit: f32, out: f32) -> V2 {
    let (s, c) = turn.sin_cos();
    let r = (c.abs().powi(3) + s.abs().powi(3)).powf(-1.0 / 3.0);
    [
        c * r * (WALLS[0] * unit + out),
        s * r * (WALLS[1] * unit + out),
    ]
}

/// Builds it around `at`.
pub(crate) fn build(r: &mut Raising<'_>, at: V2, source: SourceId) -> Front {
    let Scale { unit, storey } = Scale::of(r.sides);
    let spot = |p: V2| {
        [
            at[0] + (p[0] - MIDDLE[0]) * unit,
            at[1] + (p[1] - MIDDLE[1]) * unit,
        ]
    };
    let ring = |out: f32| -> Vec<V2> {
        (0..72)
            .map(|n| on_walls(n as f32 / 72.0 * TAU, unit, out))
            .map(|p| [at[0] + p[0], at[1] + p[1]])
            .collect()
    };
    // The Atlas has the road around the castle since 2026-12-30, with a strip of grass along the wall. Where it has none,
    // this lays a walk around the walls, and a square with the fountain.
    let far = gap(on_walls(0.0, unit, 0.0), [0.0, 0.0]) + 15.0;
    let has_road = r.streets.iter().any(|s| {
        s.kind == "ring-road" && !s.line.is_empty() && s.line.iter().all(|p| gap(*p, at) < far)
    });
    if has_road {
        r.lay_area(source, &ring(STRIP), Kind::Green, &|k| !k.wet());
    } else {
        r.lay_area(source, &ring(5.0), Kind::Paving, &|k| !k.wet());
    }
    // A lawn inside of the walls.
    r.lay_area(source, &ring(0.0), Kind::Green, &|k| !k.wet());
    for [x0, z0, x1, z1] in PATHS {
        let corners = [[x0, z0], [x1, z0], [x1, z1], [x0, z1]].map(spot);
        r.lay_area(source, &corners, Kind::Street, &|k| !k.wet());
    }

    let thing = |stand, p: V2, w: f32, d: f32, turn, high| Thing {
        stand,
        x: p[0],
        z: p[1],
        w,
        d,
        turn,
        high,
        source,
        lot: None,
    };
    let gate = spot(GATE);
    r.things.push(thing(
        Stand::Gatehouse,
        gate,
        GATE_WIDE * unit,
        25.0 * unit,
        0.0,
        1.5 * storey,
    ));
    for side in [-1.0, 1.0] {
        let u = side * (GATE_WIDE / 2.0 - GATE_TOWER) * unit;
        let wide = GATE_TOWER * 2.0 * unit;
        let stand = Stand::GateTower;
        r.things.push(thing(
            stand,
            [gate[0] + u, gate[1]],
            wide,
            wide,
            0.0,
            1.5 * storey,
        ));
    }
    let size = HOUSE_SIZE.map(|v| v * unit);
    r.things.push(thing(
        Stand::CastleHouse,
        spot(HOUSE),
        size[0],
        size[1],
        0.0,
        2.0 * storey,
    ));
    let wide = CHIMNEY_WIDE * unit;
    let high = 4.5 * storey;
    r.things
        .push(thing(Stand::Chimney, spot(CHIMNEY), wide, wide, 0.0, high));
    // From outside to outside, by the Atlas: 10 metres (Deovandski, 2026-12-31).
    let mut inside = r.sides.doors.iter().filter(|d| d.view == GROUNDS);
    let wide = inside.find_map(|d| {
        let side = r.sides.side(&d.to).filter(|s| s.side == "tower")?;
        r.sides.across(&side.id)
    });
    let wide = wide.unwrap_or(TOWER_WIDE * unit);
    for t in TOWERS {
        r.things.push(thing(
            Stand::CastleTower,
            spot(t),
            wide,
            wide,
            0.0,
            TOWER_FLOORS * storey,
        ));
    }
    let mut last = on_walls(0.0, unit, 0.0);
    const PIECES: usize = 64;
    for n in 1..=PIECES {
        let next = on_walls(n as f32 / PIECES as f32 * TAU, unit, 0.0);
        let way = [next[0] - last[0], next[1] - last[1]];
        let m = [(next[0] + last[0]) / 2.0, (next[1] + last[1]) / 2.0];
        last = next;
        if m[1] < 0.0 && m[0].abs() < GATE_WIDE * unit / 2.0 - 0.5 {
            continue; // the gatehouse
        }
        r.things.push(thing(
            Stand::Rampart,
            [at[0] + m[0], at[1] + m[1]],
            way[0].hypot(way[1]) + 0.3,
            1.0,
            way[1].atan2(way[0]),
            storey,
        ));
    }
    // A bed of flowers along the inside of the wall, and the bushes.
    let mut plant = |sprite, p: V2, wide, high| {
        let stand = Stand::Sprite(sprite);
        r.things.push(thing(stand, p, wide, 0.0, 0.0, high));
    };
    const FLOWERS: usize = 110;
    for n in 0..FLOWERS {
        let p = on_walls(n as f32 / FLOWERS as f32 * TAU, unit, -1.6);
        if p[1] > 0.0 || p[0].abs() > GATE_WIDE * unit / 2.0 {
            plant(Sprite::Flowers, [at[0] + p[0], at[1] + p[1]], 1.6, 0.8);
        }
    }
    for b in BUSHES {
        plant(Sprite::Flowers, spot(b), 2.2, 1.2);
    }

    let front = [gate[0], gate[1] - 5.0];
    // "The only known way in/out is in front of Sanbi's Fountain": a square that has both. A walk begins on it, on the
    // other side of the fountain, so that one sees the water in front of the castle, as Deovandski asked for
    // (2026-12-27).
    let fountain = r.layout.places.iter().find(|p| p.id.contains("fountain"));
    let begin = fountain.map(|p| r.plan.ground(p.at)).map(|f| {
        let way = [f[0] - at[0], f[1] - at[1]];
        let far = way[0].hypot(way[1]).max(1.0);
        let begin = [
            f[0] + way[0] / far * BEFORE_FOUNTAIN,
            f[1] + way[1] / far * BEFORE_FOUNTAIN,
        ];
        if !has_road {
            for (way, half) in [
                ([front, f], 13.0),
                ([f, begin], 13.0),
                ([front, begin], 9.0),
            ] {
                r.lay_line(source, &way, half, Kind::Paving, &|k| !k.wet());
            }
        }
        (begin, f)
    });
    // And a way from both to the nearest street.
    for from in [Some(front), begin.map(|b| b.0)].into_iter().flatten() {
        if !has_road && let Some((street, ..)) = r.nearest_street(from) {
            r.lay_line(source, &[from, street], 4.0, Kind::Street, &|k| !k.wet());
        }
    }
    Front { gate: front, begin }
}

/// How the plan lies in the town, by its house.
pub(crate) fn chart(things: &[Thing], sides: &atlas::Sides) -> Option<Chart> {
    let house = things.iter().find(|t| t.stand == Stand::CastleHouse)?;
    let unit = Scale::of(sides).unit;
    let at = [0, 1].map(|i| [house.x, house.z][i] + (MIDDLE[i] - HOUSE[i]) * unit);
    Some(Chart {
        view: GROUNDS.to_string(),
        middle: [MIDDLE, at],
        turn: 0.0,
        unit: [Some(unit); 2],
        half: WALLS,
        rooms: vec![],
    })
}
