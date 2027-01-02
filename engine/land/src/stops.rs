//! What stands beside the roads: a signpost and a campfire at every circle, the road inns, and the Sunpathing Towers.
//!
//! From the Atlas: where the circles, the inns and the towers are, where every road leads and how many days that takes,
//! and that "there is a campfire along every road on land, free for anyone" (World Lore, Economy.md). This engine's own,
//! until the Atlas has it: that a signpost stands there too, what all of it looks like, and on which side of the road it
//! is.

use crate::trips::Station;
use crate::ways::{Link, Near, Way, beside, gap};
use crate::{Land, SCALE, Spot};
use atlas::{End, Scenery};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use town::{Kind, ROAD_INN, Sight, Solid, Stand, Thing, road_inn};

/// How long a board of a signpost is, so many metres for each letter, how high, and how high the lowest one hangs.
const LETTER: f32 = 0.24;
/// How high a signpost is.
const POST: f32 = 3.6;
/// How far a circle's post stands from its middle at least, and how far from there its fire is.
const BY: f64 = 6.0;
const FIRE: f64 = 7.0;

/// A house or a tower that stands beside a road, outside of every town.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Stop {
    /// Its id on the world map.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// Where it is, in pixels of the map. On the land, in metres.
    pub at: Spot,
    /// The circle it belongs to.
    pub by: u32,
    /// Is it one of the seven towers? Otherwise it is an inn.
    pub tower: bool,
}

/// Where one gets to by a road that leaves a circle.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Goal {
    /// The id of the place.
    pub to: String,
    /// Its name.
    pub name: String,
    /// How many days it is.
    pub days: u32,
    /// Which road that is: where it goes to first.
    pub by: End,
}

/// A board of a signpost.
#[derive(Debug, Clone, PartialEq)]
pub struct Board {
    /// What is written there.
    pub goal: Goal,
    /// Which way it points: how far it is turned from the east, clockwise.
    pub turn: f32,
    /// How high its middle is.
    pub up: f32,
    /// How long it is.
    pub long: f32,
}

/// Something that stands on the land.
#[derive(Debug, Clone, PartialEq)]
pub struct Built {
    /// Where.
    pub at: Spot,
    /// What: its own `x` and `z` are counted from there.
    pub things: Vec<Thing>,
    /// The boards on it, for a signpost.
    pub boards: Vec<Board>,
    /// How far around it the ground is level, in metres.
    pub level: f64,
    /// How high that ground is over the sea.
    pub high: f64,
    /// Where one goes from here, for a Shared Wagon.
    pub station: Option<Station>,
}

/// How far beyond that the ground turns into what it was.
const SLOPE: f64 = 20.0;

impl Built {
    /// Nothing changes the ground farther away than this, in metres.
    pub const REACH: f64 = 13.0 + SLOPE;

    /// The height of the ground at a spot that would be so high without it.
    pub(crate) fn levels(&self, at: Spot, high: f64) -> f64 {
        let t = (1.0 - (gap(self.at, at) - self.level) / SLOPE).clamp(0.0, 1.0);
        high + (self.high - high) * t * t * (3.0 - 2.0 * t)
    }

    /// How far around its middle no tree stands.
    pub(crate) fn room(&self) -> f64 {
        self.level * 0.8 + 1.5
    }

    /// Everything of it that one bumps into, counted from [`Built::at`], and how high that is.
    pub fn solids(&self) -> impl Iterator<Item = (Solid, f32)> {
        self.things
            .iter()
            .filter_map(|t| Some((Solid::of(t)?, t.high)))
    }
}

/// The number of days from every circle, by every road that leaves it: the next place with a name, and the next city when
/// that is another one. A road between two circles costs a day.
pub fn goals(
    links: &[Link],
    circles: impl IntoIterator<Item = u32>,
    named: &BTreeMap<String, (String, bool)>,
) -> BTreeMap<u32, Vec<Goal>> {
    let mut to: BTreeMap<String, Vec<&End>> = BTreeMap::new();
    let key = |e: &End| match e {
        End::Circle(n) => format!("circle {n}"),
        End::Place(id) => id.clone(),
    };
    for l in links {
        for [a, b] in [[0, 1], [1, 0]] {
            to.entry(key(&l.ends[a])).or_default().push(&l.ends[b]);
        }
    }
    let none = vec![];
    let from = |e: &End| to.get(&key(e)).unwrap_or(&none);
    let along = |circle: u32, first: &End| {
        // The fewest days first, and nobody goes back through where they stand.
        let mut seen = vec![End::Circle(circle)];
        let mut now = vec![first.clone()];
        let mut days = 0;
        let mut found: Vec<Goal> = vec![];
        while !now.is_empty() && days < 40 {
            let (mut next, mut k) = (vec![], 0);
            while k < now.len() {
                let end = now[k].clone();
                k += 1;
                if seen.contains(&end) {
                    continue;
                }
                seen.push(end.clone());
                match &end {
                    // One gets to a circle at the end of a day.
                    End::Circle(_) => next.extend(from(&end).iter().map(|e| (*e).clone())),
                    End::Place(id) => {
                        if let Some((name, city)) = named.get(id)
                            && (*city || found.is_empty())
                        {
                            found.push(Goal {
                                to: id.clone(),
                                name: name.clone(),
                                days,
                                by: first.clone(),
                            });
                            if *city {
                                return found;
                            }
                        }
                        now.extend(from(&end).iter().map(|e| (*e).clone()));
                    }
                }
            }
            now = next;
            days += 1;
        }
        found
    };
    let of = |n: u32| {
        let mut ways: Vec<&End> = from(&End::Circle(n)).to_vec();
        ways.dedup();
        let mut all: Vec<Goal> = vec![];
        for g in ways.iter().flat_map(|e| along(n, e)) {
            // By the shortest way only.
            match all.iter_mut().find(|o| o.to == g.to) {
                Some(o) if o.days > g.days => *o = g,
                Some(_) => {}
                None => all.push(g),
            }
        }
        all
    };
    circles.into_iter().map(|n| (n, of(n))).collect()
}

fn signpost() -> Thing {
    Thing {
        stand: Stand::Sight(Sight::Signpost),
        x: 0.0,
        z: 0.0,
        w: 0.3,
        d: 0.3,
        turn: 0.0,
        high: POST,
        source: 0,
        lot: None,
    }
}

/// The way that something looks which faces a spot: its front is to the north before it is turned.
fn facing(from: Spot, to: Spot) -> f32 {
    (to[0] - from[0]).atan2(from[1] - to[1]) as f32
}

impl Land {
    /// Puts the inns and the towers on the land: where the map has them, or right beside that where the ground is more
    /// level. From then on they count in metres.
    pub(crate) fn settle(&self, scenery: &Scenery, stops: Vec<Stop>) -> Vec<Stop> {
        /// How far it may be moved, and how many metres of that are worth a metre less of a slope.
        const FAR: usize = 10;
        const STEP: f64 = 14.0;
        const WORTH: f64 = 12.0;
        let slope = |at: Spot| {
            let high = [[-14.0, 0.0], [14.0, 0.0], [0.0, -14.0], [0.0, 14.0]]
                .map(|d| self.bare(scenery, [at[0] + d[0], at[1] + d[1]]));
            let [low, top] =
                [f64::min, f64::max].map(|f| high.into_iter().reduce(f).unwrap_or(0.0));
            top - low
        };
        let wet = |at: Spot| {
            let about: Vec<_> = self.about(at, 0.0).collect();
            self.wild(scenery, &about, at).wet()
        };
        let settled = |s: Stop| {
            let at = beside(&self.seats, s.at.map(|v| v * SCALE));
            let rings = (1..=FAR).flat_map(|r| {
                (0..16).map(move |n| {
                    let a = f64::from(n) / 16.0 * std::f64::consts::TAU;
                    let r = r as f64 * STEP;
                    [at[0] + a.cos() * r, at[1] + a.sin() * r]
                })
            });
            let cost = |p: &Spot| slope(*p) * WORTH + gap(*p, at);
            let dry = rings.filter(|p| !wet(*p));
            let dry = dry.filter(|p| self.about(*p, 0.0).all(|s| s.beside(*p) > 30.0));
            let best = (!wet(at)).then_some(at).into_iter().chain(dry);
            let best = best.min_by(|a, b| cost(a).total_cmp(&cost(b)));
            Stop {
                at: best.unwrap_or(at),
                ..s
            }
        };
        stops.into_iter().map(settled).collect()
    }

    /// Puts up everything that stands beside the roads.
    pub(crate) fn build(
        &self,
        scenery: &Scenery,
        mut goals: BTreeMap<u32, Vec<Goal>>,
    ) -> Vec<Built> {
        let mut all = vec![];
        for s in &self.stops {
            let at = s.at;
            // Its door is where the way from its circle ends.
            let to = |w: &&Way| matches!(&w.ends[1], End::Place(id) if *id == s.id);
            let way = self.ways.iter().find(to);
            let turn = way.map_or(0.0, |w| facing(at, w.at(w.long() - 6.0).0));
            let things = if s.tower {
                vec![Thing {
                    stand: Stand::Sight(Sight::SignalTower),
                    w: 6.0,
                    d: 6.0,
                    high: 17.0,
                    turn,
                    ..signpost()
                }]
            } else {
                let about: Vec<_> = self.about(at, 0.0).collect();
                road_inn(&s.name, turn, self.wild(scenery, &about, at).wet())
            };
            all.push(Built {
                high: self.bare(scenery, at),
                at,
                things,
                boards: vec![],
                station: None,
                level: if s.tower { 8.0 } else { 13.0 },
            });
        }
        for (station, at, along) in self.stations() {
            let about: Vec<_> = self.about(at, 0.0).collect();
            // Not in a lake, nor in the way of another road.
            let near = Near::new(&self.ways, at, 12.0);
            let clear = (near.all()).all(|w| w.nearest(at).0 > w.half + 1.5);
            if !clear || self.wild(scenery, &about, at).wet() {
                continue;
            }
            all.push(Built {
                high: self.bare(scenery, at),
                at,
                things: vec![Thing {
                    stand: Stand::Sight(Sight::SharedWagon),
                    w: 2.3,
                    d: 11.4,
                    high: 3.3,
                    turn: along[0].atan2(-along[1]) as f32,
                    ..signpost()
                }],
                boards: vec![],
                station: Some(station),
                level: 7.0,
            });
        }
        let waiting: Vec<Spot> = all.iter().map(|b| b.at).collect();
        let waits = |at: Spot, room: f64| waiting.iter().any(|w| gap(*w, at) < room);
        for c in &self.circles {
            let ways: Vec<(&Way, bool)> = self
                .ways
                .iter()
                .flat_map(|w| [(w, false), (w, true)])
                .filter(|(w, last)| w.ends[usize::from(*last)] == End::Circle(c.id))
                .collect();
            if ways.is_empty() {
                continue;
            }
            let out = |(w, last): &(&Way, bool)| {
                let far = 30.0_f64.min(w.long());
                let (to, _) = w.at(if *last { w.long() - far } else { far });
                (to[1] - c.at[1]).atan2(to[0] - c.at[0])
            };
            let near = Near::new(&self.ways, c.at, 60.0);
            let about: Vec<_> = self.about(c.at, 60.0).collect();
            // Dry ground beside the road, as near as there is.
            let free = |at: Spot, room: f64| {
                let off = near
                    .nearest(at)
                    .map_or(f64::INFINITY, |(o, _, w)| o - w.half);
                let kind = self.wild(scenery, &about, at);
                off > room
                    && kind.walkable()
                    && !kind.wet()
                    && !about.iter().any(|s| s.beside(at) < 4.0)
            };
            let ring = |r: f64| {
                (0..24).map(move |n| {
                    let a = f64::from(n) / 24.0 * std::f64::consts::TAU;
                    [c.at[0] + a.cos() * r, c.at[1] + a.sin() * r]
                })
            };
            let find = |from: f64, room: f64, fits: &dyn Fn(Spot) -> bool| {
                let far = (0..8).map(|n| from + f64::from(n) * 2.0);
                far.flat_map(ring).find(|at| free(*at, room) && fits(*at))
            };
            let post = find(BY, 1.5, &|q| !waits(q, 7.0));
            // On a pier there is only the edge of the planks.
            let edge = || {
                let spots = (0..12).flat_map(|n| {
                    let ways = ways.iter();
                    ways.flat_map(move |(w, last)| [-1.0, 1.0].map(|side| (*w, *last, side, n)))
                });
                let mut spots = spots.map(|(w, last, side, n)| {
                    let far = (BY + f64::from(n) * 2.0).min(w.long());
                    let (to, way) = w.at(if last { w.long() - far } else { far });
                    let side = side * (w.half - 0.15);
                    [to[0] - way[1] * side, to[1] + way[0] * side]
                });
                // Not on the planks of another road.
                let apart = |at: &Spot| near.nearest(*at).is_some_and(|(o, _, w)| o > w.half - 0.3);
                spots.find(apart)
            };
            let Some(at) = post.or_else(edge) else {
                continue;
            };
            let mut boards: Vec<Board> = vec![];
            for g in goals.remove(&c.id).unwrap_or_default() {
                let way = ways.iter().find(|(w, l)| w.ends[usize::from(!*l)] == g.by);
                let Some(way) = way else { continue };
                boards.push(Board {
                    turn: out(way) as f32,
                    up: POST - 0.35 - 0.46 * boards.len() as f32,
                    long: g.name.chars().count() as f32 * LETTER + 0.45,
                    goal: g,
                });
                if boards.len() == 6 {
                    break;
                }
            }
            if !boards.is_empty() {
                all.push(Built {
                    high: self.bare(scenery, at),
                    at,
                    things: vec![signpost()],
                    boards,
                    station: None,
                    level: 2.0,
                });
            }
            let fire = find(BY, 4.0, &|q| gap(q, at) > FIRE && !waits(q, 11.0));
            if let Some(at) = fire {
                all.push(Built {
                    high: self.bare(scenery, at),
                    at,
                    things: vec![Thing {
                        stand: Stand::Sight(Sight::Campfire),
                        w: 1.6,
                        d: 1.6,
                        high: 1.0,
                        ..signpost()
                    }],
                    boards: vec![],
                    station: None,
                    level: 5.0,
                });
            }
        }
        all
    }

    /// How high the ground would be if nothing stood there.
    fn bare(&self, scenery: &Scenery, at: Spot) -> f64 {
        let about: Vec<_> = self.about(at, 0.0).collect();
        self.high(scenery, &about, at)
    }

    /// What stands within so many metres of a spot.
    pub fn built(&self, at: Spot, reach: f64) -> impl Iterator<Item = &Built> {
        let near = move |b: &&Built| (0..2).all(|i| (b.at[i] - at[i]).abs() < reach);
        self.built.iter().filter(near)
    }

    /// Everything that stands beside the roads.
    pub fn all_built(&self) -> &[Built] {
        &self.built
    }
}

/// No trodden place is wider than this, from its middle.
pub(crate) const TRODDEN: f64 = 9.5;

/// Is there a trodden place around it, and not grass?
pub(crate) fn trodden(built: &Built, at: Spot, wild: Kind) -> Kind {
    let far = gap(built.at, at);
    let camp = !built.boards.is_empty() || built.things.len() == 1;
    let wide = if camp {
        3.2
    } else {
        f64::from(ROAD_INN[0]) * 0.62
    };
    if far < wide && wild.country() && !wild.wet() {
        Kind::Lane
    } else {
        wild
    }
}
