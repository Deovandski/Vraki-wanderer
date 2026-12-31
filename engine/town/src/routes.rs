//! Where people and wagons go along a street: the same line for everybody who goes there, without a corner that they jump
//! over, around what stands in the way, and with an end where they can turn.
//!
//! A street is a line with bends, and nobody walks in its middle. Whoever keeps some metres to one side of it would jump
//! wherever it bends, and would have to disappear wherever something stands there. So a [`Route`] is worked out once for
//! each street, while the town is raised.

use crate::geometry::{V2, along, gap};
use crate::ground::Ground;
use crate::solid::{Solid, Solids};

/// How far apart the places are at which a street is looked at.
const STEP: f32 = 0.75;
/// How far apart the lines are that one can choose from there, and so how far one goes to a side with every step.
const SIDE: f32 = 0.5;
/// A stretch shorter than this is no way for anybody.
const LEAST: f32 = 5.0;

/// A line that one goes along at an even pace.
#[derive(Debug, Clone)]
pub(crate) struct Route {
    points: Vec<V2>,
    /// Which way it goes at each point.
    ways: Vec<V2>,
    /// How far each point is from the first.
    far: Vec<f32>,
}

impl Route {
    fn new(points: Vec<V2>) -> Option<Route> {
        // A point nearly on the last one says nothing about the way.
        let mut kept: Vec<V2> = Vec::with_capacity(points.len());
        for p in points {
            if kept.last().is_none_or(|q| gap(*q, p) > 0.05) {
                kept.push(p);
            }
        }
        if kept.len() < 2 {
            return None;
        }
        let mut far = vec![0.0];
        for s in kept.windows(2) {
            far.push(far[far.len() - 1] + gap(s[0], s[1]));
        }
        let last = kept.len() - 1;
        let ways = (0..=last).map(|n| toward(kept[n.saturating_sub(1)], kept[(n + 1).min(last)]));
        Some(Route {
            ways: ways.collect(),
            points: kept,
            far,
        })
    }

    /// How long it is.
    pub fn long(&self) -> f32 {
        self.far[self.far.len() - 1]
    }

    /// Where one is after so many metres, and which way it goes there.
    pub fn spot(&self, on: f32) -> (V2, V2) {
        let on = on.clamp(0.0, self.long());
        let n = self.far.partition_point(|f| *f <= on);
        let n = n.clamp(1, self.points.len() - 1);
        let part = (on - self.far[n - 1]) / (self.far[n] - self.far[n - 1]);
        let at = along(self.points[n - 1], self.points[n], part);
        (
            at,
            toward([0.0; 2], along(self.ways[n - 1], self.ways[n], part)),
        )
    }

    /// The same for a round: after its end it begins again.
    pub fn around(&self, on: f32) -> (V2, V2) {
        self.spot(on.rem_euclid(self.long()))
    }
}

/// The way from one spot to another, one metre long.
fn toward(a: V2, b: V2) -> V2 {
    let long = gap(a, b);
    if long < 1e-4 {
        return [0.0, 1.0];
    }
    [(b[0] - a[0]) / long, (b[1] - a[1]) / long]
}

/// A street, looked at step by step.
struct Steps {
    /// Its middle, and the way to its right side.
    middle: Vec<(V2, V2)>,
}

impl Steps {
    fn of(line: &[V2], long: f32) -> Steps {
        /// So far before and behind one looks to know which way the street goes.
        const AHEAD: f32 = 3.0;
        const STEPS: usize = (AHEAD / STEP) as usize;
        let mut at: Vec<V2> = Vec::with_capacity((long / STEP) as usize + 1);
        // Along the line once, and not from its beginning for every step.
        let mut gone = 0.0;
        for s in line.windows(2) {
            let end = gone + gap(s[0], s[1]);
            while at.len() as f32 * STEP < end {
                let on = at.len() as f32 * STEP - gone;
                at.push(along(s[0], s[1], on / (end - gone)));
            }
            gone = end;
        }
        let last = at.len().saturating_sub(1);
        let steps = at.iter().enumerate().map(|(n, m)| {
            let way = toward(at[n.saturating_sub(STEPS)], at[(n + STEPS).min(last)]);
            (*m, [-way[1], way[0]])
        });
        Steps {
            middle: steps.collect(),
        }
    }

    fn at(&self, n: usize, side: f32) -> V2 {
        let (m, right) = self.middle[n];
        [m[0] + right[0] * side, m[1] + right[1] * side]
    }

    /// Where there is room, on lines beside each other from one side of the street to another.
    fn room(&self, [low, high]: [f32; 2], street: &Street<'_>, body: f32) -> Room {
        let lanes = (((high - low) / SIDE).max(0.0) as usize + 1).min(usize::from(u8::MAX));
        let (middle, half) = ((low + high) / 2.0, (high - low) / 2.0);
        let mut open = Vec::with_capacity(lanes * self.middle.len());
        // What is anywhere near a step is looked up once for all of its lines.
        let mut near: Vec<Solid> = vec![];
        for n in 0..self.middle.len() {
            near.clear();
            let m = self.at(n, middle);
            let reach = half + SIDE + body;
            near.extend(street.solids.near(m, reach).filter(|s| {
                let (at, r) = s.reach();
                gap(at, m) < r + reach
            }));
            open.extend((0..lanes).map(|l| {
                let p = self.at(n, low + l as f32 * SIDE);
                street.ground.at(p[0], p[1]).walkable()
                    && near.iter().all(|s| s.push_out(p, body).is_none())
            }));
        }
        Room { low, lanes, open }
    }

    /// The line through some of the steps, without going back where the inner side of a bend is short.
    fn line(&self, first: usize, sides: &[f32]) -> Vec<V2> {
        let mut line: Vec<V2> = vec![];
        for (n, side) in sides.iter().enumerate() {
            let p = self.at(first + n, *side);
            let right = self.middle[first + n].1;
            let on = |q: &V2| (p[0] - q[0]) * right[1] - (p[1] - q[1]) * right[0];
            if line.last().is_none_or(|q| on(q) > 0.15) {
                line.push(p);
            }
        }
        line
    }
}

/// Where there is room in a street: on so many lines beside each other, step after step.
struct Room {
    low: f32,
    lanes: usize,
    open: Vec<bool>,
}

impl Room {
    fn side(&self, lane: usize) -> f32 {
        self.low + lane as f32 * SIDE
    }

    /// The nearest way to a line `want` metres to the right of the middle, for every stretch where there is one: from which
    /// step on, and how far to the side at each.
    fn stretches(&self, want: f32) -> Vec<(usize, Vec<f32>)> {
        /// Straight on is a little better than from side to side.
        const ASIDE: f32 = 0.1;
        let lanes = self.lanes;
        let mut found = vec![];
        let mut first = 0;
        // What the best way to each line costs so far, and for every step the line of the step before that it comes from.
        let mut costs = vec![f32::INFINITY; lanes];
        let mut now = costs.clone();
        let mut came: Vec<u8> = Vec::with_capacity(self.open.len());
        let far: Vec<f32> = (0..lanes).map(|l| (self.side(l) - want).abs()).collect();
        for (n, open) in self.open.chunks(lanes).enumerate() {
            let mut any = false;
            let step = came.len();
            for l in 0..lanes {
                let (mut best, mut from) = (costs[l], l);
                if l > 0 && costs[l - 1] + ASIDE < best {
                    (best, from) = (costs[l - 1] + ASIDE, l - 1);
                }
                if l + 1 < lanes && costs[l + 1] + ASIDE < best {
                    (best, from) = (costs[l + 1] + ASIDE, l + 1);
                }
                now[l] = if open[l] {
                    best + far[l]
                } else {
                    f32::INFINITY
                };
                any |= now[l] < f32::INFINITY;
                came.push(from as u8);
            }
            if !any {
                // Nobody gets on from the step before. Here begins another stretch, if there is room at all.
                came.truncate(step);
                found.extend(self.back(&costs, &came).map(|s| (first, s)));
                came.clear();
                first = n;
                for l in 0..lanes {
                    now[l] = if open[l] { far[l] } else { f32::INFINITY };
                }
                if open.contains(&true) {
                    came.extend((0..lanes).map(|l| l as u8));
                }
            }
            std::mem::swap(&mut costs, &mut now);
        }
        found.extend(self.back(&costs, &came).map(|s| (first, s)));
        found
    }

    /// From the cheapest end back to where it came from.
    fn back(&self, costs: &[f32], came: &[u8]) -> Option<Vec<f32>> {
        let ends = costs.iter().enumerate().filter(|c| c.1.is_finite());
        let mut lane = ends.min_by(|a, b| a.1.total_cmp(b.1))?.0;
        let mut sides = Vec::with_capacity(came.len() / self.lanes);
        for step in came.chunks(self.lanes).rev() {
            sides.push(self.side(lane));
            lane = usize::from(step[lane]);
        }
        sides.reverse();
        Some(sides)
    }
}

/// How a street is there for whoever wants to go along it.
pub(crate) struct Street<'a> {
    pub line: &'a [V2],
    pub long: f32,
    pub ground: &'a Ground,
    pub solids: &'a Solids,
}

impl Street<'_> {
    /// Up and down some lines, each `want` metres to the right of the middle, and within `half` a street.
    pub fn along(&self, wants: &[f32], half: f32, body: f32) -> Vec<Vec<Route>> {
        let steps = Steps::of(self.line, self.long);
        let room = steps.room([-half, half], self, body);
        let routes = wants.iter().map(|want| {
            let all = room.stretches(*want);
            let routes = all
                .iter()
                .filter_map(|(first, sides)| Route::new(steps.line(*first, sides)));
            routes.filter(|r| r.long() >= LEAST).collect()
        });
        routes.collect()
    }

    /// Up the right side of the street and down the other, with a bow at each end: for a wagon, which can't turn on the spot. The
    /// first and the last `ends` metres belong to the crossings.
    pub fn round(&self, want: f32, within: [f32; 2], body: f32, ends: f32) -> Vec<Route> {
        /// The bow is this much shorter with every try, and the straight part never shorter than this.
        const TRY: usize = 2;
        const STRAIGHT: usize = 24;
        let steps = Steps::of(self.line, self.long);
        let free = |p: V2| self.ground.at(p[0], p[1]).walkable() && self.solids.clear(p, body);
        let own = steps.room(within, self, body).stretches(want);
        let other = [-within[1], -within[0]];
        let other = steps.room(other, self, body).stretches(-want);
        let margin = (ends / STEP) as usize;
        let last = steps.middle.len().saturating_sub(margin);
        let mut routes = vec![];
        for (a, there) in &own {
            for (b, back) in &other {
                // Where both sides are free.
                let mut from = (*a).max(*b).max(margin);
                let mut to = (a + there.len()).min(b + back.len()).min(last);
                let sides = |n: usize| [there[n - a], back[n - b]];
                // From one side to the other, `out` steps farther than the step it begins at.
                let bow = |n: usize, out: f32| -> Vec<V2> {
                    let [p, q] = sides(n).map(|s| steps.at(n, s));
                    let (m, r) = (along(p, q, 0.5), gap(p, q) / 2.0);
                    let right = steps.middle[n].1;
                    let ahead = [right[1] * out, -right[0] * out];
                    let turn =
                        (1..8u8).map(|k| (f32::from(k) * std::f32::consts::PI / 8.0).sin_cos());
                    turn.map(|(s, c)| {
                        let side = (q[0] - p[0], q[1] - p[1]);
                        let across = [side.0 / (2.0 * r), side.1 / (2.0 * r)];
                        [0, 1].map(|i| m[i] - across[i] * c * r + ahead[i] * s * r)
                    })
                    .collect()
                };
                // The middle of a wagon cuts the bow: while it turns, it is some metres before it, between the two sides.
                let turns = |n: usize, out: f32| {
                    let [p, q] = sides(n).map(|s| steps.at(n, s));
                    let (m, right) = (along(p, q, 0.5), steps.middle[n].1);
                    let mut cut = (0..=4u8).map(|k| f32::from(k) * -out);
                    let cut = cut.all(|v| free([m[0] + right[1] * v, m[1] - right[0] * v]));
                    cut && bow(n, out).into_iter().all(free)
                };
                while to > from + STRAIGHT && !turns(to - 1, 1.0) {
                    to -= TRY;
                }
                while to > from + STRAIGHT && !turns(from, -1.0) {
                    from += TRY;
                }
                if to <= from + STRAIGHT {
                    continue;
                }
                let part = |first: usize, sides: &[f32]| {
                    steps.line(from, &sides[from - first..to - first])
                };
                let mut line = part(*a, there);
                line.extend(bow(to - 1, 1.0));
                line.extend(part(*b, back).into_iter().rev());
                line.extend(bow(from, -1.0).into_iter().rev());
                line.push(line[0]);
                routes.extend(Route::new(line));
            }
        }
        routes
    }
}

/// One of some routes, and how far along it, when all of them together are one long one.
pub(crate) fn share(routes: &[Route], part: f32) -> Option<(&Route, f32)> {
    let mut on = part * routes.iter().map(Route::long).sum::<f32>();
    for r in routes {
        if on < r.long() {
            return Some((r, on / r.long()));
        }
        on -= r.long();
    }
    routes.last().map(|r| (r, 0.0))
}
