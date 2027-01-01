//! Waterfall, a city above and below a great cliff.
//!
//! "The waterfalls themselves are so big and tall that they create clouds over the entire region", and the Cliff Walk
//! beside them has 10,764 steps of 20 cm (the World Lore, City.md): that is 2,153 metres, which the Atlas has in its
//! layout of the city. The land is a tenth as high as on the Atlas, and so is this cliff.
//!
//! The Atlas draws the face of the cliff between the two halves of the city as a wide strip, seen from the front. Here one
//! stands on the ground, so there is one wall of rock between them: it runs along the edge of the upper city in the west,
//! past the inn half way up, and then along the back of the lower city in the east. Everything north of it is as high as
//! the upper city ([`Town::rise`](crate::Town::rise)), and everything south of it lies at its foot.
//!
//! The Atlas says where the city, the water, the elevators, the inn and the steps are. Where exactly the wall stands
//! between them is this engine's.

use crate::geometry::{V2, along, gap, walk};
use crate::ground::Kind;
use crate::passage::Passage;
use crate::raise::{Mark, Raising};
use crate::sights::Sight;
use crate::solid::Solids;
use crate::thing::{SourceId, Stand, Thing};
use atlas::Part;

/// Metres here for every metre that the Atlas has up and down. "Heights at about one to ten" (Deovandski, 2026-12-31, by
/// his yes to that proposal).
pub const TALL: f64 = 0.1;
/// How wide one piece of it is.
pub const PIECE: f32 = 24.0;
/// How far behind the lower city the wall stands, and how far the ground goes on before the edge of the upper one.
const BEHIND: f32 = 14.0;
const EDGE: f32 = 46.0;
/// How many metres south the wall goes at most in one to the east, where it changes from the one city to the other.
const SLANT: f32 = 1.2;
/// The ledge of the inn: half as wide as it is, and how far it reaches before the wall.
pub(crate) const LEDGE: V2 = [34.0, 46.0];
/// How much wider it is than what one can stand on, and how much wider still at the foot of the cliff.
const RIM: f32 = 1.15;
const FOOT: f32 = 1.3;
/// How far behind the face of the rock the high ground begins. The face itself is as rough as that.
pub(crate) const BACK: f32 = 8.0;
/// How far from the edge nobody goes.
const BRINK: f32 = 12.0;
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

/// The cliff that a town lies above and below.
#[derive(Debug, Clone, PartialEq)]
pub struct Cliff {
    /// Where its face is, from west to east. Everything north of that is the upper side.
    pub line: Vec<V2>,
    /// How high it is, in metres.
    pub high: f32,
    /// The ledge half way up: the middle of its back.
    pub ledge: Option<V2>,
    /// The ground of the town: west, north, east and south. The cliff goes on in the land, which has its own heights.
    ground: [f32; 4],
}

impl Cliff {
    /// Where the face is at an x. It is straight between two joints of its pieces.
    pub fn at(&self, x: f32) -> f32 {
        let n = (x / PIECE).floor();
        let [a, b] = [n, n + 1.0].map(|n| self.between(n * PIECE));
        a + (b - a) * (x / PIECE - n)
    }

    fn between(&self, x: f32) -> f32 {
        let n = self.line.partition_point(|p| p[0] <= x);
        let (Some(a), Some(b)) = (self.line.get(n.wrapping_sub(1)), self.line.get(n)) else {
            return self.line[n.min(self.line.len() - 1)][1];
        };
        a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0]).max(1e-3)
    }

    /// Up to where the high ground goes at an x.
    pub fn brink(&self, x: f32) -> f32 {
        self.at(x) - BACK
    }

    /// How far out on the ledge a spot is: 1 where one cannot stand any more. Nothing beside or behind it.
    fn on_ledge(&self, p: V2) -> Option<f32> {
        let [x0, z0] = self.ledge?;
        let d = [(p[0] - x0) / LEDGE[0], (p[1] - z0) / LEDGE[1]];
        (d[1] > 0.02).then(|| d[0].hypot(d[1]))
    }

    /// What counts as the ground for somebody who flies: right before the wall already the top of it, so that they get up
    /// there.
    pub fn under_wings(&self, p: V2) -> f32 {
        const BEFORE: f32 = 40.0;
        let rise = self.rise(p);
        let before = self.rise([p[0], p[1] - BACK - BEFORE]);
        if rise < before { before } else { rise }
    }

    /// How near one is to the edge of the high ground or to that of the ledge, for whoever is up there: 1 right beside it,
    /// and nothing from so far away that one doesn't see over it.
    pub fn overlooks(&self, p: V2) -> f32 {
        const NEAR: [f32; 2] = [15.0, 90.0];
        let rise = self.rise(p);
        if rise <= 0.0 {
            return 0.0;
        }
        if rise < self.high {
            return 1.0;
        }
        let off = self.brink(p[0]) - p[1];
        ((NEAR[1] - off) / (NEAR[1] - NEAR[0])).clamp(0.0, 1.0)
    }

    /// How high the ledge is.
    pub fn half(&self) -> f32 {
        self.high / 2.0
    }

    /// How much higher the ground is at a spot than at the foot of the cliff.
    pub fn rise(&self, p: V2) -> f32 {
        let [west, north, east, south] = self.ground;
        if p[0] < west || p[0] > east || p[1] < north || p[1] > south {
            return 0.0;
        }
        if p[1] < self.brink(p[0]) {
            self.high
        } else if self.on_ledge(p).is_some_and(|d| d < RIM) {
            self.half()
        } else {
            0.0
        }
    }

    /// The high ground, as four corners from the north west clockwise for every piece of it: level, and up to the face.
    /// Large ones, where nothing but that is near.
    pub fn tops(&self) -> impl Iterator<Item = ([V2; 4], f32)> {
        /// How many pieces of the face are as wide as a large one.
        const MANY: u8 = 4;
        let [west, north, east, _] = self.ground;
        let wide = PIECE * f32::from(MANY);
        let first = (west / wide).floor() as i32;
        let last = (east / wide).ceil() as i32;
        let pieces = (first..last).flat_map(move |n| {
            let x = move |k: u8| (n as f32 * wide + f32::from(k) * PIECE).clamp(west, east);
            let least = (0..=MANY).map(|k| self.at(x(k))).fold(f32::MAX, f32::min);
            let rows = ((least - north) / wide).floor().max(0.0);
            let to = north + rows * wide;
            let squares = (0..rows as u16).map(move |j| {
                let [a, b] = [j, j + 1].map(|j| north + f32::from(j) * wide);
                let [w, e] = [x(0), x(MANY)];
                [[w, a], [e, a], [e, b], [w, b]]
            });
            let edge = (0..MANY).flat_map(move |k| {
                let [w, e] = [x(k), x(k + 1)];
                let (at, half) = (|x: f32| self.at(x), |x: f32| (to + self.at(x)) / 2.0);
                [
                    [[w, to], [e, to], [e, half(e)], [w, half(w)]],
                    [[w, half(w)], [e, half(e)], [e, at(e)], [w, at(w)]],
                ]
            });
            squares.chain(edge).map(|corners| (corners, self.high))
        });
        let half = self.half();
        pieces.chain(self.ledge.into_iter().flat_map(move |[x0, z0]| {
            let wide = LEDGE[0] * RIM;
            let back = [[-wide, -BACK], [wide, -BACK], [wide, 0.0], [-wide, 0.0]];
            let round = (0..Self::SIDES).map(move |k| {
                let [a, b] = [k, k + 1].map(|k| {
                    let way = std::f32::consts::PI * f32::from(k) / f32::from(Self::SIDES);
                    let (s, c) = way.sin_cos();
                    [x0 - c * wide, z0 + s * LEDGE[1] * RIM]
                });
                ([[x0, z0], b, a, [x0, z0]], half)
            });
            round.chain([(back.map(|[x, z]| [x0 + x, z0 + z]), half)])
        }))
    }

    /// In how many sides the ledge goes round.
    pub const SIDES: u8 = 14;

    /// How far behind its face the high ground begins that one stands on.
    pub const BACK: f32 = BACK;

    /// How much narrower the rock under the ledge is at its top than at its foot.
    pub const NARROWER: f32 = RIM / FOOT;
}

/// Raises the cliff of a city whose two halves are joined by elevators.
pub(crate) fn raise(r: &mut Raising<'_>, spots: &mut [Mark]) {
    let layout = r.layout;
    let levels: Vec<(Vec<V2>, f64)> = layout
        .districts
        .iter()
        .filter(|d| d.kind == "level")
        .filter_map(|d| {
            let area = d.points.iter().map(|p| r.plan.ground(*p)).collect();
            Some((area, d.height?))
        })
        .collect();
    let [(upper, top), (lower, foot)] = &levels[..] else {
        return;
    };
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
        "the Atlas draws the cliff from the front: here it is one wall, over the lower city and under the upper one",
    );
    let inn = spots.iter().position(|m| {
        let (x, z) = (m.at[0], m.at[1]);
        z > edge.at(x) + 60.0 && z < wall.at(x) - 60.0
    });
    let house = inn.and_then(|n| {
        let of = spots[n].source;
        r.things.iter().position(|t| t.source == of)
    });
    let ledge = house.map(|n| [r.things[n].x, r.things[n].z - 17.0]);
    let cliff = Cliff {
        line: face_line(r, &edge, &wall, ledge),
        high: ((top - foot) * TALL) as f32,
        ledge,
        ground: r.ground.oblong([0.0; 2]),
    };
    face(r, source, &cliff);
    mist(r, source, &cliff);
    bare(r, &edge, &wall, &cliff);
    // Nobody climbs the rock: the steps are a way through it now, and no path.
    r.streets.retain(|s| s.kind != "cliff-walk");
    if let (Some(inn), Some(house), Some(at)) = (inn, house, ledge) {
        steps(r, spots, [inn, house], at, &cliff);
    }
    r.cliff = Some(cliff);
}

/// The face of the cliff: the edge of the upper city, as far as that goes, then past the back of the ledge, and from there
/// on the wall behind the lower city.
fn face_line(r: &Raising<'_>, edge: &Brow, wall: &Brow, ledge: Option<V2>) -> Vec<V2> {
    /// The face is as far behind the ledge as it is rough.
    const ROUGH: f32 = 6.0;
    let (west, wide) = across(r);
    let many = (wide / PIECE).ceil() as u16;
    let level = LEDGE[0] + PIECE;
    let spot = |n: u16| {
        let x = west + f32::from(n) * PIECE;
        let (edge, wall) = (edge.at(x), wall.at(x));
        let Some([x0, z0]) = ledge else {
            return [x, (edge + wall) / 2.0];
        };
        // Straight behind the ledge, and on a slant from there to both cities.
        let off = (x - x0).signum() * ((x - x0).abs() - level).max(0.0);
        [x, (z0 - ROUGH + off * SLANT).clamp(edge.min(wall), wall)]
    };
    (0..=many).map(spot).collect()
}

/// From where in the west, and how far, a line of pieces goes. They begin at whole numbers of pieces, so that the painter
/// can count them.
fn across(r: &Raising<'_>) -> (f32, f32) {
    let west = (r.ground.x0 / PIECE).floor() * PIECE;
    (west, r.ground.x0 + r.ground.w as f32 * r.ground.cell - west)
}

/// Stands up the wall of rock, with a fall wherever the map has water, and the rock that carries the ledge.
fn face(r: &mut Raising<'_>, source: SourceId, cliff: &Cliff) {
    let (west, wide) = across(r);
    let mut stand = |sight, [x, z]: V2, w: f32, turn: f32, high: f32| {
        r.things.push(Thing {
            stand: Stand::Sight(sight),
            x,
            z,
            w,
            d: 6.0,
            turn,
            high,
            source,
            lot: None,
        });
    };
    for n in 0..(wide / PIECE).ceil() as u16 {
        let x = west + f32::from(n) * PIECE;
        let [a, b] = [x, x + PIECE].map(|x| cliff.at(x));
        let m = [x + PIECE / 2.0, (a + b) / 2.0];
        let falls = [-10.0, 0.0, 14.0]
            .iter()
            .all(|off| r.ground.at(m[0], m[1] + off).wet());
        // A little longer than its share, so that nobody looks through between two of them.
        let long = PIECE.hypot(b - a) + 0.4;
        let sight = if falls { Sight::Falls } else { Sight::Face };
        stand(sight, m, long, (b - a).atan2(PIECE), cliff.high);
    }
    let [west, _, east, _] = cliff.ground;
    for x in [west + 0.05, east - 0.05] {
        stand(Sight::CliffEnd, [x, cliff.at(x)], 1.0, 0.0, cliff.high);
    }
    if let Some([x0, z0]) = cliff.ledge {
        let [half, deep] = LEDGE.map(|v| v * FOOT);
        r.things.push(Thing {
            stand: Stand::Sight(Sight::Buttress),
            x: x0,
            z: z0 + deep / 2.0,
            w: half * 2.0,
            d: deep,
            turn: 0.0,
            high: cliff.half(),
            source,
            lot: None,
        });
    }
}

/// The spray where the water goes over the edge, and the clouds that drift by before the upper half of the wall.
fn mist(r: &mut Raising<'_>, source: SourceId, cliff: &Cliff) {
    /// How far below the edge the clouds are.
    const BELOW: f32 = 26.0;
    let (west, wide) = across(r);
    for n in 0..(wide / PIECE) as u16 {
        let x = west + (f32::from(n) + 0.5) * PIECE;
        let z = cliff.brink(x) - 2.0;
        if !r.ground.at(x, z).wet() {
            if n % 2 == 0 {
                cloud(r, source, [x, cliff.at(x) + 26.0], cliff.high - BELOW);
            }
            continue;
        }
        r.things.push(Thing {
            stand: Stand::Sight(Sight::Spray),
            x,
            z,
            w: PIECE,
            d: 1.0,
            turn: 0.0,
            high: 8.0,
            source,
            lot: None,
        });
    }
}

/// A cloud whose lower side is so high.
fn cloud(r: &mut Raising<'_>, source: SourceId, at: V2, high: f32) {
    r.things.push(Thing {
        stand: Stand::Sight(Sight::Cloud),
        x: at[0],
        z: at[1],
        w: PIECE,
        d: 1.0,
        turn: 0.0,
        high,
        source,
        lot: None,
    });
}

/// What the map has as a wide face of rock between the two cities is level ground above and below the wall. Nobody goes
/// near the edge, or through the rock.
fn bare(r: &mut Raising<'_>, edge: &Brow, wall: &Brow, cliff: &Cliff) {
    let g = &mut r.ground;
    for n in 0..g.kinds.len() {
        let [x, z] = g.spot(n);
        let face = cliff.at(x);
        let kind = g.kinds[n];
        let on = cliff.on_ledge([x, z]);
        g.kinds[n] = if on.is_some_and(|d| d < 1.0) {
            Kind::Rock
        } else if on.is_some_and(|d| d < FOOT + 0.1)
            || z > face - BRINK && z < face + BACK && !kind.wet()
        {
            Kind::Cliff
        } else if kind == Kind::Cliff && z > edge.at(x).min(face) - EDGE && z < wall.at(x).max(face)
        {
            Kind::Rock
        } else {
            kind
        };
    }
}

/// The Cliff Walk: from the foot of the wall to the inn, and from there to the edge above.
fn steps(
    r: &mut Raising<'_>,
    spots: &mut [Mark],
    [inn, house]: [usize; 2],
    ledge: V2,
    cliff: &Cliff,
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
    // The Atlas has its way up to the foot of the rock too.
    let begins = ledge[1] + LEDGE[1] * FOOT + 16.0;
    let mut path: Vec<V2> = (ways.iter())
        .flat_map(|w| w.points.iter().map(|p| r.plan.ground(*p)))
        .filter(|p| p[1] > begins)
        .collect();
    path.sort_by(|a, b| a[1].total_cmp(&b[1]));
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
    let below = gate(r, [ledge[0], begins - 9.0], 1.0);
    let down = gate(r, [ledge[0] + 19.0, ledge[1] + 7.0], 1.0);
    let up = gate(r, [ledge[0] - 19.0, ledge[1] + 7.0], 1.0);
    let above = gate(r, [top[0], cliff.at(top[0]) - BRINK - DEEP], -1.0);
    // Ground to stand on before each, and a way to the street.
    for (line, before, south, path) in [
        (below.0, below.1, below.2, &path[..]),
        (above.0, above.1, above.2, &[]),
    ] {
        let ahead = [before[0], before[1] + south * 4.0];
        r.lay_line(source, &[line, ahead], 5.0, Kind::Rock, &|k| {
            k != Kind::Rock
        });
        let mut line = vec![ahead];
        line.extend(path);
        if let Some((street, ..)) = r.nearest_street(line[line.len() - 1]) {
            line.push(street);
            r.lay_line(source, &line, 1.6, Kind::Lane, &|k| !k.wet() && k.country());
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
    /// How near one wants to be, so that one sees the whole cliff over the houses, and how much of the way there has to be
    /// open.
    const NEAR: f32 = 640.0;
    const OPEN: u8 = 30;
    let falls: Vec<V2> = (r.things.iter())
        .filter(|t| t.stand == Stand::Sight(Sight::Falls))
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
