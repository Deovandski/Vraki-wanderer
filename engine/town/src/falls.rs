//! Waterfall, a city above and below a great cliff.
//!
//! "The waterfalls themselves are so big and tall that they create clouds over the entire region", and the Cliff Walk
//! beside them has 10,764 steps of 20 cm (the World Lore, City.md): that is 2,150 metres. The Atlas draws the face of the
//! cliff between the two halves of the city as a wide strip, seen from the front. Here one stands on the ground, so the
//! strip becomes what it stands for: from the lower city one looks up at a wall of rock with the two falls in it, whose
//! top is in the clouds, and at the edge of the upper city there is nothing but air. Half way up, the inn has a ledge.
//!
//! The Atlas says where the city, the water, the elevators and the steps are. Where exactly the wall stands between them
//! is this engine's.

use crate::geometry::{V2, along, gap, walk};
use crate::ground::Kind;
use crate::passage::Passage;
use crate::raise::{Mark, Raising};
use crate::sights::Sight;
use crate::solid::Solids;
use crate::thing::{SourceId, Stand, Thing};
use atlas::Part;

/// How high the wall is before the clouds take it. What is above that, nobody sees.
pub(crate) const HIGH: f32 = 260.0;
/// How wide one piece of it is.
pub const PIECE: f32 = 24.0;
/// How far behind the city the wall stands, and how far the ground goes on before the edge.
const BEHIND: f32 = 14.0;
const EDGE: f32 = 46.0;
/// The ledge of the inn: half as wide as it is, and how far it reaches before the wall.
const LEDGE: V2 = [34.0, 46.0];
/// How long the whole Cliff Walk takes, up and down, in hours: "about 4 hours up and 2 and a half hours down" (the World
/// Lore, Economy.md). The Atlas has it in minutes, in `world/travel.json`, and a test compares the two.
const UP: f32 = 4.0;
const DOWN: f32 = 2.5;

/// A line from west to east: for every x the z of the wall, or of the edge.
struct Brow(Vec<V2>);

impl Brow {
    /// The side of an area that looks one way: `south` is 1.0 for the lower end of the upper city, and -1.0 for the upper
    /// end of the lower one. It goes on straight to both sides, `off` metres away from the area.
    fn of(area: &[V2], south: f32, off: f32) -> Option<Brow> {
        let ends = area.iter().map(|p| p[1] * south);
        let (low, high) = ends.fold((f32::MAX, f32::MIN), |m, z| (m.0.min(z), m.1.max(z)));
        let near = |p: &&V2| p[1] * south > high - (high - low) * 0.26;
        let mut line: Vec<V2> = (area.iter().filter(near))
            .map(|p| [p[0], p[1] + south * off])
            .collect();
        line.sort_by(|a, b| a[0].total_cmp(&b[0]));
        (line.len() > 1).then_some(Brow(line))
    }

    fn at(&self, x: f32) -> f32 {
        let line = &self.0;
        let n = line.partition_point(|p| p[0] <= x);
        if n == 0 {
            return line[0][1];
        }
        let Some(b) = line.get(n) else {
            return line[n - 1][1];
        };
        let a = line[n - 1];
        a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0]).max(1e-3)
    }
}

/// Raises the cliff of a city whose two halves are joined by elevators.
pub(crate) fn raise(r: &mut Raising<'_>, spots: &mut [Mark]) {
    let layout = r.layout;
    let levels: Vec<Vec<V2>> = layout
        .districts
        .iter()
        .filter(|d| d.kind == "level")
        .map(|d| d.points.iter().map(|p| r.plan.ground(*p)).collect())
        .collect();
    let [upper, lower] = &levels[..] else { return };
    if !layout.ways.iter().any(|w| w.kind == "elevator") {
        return;
    }
    let (Some(edge), Some(wall)) = (Brow::of(upper, 1.0, EDGE), Brow::of(lower, -1.0, BEHIND))
    else {
        return;
    };
    let source = r.rule(
        None,
        "cliff",
        "the cliff between the two halves of the city",
        "the Atlas draws the cliff from the front: here it is a wall over the lower city, and an edge below the upper one",
    );
    let inn = spots.iter().position(|m| {
        let (x, z) = (m.at[0], m.at[1]);
        z > edge.at(x) + 60.0 && z < wall.at(x) - 60.0
    });
    let house = inn.and_then(|n| {
        let of = spots[n].source;
        r.things.iter().position(|t| t.source == of)
    });
    // The rock behind the inn is a piece of the same wall.
    let ledge = house.map(|n| [r.things[n].x, r.things[n].z - 17.0]);

    face(r, source, true, &|x| Some(wall.at(x)));
    if let Some([x0, z0]) = ledge {
        face(r, source, false, &|x| {
            ((x - x0).abs() < 520.0).then_some(z0 - ((x - x0) / 60.0).abs())
        });
    }
    mist(r, source, &edge);
    if let Some([x0, z0]) = ledge {
        for n in -4..=4i8 {
            cloud(
                r,
                source,
                [x0 + f32::from(n) * 2.0 * PIECE, z0 + LEDGE[1] + 14.0],
            );
        }
    }
    empty(r, &edge, &wall, ledge);
    // Nobody walks on air: the steps are a way through the rock now, and no path.
    r.streets.retain(|s| s.kind != "cliff-walk");
    if let (Some(inn), Some(house), Some(at)) = (inn, house, ledge) {
        steps(r, spots, [inn, house], at, &edge, &wall);
    }
}

/// From where in the west, and how far, a line of pieces goes. They begin at whole numbers of pieces, so that the painter
/// can count them.
fn across(r: &Raising<'_>) -> (f32, f32) {
    let west = (r.ground.x0 / PIECE).floor() * PIECE;
    (west, r.ground.x0 + r.ground.w as f32 * r.ground.cell - west)
}

/// Stands up a wall of rock along a line, with a fall wherever the map has water.
fn face(r: &mut Raising<'_>, source: SourceId, far: bool, line: &impl Fn(f32) -> Option<f32>) {
    let (west, wide) = across(r);
    for n in 0..(wide / PIECE).ceil() as u16 {
        let x = west + f32::from(n) * PIECE;
        let (Some(a), Some(b)) = (line(x), line(x + PIECE)) else {
            continue;
        };
        let m = [x + PIECE / 2.0, (a + b) / 2.0];
        let falls = [-10.0, 0.0, 14.0]
            .iter()
            .all(|off| r.ground.at(m[0], m[1] + off).wet());
        r.things.push(Thing {
            stand: Stand::Sight(if falls {
                Sight::Falls { far }
            } else {
                Sight::Face { far }
            }),
            x: m[0],
            z: m[1],
            // A little longer than its share, so that nobody looks through between two of them.
            w: PIECE.hypot(b - a) + 0.4,
            d: 6.0,
            turn: (b - a).atan2(PIECE),
            high: HIGH,
            source,
            lot: None,
        });
    }
}

/// The spray and the clouds that rise along the edge.
fn mist(r: &mut Raising<'_>, source: SourceId, edge: &Brow) {
    let (west, wide) = across(r);
    for n in 0..(wide / PIECE) as u16 {
        let x = west + (f32::from(n) + 0.5) * PIECE;
        let z = edge.at(x);
        let falls = r.ground.at(x, z - 6.0).wet();
        if !falls && n % 2 != 0 {
            continue;
        }
        if !falls {
            cloud(r, source, [x, z + 26.0]);
            continue;
        }
        r.things.push(Thing {
            stand: Stand::Sight(Sight::Spray),
            x,
            z: z + 5.0,
            w: PIECE,
            d: 1.0,
            turn: 0.0,
            high: 8.0,
            source,
            lot: None,
        });
    }
}

fn cloud(r: &mut Raising<'_>, source: SourceId, at: V2) {
    r.things.push(Thing {
        stand: Stand::Sight(Sight::Cloud),
        x: at[0],
        z: at[1],
        w: PIECE,
        d: 1.0,
        turn: 0.0,
        high: 8.0,
        source,
        lot: None,
    });
}

/// Takes the ground away between the edge and the wall, but for the ledge.
fn empty(r: &mut Raising<'_>, edge: &Brow, wall: &Brow, ledge: Option<V2>) {
    let g = &mut r.ground;
    for i in 0..g.w {
        let x = g.x0 + (i as f32 + 0.5) * g.cell;
        let row = |z: f32| (((z - g.z0) / g.cell).max(0.0) as usize).min(g.h);
        for j in row(edge.at(x))..row(wall.at(x)) {
            let z = g.z0 + (j as f32 + 0.5) * g.cell;
            let rock = ledge.is_some_and(|[x0, z0]| {
                let d = [(x - x0) / LEDGE[0], (z - z0) / LEDGE[1]];
                d[1] > 0.0 && d[0] * d[0] + d[1] * d[1] < 1.0
            });
            g.kinds[j * g.w + i] = if rock { Kind::Rock } else { Kind::Air };
        }
    }
}

/// The Cliff Walk: from the foot of the wall to the inn, and from there to the edge above.
fn steps(
    r: &mut Raising<'_>,
    spots: &mut [Mark],
    [inn, house]: [usize; 2],
    ledge: V2,
    edge: &Brow,
    wall: &Brow,
) {
    let layout = r.layout;
    let ways: Vec<_> = layout
        .ways
        .iter()
        .filter(|w| w.kind == "cliff-walk")
        .collect();
    let ends = |w: &atlas::Shape| -> Vec<V2> {
        let ends = [w.points.first(), w.points.last()];
        ends.into_iter()
            .flatten()
            .map(|p| r.plan.ground(*p))
            .collect()
    };
    let mut all: Vec<V2> = ways.iter().flat_map(|w| ends(w)).collect();
    all.sort_by(|a, b| a[1].total_cmp(&b[1]));
    let (Some(way), Some(top), Some(foot)) = (ways.first(), all.first(), all.last()) else {
        return;
    };
    let (top, foot) = (*top, *foot);
    let source = r.item(
        Part::Ways,
        &way.id,
        &way.kind,
        way.name.as_deref(),
        &way.origin,
    );
    // The inn looks out over the edge of its ledge, away from the wall.
    let t = &mut r.things[house];
    t.turn = std::f32::consts::PI;
    if let Stand::Building(b) = &mut t.stand {
        b.door = 0;
    }
    let (at, deep) = ([t.x, t.z], t.d / 2.0);
    spots[inn].at = [at[0], at[1] + deep + 2.5];
    /// How deep the way into the rock is, and how far before it one is taken.
    const DEEP: f32 = 7.0;
    const LINE: f32 = 0.8;
    let gate = |r: &mut Raising<'_>, at: V2, south: f32| {
        r.things.push(Thing {
            stand: Stand::Sight(Sight::Porch),
            x: at[0],
            z: at[1] - south * DEEP / 2.0,
            w: 4.6,
            d: DEEP,
            turn: if south > 0.0 {
                std::f32::consts::PI
            } else {
                0.0
            },
            high: 4.2,
            source,
            lot: None,
        });
        // One is taken here, and comes out there.
        (
            [at[0], at[1] + south * LINE],
            [at[0], at[1] + south * 3.6],
            south,
        )
    };
    let below = gate(r, [foot[0], wall.at(foot[0]) + 9.0], 1.0);
    let down = gate(r, [ledge[0] + 19.0, ledge[1] + 7.0], 1.0);
    let up = gate(r, [ledge[0] - 19.0, ledge[1] + 7.0], 1.0);
    let above = gate(r, [top[0], edge.at(top[0]) - 12.0], -1.0);
    // Ground to stand on before each, and a way to the street.
    for (line, before, south) in [below, above] {
        let ahead = [before[0], before[1] + south * 4.0];
        r.lay_line(source, &[line, ahead], 5.0, Kind::Rock, &|k| {
            k != Kind::Rock
        });
        if let Some((street, ..)) = r.nearest_street(ahead) {
            r.lay_line(source, &[ahead, street], 1.6, Kind::Lane, &|k| {
                !k.wet() && k.country()
            });
        }
    }
    let names = [spots[inn].name.clone(), city(r, foot), city(r, top)];
    for (from, to, kind, name) in [
        (below, down, "stairs-up", &names[0]),
        (down, below, "stairs-down", &names[1]),
        (up, above, "stairs-up", &names[2]),
        (above, up, "stairs-down", &names[0]),
    ] {
        let whole = if kind == "stairs-up" { UP } else { DOWN };
        r.passages.push(Passage {
            kind,
            name: name.clone(),
            at: from.0,
            way: [0.0, -from.2],
            half: 1.7,
            to: (
                to.1,
                if to.2 > 0.0 {
                    std::f32::consts::PI
                } else {
                    0.0
                },
            ),
            // The inn is half way.
            hours: whole / 2.0,
            source,
        });
    }
    debug_assert!(gap(below.0, above.0) > 100.0);
}

/// Where a visitor to such a city starts: on the street from which one sees the falls best.
pub(crate) fn view(r: &Raising<'_>, solids: &Solids) -> Option<(V2, f32)> {
    /// How near one wants to be, and how much of the way there has to be open.
    const NEAR: f32 = 170.0;
    const OPEN: u8 = 30;
    let falls: Vec<V2> = (r.things.iter())
        .filter(|t| t.stand == Stand::Sight(Sight::Falls { far: true }))
        .map(|t| [t.x, t.z])
        .collect();
    let mut best: Option<(f32, V2, f32)> = None;
    for s in r.streets.iter().filter(|s| s.is_street()) {
        walk(&s.line, 8.0, |p, _, _| {
            let near = |a: &&V2, b: &&V2| gap(**a, p).total_cmp(&gap(**b, p));
            let Some(to) = falls.iter().filter(|f| f[1] < p[1]).min_by(near) else {
                return;
            };
            let far = gap(p, *to);
            let score = (far - NEAR).abs();
            if best.is_some_and(|b| b.0 < score) || !r.ground.at(p[0], p[1]).walkable() {
                return;
            }
            let open = (0..OPEN)
                .all(|n| solids.clear(along(p, *to, (f32::from(n) * 5.0 / far).min(1.0)), 2.5));
            if open {
                best = Some((score, p, (to[0] - p[0]).atan2(p[1] - to[1])));
            }
        });
    }
    best.map(|(_, p, yaw)| (p, yaw))
}

/// What the half of the city is called that a spot is in.
fn city(r: &Raising<'_>, p: V2) -> String {
    let levels = r.layout.districts.iter().filter(|d| d.kind == "level");
    levels
        .min_by(|a, b| {
            let far = |d: &atlas::Shape| {
                let ways = d.points.iter().map(|q| gap(r.plan.ground(*q), p));
                ways.fold(f32::MAX, f32::min)
            };
            far(a).total_cmp(&far(b))
        })
        .and_then(|d| d.name.clone())
        .unwrap_or_default()
}
