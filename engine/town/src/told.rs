//! Rooms whose walls the Atlas has told: what their walls, floors and ceilings look like, and where they have a window or a
//! door (`surfaces`, `openings` and `posts` of `models/places/<view>.json`).
//!
//! The outlines of the rooms are in `drafts/sides.json`. Every side of an outline becomes a wall that looks into its room,
//! and what lies between two rooms is how thick the wall is. A window or a door is a hole in it with a model of the Atlas
//! in it. Where the Atlas has none, a wall is closed. A door between two rooms opens for whoever comes near ([`Leaf`]);
//! those to the street stay shut, because one is outside as soon as one walks through.

use crate::chart::Chart;
use crate::furniture::Look;
use crate::geometry::{V2, along as between, dot, gap, inside, length, middle, nearest_on, sub};
use crate::insides::{Storey, To};
use crate::models::{self, Shape, Standing};
use crate::people::Person;
use crate::raise::Raising;
use crate::solid::Solid;
use crate::thing::{Source, SourceId, Stand, Thing};
use crate::wells::Step;
use atlas::{Chamber, Gap, Opening, Origin, Placed, Skin, Things};
use std::sync::Arc;

/// How deep a hole in an outer wall is, up to what one sees through it.
const OUTER: f32 = 0.3;
/// How thick a wall is where no room is on its other side.
const THICK: f32 = 0.28;
/// From a ceiling up to the floor over it.
pub const BETWEEN: f32 = 0.33;
/// How far a frame stands out of its wall.
const PROUD: f32 = 0.02;

/// What a surface is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Made {
    /// Smooth: plaster, or paint.
    Plaster,
    /// Boards.
    Planks,
    /// Small tiles.
    Tiles,
    /// Slabs of stone.
    Stone,
}

/// What is painted all over a surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Print {
    /// A flower on every tile.
    Flowers,
    /// Fish.
    Fish,
}

/// A surface: what it is made of, its colour, and what is painted on it in which other colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Coat {
    /// What it is made of.
    pub made: Made,
    /// Its colour.
    pub colour: [u8; 3],
    /// What is painted on it.
    pub print: Option<(Print, [u8; 3])>,
}

impl Coat {
    fn of(skin: &Skin) -> Coat {
        Coat {
            made: match skin.look.as_str() {
                "planks" | "wood" => Made::Planks,
                "tiles" => Made::Tiles,
                "stone" => Made::Stone,
                // A word that nobody here knows is a smooth surface of its colour.
                _ => Made::Plaster,
            },
            colour: skin.colour.0,
            print: skin.pattern.as_ref().and_then(|p| {
                let what = match p.what.as_str() {
                    "flowers" => Print::Flowers,
                    "fish" => Print::Fish,
                    _ => return None,
                };
                Some((what, p.colour.0))
            }),
        }
    }
}

/// Which part of a room it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// A piece of a wall. The front of its thing looks into the room.
    Wall,
    /// A piece of the floor.
    Floor,
    /// A piece of the ceiling.
    Ceiling,
    /// The edge of a hole between two floors: from the ceiling of the lower one up to the floor of the other.
    Rim,
}

/// A hole in the middle of a piece of wall that is as wide as it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hole {
    /// How far over the floor it begins, and how high it is from there.
    pub up: f32,
    /// How high it is.
    pub high: f32,
    /// How much of that is a round top.
    pub arch: f32,
    /// How far it goes into the wall.
    pub deep: f32,
    /// Does one see the sky through it?
    pub sky: bool,
    /// What one steps on in it, for a door.
    pub sill: Option<Coat>,
}

/// One piece of a room's shell, by the number in [`Stand::Wall`] or [`Stand::Face`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Face {
    /// Which part it is.
    pub part: Part,
    /// What it looks like.
    pub coat: Coat,
    /// The skirting at the foot of a wall: how high it is, and its colour.
    pub skirting: Option<(f32, [u8; 3])>,
    /// The hole in a wall.
    pub hole: Option<Hole>,
    /// The corners of a piece of a floor or a ceiling that isn't an oblong, from its middle: the two in front from left to
    /// right, and the two behind them from right to left.
    pub corners: Option<[V2; 4]>,
}

/// How much of a model stands in a room.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fit {
    /// All of it.
    Whole,
    /// A door without what opens: that is a [`Leaf`].
    Frame,
    /// A window without its glass.
    Window,
}

/// The part of a door that opens.
#[derive(Debug, Clone, Copy)]
pub struct Leaf {
    /// The door. Its front looks into the room that it opens into.
    pub door: Thing,
    /// The number of its model.
    pub model: u16,
    /// Does it swing both ways?
    pub both: bool,
}

/// What a room has beside its things when the Atlas has told its walls.
#[derive(Debug, Clone, Default)]
pub struct Inner {
    /// Its walls, floors and ceilings.
    pub faces: Vec<Face>,
    /// The doors in it that open.
    pub leaves: Vec<Leaf>,
    /// The guards who stand in it, by who they are, as `folk.json` calls them.
    pub posts: Vec<(String, Person)>,
}

/// One side of a room's outline, in metres on its floor.
struct Edge {
    /// Where it begins, which way it goes, one metre long, and how long it is.
    from: V2,
    way: V2,
    long: f32,
    /// Which way its wall looks: into the room.
    looks: V2,
}

impl Edge {
    fn all(area: &[V2]) -> Vec<Edge> {
        let sides = area.iter().zip(area.iter().cycle().skip(1));
        let edges = sides.filter_map(|(p, q)| {
            let long = gap(*p, *q);
            if long < 0.02 {
                return None;
            }
            let way = sub(*q, *p).map(|v| v / long);
            let looks = [-way[1], way[0]];
            let beside = [0, 1].map(|i| (p[i] + q[i]) / 2.0 + looks[i] * 0.02);
            let looks = if inside(area, beside) {
                looks
            } else {
                looks.map(|v| -v)
            };
            Some(Edge {
                from: *p,
                way,
                long,
                looks,
            })
        });
        edges.collect()
    }

    /// A spot this far along it and this far behind its wall's face.
    fn spot(&self, along: f32, behind: f32) -> V2 {
        [0, 1].map(|i| self.from[i] + self.way[i] * along - self.looks[i] * behind)
    }

    /// How far along it something is, and how far behind its face.
    fn place(&self, m: V2) -> (f32, f32) {
        let d = sub(m, self.from);
        (dot(d, self.way), -dot(d, self.looks))
    }

    /// How far something along it reaches to the right and to the back, that is this wide and this deep.
    fn reach(&self, wide: f32, deep: f32) -> V2 {
        [0, 1].map(|i| (self.way[i].abs() * wide + self.looks[i].abs() * deep) / 2.0)
    }
}

/// Where a window or a door is in a round wall: its middle, and which way it looks.
#[derive(Clone, Copy)]
struct Niche {
    at: V2,
    looks: V2,
}

/// An outline with a straight piece in it for every window and every door that lies over a bend of a round wall. `wide`
/// has where each of them is and how wide. One that lies in a straight wall changes nothing, and has no niche.
fn straightened(area: &[V2], wide: &[(V2, f32)]) -> (Vec<V2>, Vec<Option<Niche>>) {
    /// A bend this sharp is a corner, by how much of a metre one still goes on in the same way.
    const SHARP: f32 = 0.85;
    let mut area = area.to_vec();
    let niches = wide.iter().map(|(at, wide)| {
        let half = wide / 2.0;
        let edges = Edge::all(&area);
        let near = |e: &Edge| {
            let (along, _) = e.place(*at);
            gap(e.spot(along.clamp(0.0, e.long), 0.0), *at)
        };
        let k = (0..edges.len()).min_by(|a, b| near(&edges[*a]).total_cmp(&near(&edges[*b])))?;
        let along = edges[k].place(*at).0;
        if along >= half - 0.01 && along <= edges[k].long - half + 0.01 {
            return None;
        }
        // The whole piece of round wall between two corners, or all around from the other side.
        let count = edges.len();
        let edge = |n: usize| &edges[n % count];
        let goes_on = |n: usize| dot(edge(n).way, edge(n + 1).way) > SHARP;
        let mut first = k + count;
        while first > k + count.div_ceil(2) && goes_on(first - 1) {
            first -= 1;
        }
        let mut last = k + count;
        while last + 1 < first + count && goes_on(last) {
            last += 1;
        }
        let mut wall: Vec<V2> = (first..=last).map(|n| edge(n).from).collect();
        wall.push(edge(last).spot(edge(last).long, 0.0));
        let before: f32 = (first..k + count).map(|n| edge(n).long).sum();
        let long = length(&wall);
        let on = |far: f32| {
            let mut left = far.clamp(0.0, long);
            for s in wall.windows(2) {
                let piece = gap(s[0], s[1]);
                if left <= piece {
                    return between(s[0], s[1], left / piece);
                }
                left -= piece;
            }
            wall[wall.len() - 1]
        };
        // A little farther along the bends than straight across.
        let mut ends = [0.0; 2];
        let mut reach = half;
        for _ in 0..8 {
            let room = (long - 2.0 * reach).max(0.0);
            let from = (before + along - reach).clamp(0.0, room);
            ends = [from, from + 2.0 * reach];
            reach *= 2.0 * half / gap(on(ends[0]), on(ends[1])).max(0.1);
        }
        // What lies before the straight piece, it, and what lies behind it.
        let far: Vec<f32> = (1..=wall.len()).map(|n| length(&wall[..n])).collect();
        let these = |holds: &dyn Fn(f32) -> bool| -> Vec<V2> {
            let all = wall.iter().zip(&far).filter(|(_, far)| holds(**far));
            all.map(|(p, _)| *p).collect()
        };
        let mut next = these(&|v| v < ends[0] - 0.01);
        next.extend(ends.map(on));
        next.extend(these(&|v| v > ends[1] + 0.01));
        // The rest of the outline, after this wall.
        next.extend((last + 2..first + count).map(|n| edge(n).from));
        area = next;
        let middle = between(on(ends[0]), on(ends[1]), 0.5);
        let flat = Edge::all(&area).into_iter();
        let flat = flat.min_by(|a, b| {
            let far = |e: &Edge| gap(e.spot(e.long / 2.0, 0.0), middle);
            far(a).total_cmp(&far(b))
        })?;
        Some(Niche {
            at: middle,
            looks: flat.looks,
        })
    });
    let niches = niches.collect();
    (area, niches)
}

/// An outline without the holes in it, in pieces with four corners. Each has its near and its far side across, from left
/// to right and back.
fn pieces(area: &[V2], holes: &[Vec<V2>]) -> Vec<[V2; 4]> {
    let holds = |p: V2| inside(area, p) && !holes.iter().any(|h| inside(h, p));
    let sides = |a: &[V2]| -> Vec<[V2; 2]> {
        let next = a.iter().cycle().skip(1);
        a.iter().zip(next).map(|(p, q)| [*p, *q]).collect()
    };
    let outer = sides(area);
    let inner: Vec<[V2; 2]> = holes.iter().flat_map(|h| sides(h)).collect();
    let mut lines: Vec<f32> = outer.iter().chain(&inner).map(|s| s[0][1]).collect();
    // And where the edge of a hole meets the wall.
    for (a, b) in outer.iter().flat_map(|a| inner.iter().map(move |b| (a, b))) {
        let (d, e) = (sub(a[1], a[0]), sub(b[1], b[0]));
        let cross = d[0] * e[1] - d[1] * e[0];
        let from = sub(b[0], a[0]);
        let t = (from[0] * e[1] - from[1] * e[0]) / cross;
        let u = (from[0] * d[1] - from[1] * d[0]) / cross;
        if cross.abs() > 1e-6 && (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
            lines.push(a[0][1] + d[1] * t);
        }
    }
    lines.sort_by(f32::total_cmp);
    lines.dedup_by(|a, b| (*a - *b).abs() < 0.01);
    let mut found = vec![];
    for z in lines.windows(2) {
        let v = (z[0] + z[1]) / 2.0;
        let all = outer.iter().chain(&inner);
        let over = all.filter(|s| (s[0][1] > v) != (s[1][1] > v));
        let at = |s: &[V2; 2], z: f32| {
            let t = (z - s[0][1]) / (s[1][1] - s[0][1]);
            s[0][0] + (s[1][0] - s[0][0]) * t.clamp(0.0, 1.0)
        };
        let mut across: Vec<[f32; 3]> = over.map(|s| [v, z[0], z[1]].map(|z| at(s, z))).collect();
        across.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let mut begin: Option<[f32; 3]> = None;
        for (k, a) in across.iter().enumerate() {
            let next = across.get(k + 1);
            if next.is_some_and(|n| holds([(a[0] + n[0]) / 2.0, v])) {
                begin.get_or_insert(*a);
            } else if let Some(b) = begin.take() {
                found.push([[b[1], z[0]], [a[1], z[0]], [a[2], z[1]], [b[2], z[1]]]);
            }
        }
    }
    found
}

/// Has the Atlas told the walls of this floor?
pub(crate) fn has(things: Option<&Things>) -> bool {
    things.is_some_and(|t| !t.surfaces.is_empty())
}

/// The hole in the floor over a view, and the view that it is in.
pub(crate) fn above<'a>(r: &Raising<'a>, view: &str) -> Option<(&'a str, &'a Gap)> {
    let all = r.country.things.values();
    all.flat_map(|t| t.holes.iter().map(|g| (t.view.as_str(), g)))
        .find(|(_, g)| g.below.view == view)
}

/// The number of a model among those of the town, which it gets here if it has none yet.
fn model(r: &mut Raising<'_>, kind: &str, id: &str) -> Option<(u16, Arc<Shape>)> {
    let shape = r.country.models.get(id)?.clone();
    let known = r.models.iter().position(|m| m.shape.id == id && !m.row);
    let n = known.unwrap_or_else(|| {
        r.models.push(Standing {
            kind: kind.into(),
            shape: shape.clone(),
            row: false,
        });
        r.models.len() - 1
    });
    Some((n as u16, shape))
}

/// A line of the file, as the source of what it lays.
fn source(
    r: &mut Raising<'_>,
    (id, label): (&str, String),
    (line, basis, words): (u32, &str, &str),
    view: &str,
    rule: &'static str,
) -> SourceId {
    r.add_source(Source {
        part: None,
        item: id.into(),
        label,
        origin: Origin {
            line,
            basis: basis.into(),
            source: words.into(),
        },
        rule: Some(rule),
        file: Some(format!("models/places/{view}.json").into()),
    })
}

/// Raises the walls, the floors and the ceilings of every room of a floor. Says where its doors to the street are.
pub(crate) fn shell(
    r: &mut Raising<'_>,
    s: &mut Storey,
    things: &Things,
    chart: &Chart,
    rooms: &[&Chamber],
    floor: &str,
) -> Vec<(To, V2)> {
    let view = chart.view.as_str();
    let place = |p: V2| {
        [0, 1].map(|i| {
            let far = p[i] - chart.middle[0][i];
            chart.unit[i].map_or(0.0, |unit| far * unit)
        })
    };
    let mut niches: Vec<(&str, Niche)> = vec![];
    let areas: Vec<Vec<V2>> = rooms
        .iter()
        .map(|c| {
            let area: Vec<V2> = c.area.iter().map(|p| place(*p)).collect();
            let outer = |o: &&Opening| o.rooms.len() == 1 && o.rooms[0] == c.id;
            let own: Vec<&Opening> = things.openings.iter().filter(outer).collect();
            let wide = own
                .iter()
                .map(|o| (place(o.at.map(|v| v as f32)), o.size[0]));
            let (area, found) = straightened(&area, &wide.collect::<Vec<_>>());
            let found = own.iter().zip(found);
            niches.extend(found.filter_map(|(o, n)| Some((o.id.as_str(), n?))));
            area
        })
        .collect();
    let mut sources: Vec<(String, SourceId)> = vec![];
    for skin in &things.surfaces {
        let origin = (skin.line, skin.basis.as_str(), skin.source.as_str());
        let label = (skin.id.as_str(), format!("{}, {floor}", skin.part));
        let rule = "how its boards, its tiles and its pictures are drawn";
        sources.push((skin.id.clone(), source(r, label, origin, view, rule)));
    }
    let lies = |skin: &Skin| sources.iter().find(|(id, _)| *id == skin.id).map(|s| s.1);
    // Where the floor is open here, and where the ceiling is, because the floor over it is.
    let corners = |g: &Gap| g.area.iter().map(|p| place(*p)).collect::<Vec<V2>>();
    let open: Vec<Vec<V2>> = things.holes.iter().map(corners).collect();
    let above = above(r, view).map(|(_, g)| corners(g));
    let above: Vec<Vec<V2>> = above.into_iter().collect();
    let mut out = vec![];
    for (c, area) in rooms.iter().zip(&areas) {
        let of = |part: &str| things.surface(&c.id, part);
        let high = of("ceiling").and_then(|s| s.high).unwrap_or(s.base.high);
        let mut level = |part: Part, skin: Option<&Skin>| {
            let Some(skin) = skin else { return };
            let face = Face {
                part,
                coat: Coat::of(skin),
                skirting: None,
                hole: None,
                corners: None,
            };
            let n = s.face(face);
            let own = lies(skin).unwrap_or(s.base.source);
            let holes = if part == Part::Floor { &open } else { &above };
            for q in pieces(area, holes) {
                let m = middle(&q);
                let far = |i: usize| {
                    let all = q.iter().map(|p| p[i]);
                    all.fold([f32::MAX, f32::MIN], |a, v| [a[0].min(v), a[1].max(v)])
                };
                let [w, d] = [far(0), far(1)].map(|e| e[1] - e[0]);
                let straight = (q[0][0] - q[3][0]).abs().max((q[1][0] - q[2][0]).abs()) < 0.005;
                let n = if straight {
                    n
                } else {
                    let corners = Some(q.map(|p| sub(p, m)));
                    s.face(Face { corners, ..face })
                };
                s.stand_of(Stand::Face(n), m, [w, d, high], To::Front, own);
            }
        };
        level(Part::Floor, of("floor"));
        level(Part::Ceiling, of("ceiling"));
        let Some(walls) = of("walls") else { continue };
        let own = lies(walls).unwrap_or(s.base.source);
        let plain = Face {
            part: Part::Wall,
            coat: Coat::of(walls),
            skirting: of("skirting").map(|k| (k.high.unwrap_or(0.1), k.colour.0)),
            hole: None,
            corners: None,
        };
        let closed = s.face(plain);
        let rim = above.iter().filter(|h| inside(area, middle(h)));
        for e in rim.flat_map(|h| Edge::all(h)) {
            let n = s.face(Face {
                part: Part::Rim,
                skirting: None,
                ..plain
            });
            let m = e.spot(e.long / 2.0, 0.0);
            s.stand_to(Stand::Face(n), m, [e.long, 0.0, high], e.looks, own);
        }
        for e in Edge::all(area) {
            // The wall is as thick as the way to the next room, half of it for each.
            let next = areas
                .iter()
                .filter(|a| *a != area)
                .flat_map(|a| Edge::all(a));
            let far = next
                .filter(|o| dot(o.looks, e.looks) < -0.99)
                .filter(|o| {
                    let ends = [0.0, o.long].map(|v| e.place(o.spot(v, 0.0)).0);
                    ends[0].min(ends[1]) < e.long - 0.05 && ends[0].max(ends[1]) > 0.05
                })
                .map(|o| e.place(o.from).1)
                .filter(|far| (0.05..2.0).contains(far))
                .fold(f32::MAX, f32::min);
            let thick = (far / 2.0).min(THICK);
            // Under a hole that reaches over the wall it goes on up to the floor there.
            let over = e.spot(e.long / 2.0, -0.01);
            let high = if above.iter().any(|h| inside(h, over)) {
                high + BETWEEN
            } else {
                high
            };
            let mut holes: Vec<(f32, f32, &Opening)> = things
                .openings
                .iter()
                .filter(|o| o.rooms.contains(&c.id))
                .filter_map(|o| {
                    let niche = niches.iter().find(|(id, _)| *id == o.id).map(|n| n.1);
                    let at = niche.map_or_else(|| place(o.at.map(|v| v as f32)), |n| n.at);
                    let (along, behind) = e.place(at);
                    let here = along > 0.0 && along < e.long && (-0.1..1.0).contains(&behind);
                    let its = niche.is_none_or(|n| dot(n.looks, e.looks) > 0.999);
                    (here && its).then_some((along, behind, o))
                })
                .collect();
            holes.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut at = 0.0;
            for (along, behind, o) in holes {
                let half = o.size[0] / 2.0;
                let outer = o.rooms.len() < 2;
                s.closed(&e, [at, along - half], [thick, high], closed, own);
                at = along + half;
                let door = o.kind == "door";
                let n = s.face(Face {
                    hole: Some(Hole {
                        up: o.up,
                        high: o.size[1].min(high - o.up),
                        arch: o.arch,
                        deep: if outer { OUTER } else { behind.max(0.05) },
                        sky: !door,
                        sill: of("floor").filter(|_| door).map(Coat::of),
                    }),
                    ..plain
                });
                let m = e.spot(along, thick / 2.0);
                // One walks through an inner door. In front of all others the wall goes on.
                let stand = if door && !outer {
                    Stand::Face(n)
                } else {
                    Stand::Wall(n)
                };
                s.stand_to(stand, m, [2.0 * half, thick, high], e.looks, own);
                if door {
                    let reach = e.reach(2.0 * half, 2.6);
                    s.keep_free(e.spot(along, -1.3), reach);
                }
                if door && outer && o.door.is_some() {
                    out.push((To::nearest(e.looks.map(|v| -v)), e.spot(along, 0.0)));
                }
            }
            s.closed(&e, [at, e.long], [thick, high], closed, own);
        }
    }
    for o in &things.openings {
        let niche = niches.iter().find(|(id, _)| *id == o.id).map(|n| n.1);
        fit(r, s, o, view, (chart, niche), floor);
    }
    for p in &things.posts {
        let turn = s.base.turn + p.faces.to_radians();
        let person = Person {
            at: chart.spot(p.at),
            way: [turn.sin(), -turn.cos()],
            look: 0,
            step: false,
            stays: true,
            build: Default::default(),
        };
        s.inner.posts.push((p.guard.clone(), person));
    }
    out
}

impl Storey {
    /// A closed piece of a wall, from one spot of its edge to another.
    fn closed(
        &mut self,
        e: &Edge,
        [from, to]: [f32; 2],
        [thick, high]: [f32; 2],
        face: u16,
        source: SourceId,
    ) {
        if to - from > 0.001 {
            let m = e.spot((from + to) / 2.0, thick / 2.0);
            let size = [to - from, thick, high];
            self.stand_to(Stand::Wall(face), m, size, e.looks, source);
            self.keep_free(m, e.reach(to - from, thick));
        }
    }
}

/// Puts the model of a window or a door into its hole.
fn fit(
    r: &mut Raising<'_>,
    s: &mut Storey,
    o: &Opening,
    view: &str,
    (chart, niche): (&Chart, Option<Niche>),
    floor: &str,
) {
    let Some((n, _)) = model(r, &o.kind, &o.model) else {
        return;
    };
    let origin = (o.line, o.basis.as_str(), o.source.as_str());
    let label = (o.id.as_str(), format!("{}, {floor}", o.kind));
    let rule = "how far it stands out of its wall, and that it opens for whoever comes near";
    let own = source(r, label, origin, view, rule);
    let (turn, [x, z]) = match niche {
        Some(n) => (s.yaw(n.looks), s.at(n.at)),
        None => (chart.turn + o.faces.to_radians(), chart.spot(o.at)),
    };
    let (inner, door) = (o.rooms.len() > 1, o.kind == "door");
    // On the inside of an outer wall its front is flush with the wall.
    let back = if inner { 0.0 } else { o.size[2] / 2.0 - PROUD };
    let t = Thing {
        stand: Stand::Fitting {
            model: n,
            up: o.up,
            fit: match (door, inner) {
                (false, _) => Fit::Window,
                (true, true) => Fit::Frame,
                (true, false) => Fit::Whole,
            },
        },
        x: x - turn.sin() * back,
        z: z + turn.cos() * back,
        w: o.size[0],
        d: o.size[2],
        turn,
        high: o.size[1],
        source: own,
        lot: None,
    };
    if inner && door {
        s.inner.leaves.push(Leaf {
            door: t,
            model: n,
            both: o.model.contains("swing"),
        });
    }
    s.lay(t, &[]);
}

/// Hangs a lamp under a hole in the floor over it from the ceiling of that floor: "the floor over it is open, so its rod
/// goes up to the ceiling of the second floor" (the Atlas).
pub(crate) fn hang(r: &Raising<'_>, t: &mut Thing, placed: &Placed, view: &str) {
    let (Stand::Piece(piece), Some(at)) = (&mut t.stand, placed.at) else {
        return;
    };
    let Some((over, gap)) = above(r, view) else {
        return;
    };
    if placed.kind == "chandelier" && inside(&gap.area, at.map(|v| v as f32)) {
        let rise = r.sides.storey(view).unwrap_or(4.0);
        let next = r.country.things.get(over);
        let next = next.and_then(|t| t.surface(&gap.room, "ceiling")?.high);
        let long = rise + next.unwrap_or(rise - 0.3) - placed.up - t.high;
        piece.look = Look::LongRod((long * 10.0).round() as u8);
    }
}

/// Stands up a thing of the Atlas that has a model, as it is. Says whether there is one.
pub(crate) fn stand(
    r: &mut Raising<'_>,
    s: &mut Storey,
    placed: &Placed,
    piece: &Thing,
    view: &str,
) -> bool {
    let id = placed.model.as_deref();
    let Some((n, shape)) = id.and_then(|id| model(r, &placed.kind, id)) else {
        return false;
    };
    let t = Thing {
        stand: Stand::Fitting {
            model: n,
            up: placed.up,
            fit: Fit::Whole,
        },
        ..*piece
    };
    let bodies = models::bodies(&t, &shape);
    if placed.climbs {
        s.lay(t, &[]);
        s.steps.extend(bodies);
        return true;
    }
    // A lamp over one's head hangs from the ceiling. The Atlas has the lamp alone.
    let hangs = placed.kind == "lamp" && placed.up > 1.8;
    if let (true, Some(size), Stand::Piece(lamp)) = (hangs, placed.size, piece.stand) {
        let room = placed.room.as_deref().unwrap_or_default();
        let things = r.country.things.get(view);
        let ceiling = things.and_then(|t| t.surface(room, "ceiling")?.high);
        let foot = placed.up + size[1];
        s.lay(
            Thing {
                stand: Stand::Piece(crate::Piece {
                    look: Look::Rod,
                    up: foot,
                    colour: [0x4a, 0x38, 0x30],
                    ..lamp
                }),
                w: 0.03,
                d: 0.03,
                high: (ceiling.unwrap_or(s.base.high) - foot).max(0.0),
                ..*piece
            },
            &[],
        );
    }
    let low = |b: &Step| placed.up + b.up[0] < crate::furniture::HEAD;
    let bodies = bodies.iter().filter(|b| !placed.over && low(b));
    let solids: Vec<Solid> = bodies.map(|b| b.solid).collect();
    s.lay(t, &solids);
    true
}

impl crate::Room {
    /// The number of the Atlas's room that a spot is in, on a floor whose walls it has told.
    pub fn chamber_at(&self, p: V2) -> Option<usize> {
        if self.inner.faces.is_empty() {
            return None;
        }
        let chart = self.chart.as_ref()?;
        let id = chart.pin(p).room?;
        chart.rooms.iter().position(|(own, _)| *own == id)
    }

    /// Is something in this room of the floor, or in one of its walls?
    pub fn in_chamber(&self, n: usize, p: V2) -> bool {
        const WALLS: f32 = 0.7;
        let area = self.chart.as_ref().and_then(|c| {
            let corners = c.rooms.get(n)?.1.iter();
            Some(corners.map(|p| c.spot(p.map(f64::from))).collect())
        });
        area.is_none_or(|area: Vec<V2>| {
            let mut sides = area.iter().zip(area.iter().cycle().skip(1));
            let near = |(a, b): (&V2, &V2)| nearest_on(&[*a, *b], p).is_some_and(|n| n.1 < WALLS);
            inside(&area, p) || sides.any(near)
        })
    }
}
