//! Where every town lies on the land, and how the land comes up to it.
//!
//! Towns are as large as the Atlas measured them, and the land between them is smaller than its map says. Most have room
//! enough. Those few that would lie on each other move apart, which is this engine's own rule.

use crate::mountain::Front;
use crate::relief::{High, Relief, ease};
use crate::steps::{self, Tier};
use crate::{SCALE, Spot};
use atlas::Scenery;
use serde::{Deserialize, Serialize};
use town::{Drift, Kind, Town};

/// How much land there is at least between the grounds of two towns, in metres.
const APART: f64 = 300.0;
/// How far around a town the land still goes by what lies at its edge, in metres, where no other town is near.
const RING: f64 = 700.0;
/// How far apart two spots of an [`Edge`] are, in metres.
const STEP: f64 = 2.0;
/// How many metres higher or lower the land is where a town begins to lie on the side of a mountain, and where it does.
const GENTLE: [f64; 2] = [25.0, 70.0];
/// How far from the ground of such a town its slope begins, and how far on that has all of its ridges, in metres.
const FIRST: f64 = 12.0;
const CUT: f64 = 130.0;

/// Where a road leaves a town.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Gate {
    /// Where on the edge of its ground, in the town's own metres.
    pub at: Spot,
    /// The places that it leads to.
    pub leads: Vec<String>,
    /// A trail, and no road.
    pub trail: bool,
    /// Where a boat lies in the town, when it can go straight from there to the edge.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pier: Option<Spot>,
}

/// The country at the edge of a town's ground, all around it from the north west corner, clockwise.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Edge([Vec<Kind>; 4]);

impl Serialize for Edge {
    /// Four words like `12:5,30:3`: 12 steps of the kind 5, then 30 of the kind 3.
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let words = |side: &Vec<Kind>| {
            let runs = side.chunk_by(|a, b| a == b);
            let runs = runs.map(|r| format!("{}:{}", r.len(), r[0] as u8));
            runs.collect::<Vec<_>>().join(",")
        };
        self.0.each_ref().map(words).serialize(s)
    }
}

impl<'de> Deserialize<'de> for Edge {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Edge, D::Error> {
        let sides = <[String; 4]>::deserialize(d)?;
        let mut edge = Edge::default();
        for (side, words) in edge.0.iter_mut().zip(&sides) {
            for run in words.split(',').filter(|r| !r.is_empty()) {
                let read = || {
                    let (many, kind) = run.split_once(':')?;
                    let kind = Kind::ALL.get(kind.parse::<usize>().ok()?)?;
                    Some((many.parse::<usize>().ok()?.min(10_000), *kind))
                };
                let (many, kind) =
                    read().ok_or_else(|| serde::de::Error::custom(format!("{run} is no edge")))?;
                side.resize(side.len() + many, kind);
            }
        }
        Ok(edge)
    }
}

/// The cliff that a town lies above and below, in its own metres.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Step {
    /// Where its face is, from west to east. The high ground is north of it.
    pub line: Vec<Spot>,
    /// How high it is.
    pub high: f64,
}

impl Step {
    fn of(cliff: &town::Cliff) -> Step {
        let spots = cliff.line.iter().map(|p| p.map(f64::from));
        let mut line: Vec<Spot> = vec![];
        for p in spots {
            // A spot in the middle of a straight line says nothing.
            if let [.., a, b] = line[..]
                && ((b[0] - a[0]) * (p[1] - b[1]) - (b[1] - a[1]) * (p[0] - b[0])).abs() < 1.0
            {
                line.pop();
            }
            line.push(p.map(|v| (v * 100.0).round() / 100.0));
        }
        Step {
            line,
            high: f64::from(cliff.high),
        }
    }

    /// Its line, as far as this beyond both of its ends.
    fn wider(&self, by: f64) -> Vec<Spot> {
        let ends = (self.line.first(), self.line.last());
        let (Some(a), Some(b)) = ends else {
            return vec![];
        };
        let mut line = vec![[a[0] - by, a[1]]];
        line.extend(&self.line);
        line.push([b[0] + by, b[1]]);
        line
    }

    /// How far on top of it a spot is, in metres: less than nothing at its foot.
    fn over(&self, at: Spot) -> f64 {
        let line = self.wider(10_000.0);
        let (mut far, mut top) = (f64::INFINITY, false);
        for s in line.windows(2) {
            let d = [s[1][0] - s[0][0], s[1][1] - s[0][1]];
            let long = (d[0] * d[0] + d[1] * d[1]).max(1e-9);
            let off = [at[0] - s[0][0], at[1] - s[0][1]];
            let t = ((off[0] * d[0] + off[1] * d[1]) / long).clamp(0.0, 1.0);
            far = far.min((off[0] - d[0] * t).hypot(off[1] - d[1] * t));
            if off[0] >= 0.0 && at[0] < s[1][0] {
                top = off[1] < d[1] * off[0] / d[0];
            }
        }
        if top { far } else { -far }
    }
}

/// What the land has to know of a town that isn't raised yet. `inspect pack` works it out.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Site {
    /// Its id.
    pub id: String,
    /// Where the middle of its metres is on the world map, in pixels.
    pub at: Spot,
    /// The north west corner of its ground, in its own metres.
    pub low: Spot,
    /// The south east corner.
    pub high: Spot,
    /// What lies there all around.
    pub edge: Edge,
    /// Where its roads leave it.
    pub gates: Vec<Gate>,
    /// Where its boats do.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub docks: Vec<Gate>,
    /// The cliff that it lies above and below.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cliff: Option<Step>,
    /// It lies on the steps of a mountain, so nobody walks over its edge: one goes in by its gate.
    pub closed: bool,
    /// The front of the mountain that it lies inside of. Only the ground before that is open.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub front: Option<Front>,
    /// The steps of a town that is cut into a mountain, the lowest first. One flies over their edges.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub steps: Vec<Tier>,
}

impl Site {
    /// Measures a town that was raised.
    pub fn of(town: &Town) -> Site {
        let g = &town.ground;
        let low = [g.x0, g.z0].map(f64::from);
        let size = [g.w, g.h].map(|n| n as f64 * f64::from(g.cell));
        let high = [low[0] + size[0], low[1] + size[1]];
        let front = Front::of(town);
        let closed = town.plan.on_steps() || town.cave && front.is_none();
        let steps: Vec<Tier> = town.plan.ledges().iter().map(Tier::of).collect();
        let half = f64::from(g.cell) / 2.0;
        // Clockwise, and always half a cell inside.
        let side = |n: usize| -> Vec<Kind> {
            let long = size[n % 2];
            let spots = (0..=(long / STEP) as usize).map(|k| {
                let v = (k as f64 * STEP).min(long - half * 2.0) + half;
                match n {
                    0 => [low[0] + v, low[1] + half],
                    1 => [high[0] - half, low[1] + v],
                    2 => [low[0] + v, high[1] - half],
                    _ => [low[0] + half, low[1] + v],
                }
            });
            // A road that runs over the edge isn't what lies there.
            let kinds = spots.map(|p| g.at(p[0] as f32, p[1] as f32));
            let mut last = None;
            let mut kinds: Vec<Option<Kind>> = kinds
                .map(|k| {
                    last = match k {
                        Kind::Planks => last,
                        Kind::Shallows | Kind::Sewage | Kind::Spring => Some(Kind::Water),
                        Kind::Air => Some(Kind::Mountain),
                        // The foot of the mountain around a cavern lies in the same sand as its front.
                        Kind::Cliff if front.is_some() => Some(Kind::Desert),
                        _ if k.country() => Some(k),
                        _ => last,
                    };
                    last
                })
                .collect();
            // Those before the first one are like it.
            let first = kinds.iter().flatten().next().copied();
            for k in kinds.iter_mut().take_while(|k| k.is_none()) {
                *k = first.or(Some(Kind::Grass));
            }
            broad(kinds.into_iter().flatten().collect())
        };
        let gates = |boat: bool| -> Vec<Gate> {
            let ways = town.exits.iter().filter(|e| (e.kind == "boat") == boat);
            ways.map(|e| Gate {
                at: at_the_foot(&steps, town.gate(e).map(f64::from)),
                leads: e.leads.clone(),
                trail: e.kind == "trail" || e.kind == "lane",
                pier: boat.then(|| pier(town, e)).flatten(),
            })
            .collect()
        };
        Site {
            id: town.id.clone(),
            at: town.plan.middle_on_map(),
            low,
            high,
            edge: Edge([side(0), side(1), side(2), side(3)]),
            gates: gates(false),
            docks: gates(true),
            cliff: town.cliff.as_ref().map(Step::of),
            closed,
            front,
            steps,
        }
    }

    /// The part of its ground that lies under the sky: all of it, but for a town inside a mountain.
    pub fn open(&self) -> [Spot; 2] {
        let all = [self.low, self.high];
        self.front.map_or(all, |f| f.open(all))
    }

    /// Is there nothing but rock around it, so that one doesn't even fly out?
    pub fn sealed(&self) -> bool {
        self.closed && self.steps.is_empty()
    }

    fn middle(&self) -> Spot {
        [0, 1].map(|i| (self.low[i] + self.high[i]) / 2.0)
    }
}

/// The same way out, but where the foot of a mountain with steps is. The drawing of one has its gates farther out.
fn at_the_foot(steps: &[Tier], at: Spot) -> Spot {
    let far = at[0].hypot(at[1]).max(1e-6);
    steps
        .first()
        .map_or(at, |t| at.map(|v| v / far * (t.edge + 1.0)))
}

/// Where a boat lies in a town, when it can go straight from there to the edge.
fn pier(town: &Town, exit: &town::Mark) -> Option<Spot> {
    const EVERY: f32 = 6.0;
    let (from, to) = (exit.at, town.gate(exit));
    let long = (to[0] - from[0]).hypot(to[1] - from[1]);
    let many = (long / EVERY).ceil().max(1.0) as u16;
    let on = |n: u16| {
        let t = f32::from(n) / f32::from(many);
        let [x, z] = [0, 1].map(|i| from[i] + (to[i] - from[i]) * t);
        let kind = town.ground.at(x, z);
        kind.wet() || matches!(kind, Kind::Shallows | Kind::Planks)
    };
    // The Atlas marks the way to some docks from a street on, and some cross a pond first.
    let begins = (0..many).rev().find(|n| !on(*n)).map_or(0, |n| n + 1);
    (begins + 2 < many).then(|| {
        let t = (f32::from(begins) / f32::from(many)).min(1.0);
        [0, 1].map(|i| f64::from(from[i] + (to[i] - from[i]) * t))
    })
}

/// Leaves out what is only a few steps wide: a thread of it would run far into the land.
fn broad(mut side: Vec<Kind>) -> Vec<Kind> {
    const LEAST: usize = 9;
    let mut from = 0;
    while from < side.len() {
        let run = side[from..]
            .iter()
            .take_while(|k| **k == side[from])
            .count();
        if run < LEAST && (from > 0 || run < side.len()) {
            let like = if from > 0 { side[from - 1] } else { side[run] };
            side[from..from + run].fill(like);
        }
        from += run;
    }
    side
}

/// A town in its place on the land.
#[derive(Debug, Clone, PartialEq)]
pub struct Seat {
    /// The town.
    pub site: Site,
    /// Where the middle of its metres is on the land.
    pub at: Spot,
    /// How high it lies over the sea, in metres. The lower half of it, where it has two.
    pub level: f64,
    /// How far around it the land goes by it, in metres.
    pub ring: f64,
    /// Is there water at its edge? That goes on into the land, and has to be level there.
    pub(crate) wet: bool,
}

impl Seat {
    /// How far a spot of the land is from the town's ground, in metres: less than nothing inside of it. Of a town inside
    /// a mountain only the ground before that counts.
    pub fn off(&self, at: Spot) -> f64 {
        self.from(self.site.open(), at)
    }

    /// The same with the mountain that it lies inside of.
    pub fn beside(&self, at: Spot) -> f64 {
        self.from([self.site.low, self.site.high], at)
    }

    fn from(&self, [low, high]: [Spot; 2], at: Spot) -> f64 {
        let own = self.own(at);
        if !self.site.steps.is_empty() {
            return steps::off(&self.site.steps, own);
        }
        let out = [0, 1].map(|i| (low[i] - own[i]).max(own[i] - high[i]));
        if out[0] > 0.0 && out[1] > 0.0 {
            out[0].hypot(out[1])
        } else {
            out[0].max(out[1])
        }
    }

    /// A spot of the land in the town's own metres.
    pub fn own(&self, at: Spot) -> Spot {
        [at[0] - self.at[0], at[1] - self.at[1]]
    }

    /// The other way round.
    pub fn there(&self, own: Spot) -> Spot {
        [own[0] + self.at[0], own[1] + self.at[1]]
    }

    /// Finds out how high it lies. Whoever has water near is as high as that, so that its own water goes on in it. All
    /// others lie where the Atlas has them.
    pub(crate) fn settle(&mut self, relief: &Relief, scenery: &Scenery) {
        const EVERY: f64 = 40.0;
        const CLIFF: f64 = 30.0;
        if !self.site.steps.is_empty()
            && let Some(place) = relief.place(&self.site.id)
        {
            self.level = place;
            return;
        }
        let from = self.there([0, 1].map(|i| self.site.low[i] - self.ring));
        let size = [0, 1].map(|i| self.site.high[i] - self.site.low[i] + self.ring * 2.0);
        let steps = size.map(|v| (v / EVERY) as usize);
        let place = relief.place(&self.site.id);
        // A town at the foot of a cliff doesn't lie by the lake on top of it.
        let fits = |water: &f64| place.is_none_or(|place| (water - place).abs() < CLIFF);
        let mut nearest = (self.ring, None);
        for (i, j) in (0..=steps[1]).flat_map(|j| (0..=steps[0]).map(move |i| (i, j))) {
            let at = [from[0] + i as f64 * EVERY, from[1] + j as f64 * EVERY];
            let off = self.beside(at).max(0.0);
            if off < nearest.0
                && let Some(water) = relief.water(scenery, at).filter(fits)
            {
                nearest = (off, Some(water));
            }
        }
        // The upper half of a town by a cliff is as high as the lake beside it, where it has one.
        let lake = self.site.cliff.as_ref().and_then(|cliff| {
            let mut nearest = (self.ring, None);
            for (i, j) in (0..=steps[1]).flat_map(|j| (0..=steps[0]).map(move |i| (i, j))) {
                let at = [from[0] + i as f64 * EVERY, from[1] + j as f64 * EVERY];
                let off = self.beside(at).max(0.0);
                if off < nearest.0
                    && cliff.over(self.own(at)) > 0.0
                    && let Some(lake) = relief.lake(scenery, at)
                {
                    nearest = (off, Some(lake - cliff.high).filter(fits));
                }
            }
            nearest.1
        });
        let level = lake.or(nearest.1).or(place);
        self.level = level.unwrap_or_else(|| relief.at(scenery, self.at).all);
    }

    /// Is a step of its mountain this near to a spot, or the front of it?
    pub(crate) fn has_a_step_near(&self, at: Spot, reach: f64) -> bool {
        (!self.site.steps.is_empty() || self.site.front.is_some()) && self.off(at) < reach + 30.0
    }

    /// Is a spot before the foot of its mountain, and not up on it?
    pub fn at_the_foot(&self, at: Spot) -> bool {
        !steps::on_the_mountain(&self.site.steps, self.own(at))
    }

    /// How high the ground of the town is that lies nearest to a spot of the land.
    pub(crate) fn high(&self, at: Spot) -> f64 {
        /// How many metres a cliff is wide, as in the land around it.
        const WIDE: f64 = 32.0;
        let up = self.site.cliff.as_ref().map_or(0.0, |cliff| {
            cliff.high * ease(cliff.over(self.own(at)) / WIDE + 0.5)
        });
        self.level + up
    }

    /// The kind of ground around it that goes by its own edge: all of it right there, and less and less of it farther
    /// away. `off` is how far the borders wander here.
    pub(crate) fn about(&self, at: Spot, off: Spot, drift: &Drift) -> Option<Kind> {
        const PATCHES: f32 = 130.0;
        let away = self.beside(at);
        let rock = steps::kind(&self.site.steps, self.own(at));
        if rock.is_some() {
            return rock;
        }
        if let Some(front) = self.site.front.filter(|_| away <= 0.0) {
            return Some(front.kind(self.own(at)));
        }
        if away <= 0.0 && self.site.closed {
            return Some(if away < -30.0 {
                Kind::Mountain
            } else {
                Kind::Rock
            });
        }
        let part = away.max(0.0) / (self.ring / 2.0);
        if part >= 1.0 {
            return None;
        }
        let [_, chance] = drift.at(at[0] as f32 + 900.0, at[1] as f32, PATCHES);
        // Chance is hardly ever near 0 or 1.
        if f64::from((chance - 0.12) / 0.76).max(0.02) < part {
            return None;
        }
        // Right at the edge both have to be the same, so nothing wanders there. Farther out no border runs straight on.
        let wide = drift.at(at[0] as f32, at[1] as f32 + 500.0, 90.0);
        let k = (away / 40.0).clamp(0.0, 1.0);
        let far = (away * 1.3).min(260.0);
        let to = [0, 1].map(|i| at[i] + off[i] * k + (f64::from(wide[i]) - 0.5) * far);
        Some(self.edge(to))
    }

    /// What lies at the edge nearest to a spot.
    fn edge(&self, at: Spot) -> Kind {
        let (own, s) = (self.own(at), &self.site);
        let out = [
            s.low[1] - own[1],
            own[0] - s.high[0],
            own[1] - s.high[1],
            s.low[0] - own[0],
        ];
        let n = (0..4)
            .max_by(|a, b| out[*a].total_cmp(&out[*b]))
            .unwrap_or(0);
        let along = own[n % 2] - s.low[n % 2];
        let side = &s.edge.0[n];
        let i = (along.max(0.0) / STEP) as usize;
        side.get(i.min(side.len().saturating_sub(1)))
            .copied()
            .unwrap_or(Kind::Grass)
    }

    /// How high the ground is around it: level at first, and then as high as it would be without the town.
    pub(crate) fn level_with(&self, at: Spot, natural: High, relief: &Relief) -> f64 {
        if !self.site.steps.is_empty() {
            let natural = natural.all - self.level;
            return self.level + steps::height(&self.site.steps, self.own(at), at, natural, relief);
        }
        let away = self.beside(at);
        if away <= 0.0 {
            if let Some(front) = self.site.front.filter(|_| self.off(at) > 0.0) {
                let ground = [self.site.low, self.site.high];
                let hills = relief.hills(at, 90.0);
                return self.level + front.height(self.own(at), ground, hills);
            }
            return self.high(at);
        }
        // The slope begins now nearer and now farther, so that nobody sees that a town's ground has corners.
        let half = self.ring / 2.0;
        let level = half * (1.25 + 0.5 * relief.hills(at, 170.0));
        let own = self.high(at);
        // Where the mountain falls away or goes up behind the town, the land follows it from the first steps on.
        let plain = natural.all - natural.crags;
        let dry = if self.wet { 0.0 } else { 1.0 };
        let steep = dry * ease(((plain - own).abs() - GENTLE[0]) / (GENTLE[1] - GENTLE[0]));
        let begins = level + (FIRST - level) * steep;
        let sloped = own + (plain - own) * ease((away - begins) / (self.ring - begins));
        // That slope has its ridges and gullies soon.
        let cut = ease((away - begins) / (CUT + (self.ring - begins - CUT) * (1.0 - steep)));
        sloped + natural.crags * cut
    }
}

/// Puts every town where the map has it, and moves those apart that would lie on each other: the smaller one farther.
pub(crate) fn seat(sites: Vec<Site>) -> Vec<Seat> {
    let mut seats: Vec<Seat> = sites
        .into_iter()
        .map(|site| Seat {
            at: site.at.map(|v| v * SCALE),
            level: 0.0,
            ring: RING,
            wet: site.edge.0.iter().flatten().any(|k| k.wet()),
            site,
        })
        .collect();
    let half = |s: &Seat| [0, 1].map(|i| (s.site.high[i] - s.site.low[i]) / 2.0);
    let middle = |s: &Seat| s.there(s.site.middle());
    // How much land is between two towns, to the side or up and down the map.
    let between = |a: &Seat, b: &Seat| {
        let (p, q, m, n) = (middle(a), middle(b), half(a), half(b));
        [0, 1].map(|i| (p[i] - q[i]).abs() - m[i] - n[i])
    };
    for _ in 0..200 {
        let mut still = true;
        for i in 0..seats.len() {
            for j in i + 1..seats.len() {
                let gaps = between(&seats[i], &seats[j]);
                let k = usize::from(gaps[1] > gaps[0]);
                let missing = APART - gaps[k];
                if missing < 0.5 {
                    continue;
                }
                still = false;
                let light = [i, j].map(|n| {
                    let [w, h] = half(&seats[n]);
                    1.0 / (w * h)
                });
                let side = if middle(&seats[i])[k] < middle(&seats[j])[k] {
                    -1.0
                } else {
                    1.0
                };
                let whole = missing * side / (light[0] + light[1]);
                seats[i].at[k] += whole * light[0];
                seats[j].at[k] -= whole * light[1];
            }
        }
        if still {
            break;
        }
    }
    for i in 0..seats.len() {
        let others = (0..seats.len()).filter(|j| *j != i);
        let gaps = others.map(|j| {
            let [x, z] = between(&seats[i], &seats[j]);
            x.max(z)
        });
        let nearest = gaps.fold(f64::INFINITY, f64::min);
        seats[i].ring = RING.min(nearest / 2.0);
    }
    seats
}
