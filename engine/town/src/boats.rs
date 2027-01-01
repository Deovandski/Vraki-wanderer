//! Boats where water parts a town, and the elevators of Waterfall.
//!
//! Some towns lie on both sides of a river or on islands, and the World Lore has boats between them: the crossing
//! buildings of Deltacross, or Sweetlake, where "lots of boats go back and forth between the two; there are no bridges,
//! because of how big the lake is" (City.md). The Atlas marks the docks of some, but no crossing yet. So this looks for
//! the parts of a town that one can't walk between, and lays the fewest crossings that join all of them: short ones,
//! that begin near a dock, a street or a named spot.
//!
//! One steps from the end of a landing stage onto a [`Passage`].

use crate::crossings;
use crate::geometry::{V2, along, gap};
use crate::ground::{Ground, Kind};
use crate::passage::Passage;
use crate::raise::{AT_A_TIME, Mark, Raising};
use crate::sights::Sight;
use crate::steps::pause;
use crate::thing::{SourceId, Stand, Thing};
use atlas::Part;
use std::collections::BTreeMap;

/// The kinds of the spots this adds.
pub(crate) const KINDS: [&str; 3] = ["ferry", "ferry-over", "elevator"];
/// How fast a boat goes, in metres an hour, and how long one waits for it, in hours.
const BOAT_AN_HOUR: f32 = 5000.0;
const WAIT: f32 = 0.1;
/// "~12 minutes to ascend/descend due to speed-up/slow-down" (City.md).
const LIFT_HOURS: f32 = 0.2;
/// The longest landing stage.
const STAGE: f32 = 10.0;
/// One landing is looked for in every square of the shore this wide.
const EVERY: f32 = 12.0;

/// A stretch of cells in one row that one can stand on: its first cell, the one after its last, and its part.
struct Run {
    from: u32,
    to: u32,
    part: u32,
}

/// Which cells one can walk between, as if nothing stood on them. Every part has a number, from 1.
struct Parts {
    runs: Vec<Run>,
    /// Where the runs of every row begin in the list, and where the last row's end.
    rows: Vec<usize>,
}

impl Parts {
    async fn of(g: &Ground) -> Parts {
        fn root(same: &mut [u32], mut n: u32) -> u32 {
            while same[n as usize] != n {
                same[n as usize] = same[same[n as usize] as usize];
                n = same[n as usize];
            }
            n
        }
        // Row by row: a run belongs together with every run it touches in the row before.
        let mut same: Vec<u32> = vec![0];
        let mut runs: Vec<Run> = vec![];
        let mut rows = vec![0];
        let mut before = 0..0;
        for (n, row) in g.kinds.chunks(g.w).enumerate() {
            if n.is_multiple_of(AT_A_TIME) {
                pause().await;
            }
            let first = runs.len();
            let mut at = 0;
            for stretch in row.chunk_by(|a, b| a.walkable() == b.walkable()) {
                let (from, to) = (at, at + stretch.len() as u32);
                at = to;
                if !stretch[0].walkable() {
                    continue;
                }
                while before.start < before.end && runs[before.start].to <= from {
                    before.start += 1;
                }
                let mut part = 0;
                for above in runs[before.clone()].iter().take_while(|r| r.from < to) {
                    if part == 0 {
                        part = above.part;
                    } else {
                        let (a, b) = (root(&mut same, above.part), root(&mut same, part));
                        same[a.max(b) as usize] = a.min(b);
                    }
                }
                if part == 0 {
                    part = same.len() as u32;
                    same.push(part);
                }
                runs.push(Run { from, to, part });
            }
            before = first..runs.len();
            rows.push(runs.len());
        }
        for r in &mut runs {
            r.part = root(&mut same, r.part);
        }
        Parts { runs, rows }
    }

    fn row(&self, j: usize) -> &[Run] {
        &self.runs[self.rows[j]..self.rows[j + 1]]
    }

    /// The part of a spot, or 0 where one can't stand.
    fn at(&self, g: &Ground, p: V2) -> u32 {
        let Some(index) = g.index(p[0], p[1]) else {
            return 0;
        };
        let (row, i) = (self.row(index / g.w), (index % g.w) as u32);
        let next = row.partition_point(|r| r.to <= i);
        row.get(next).filter(|r| r.from <= i).map_or(0, |r| r.part)
    }

    /// The part a spot belongs to: its own, or the nearest within reach.
    fn near(&self, g: &Ground, p: V2) -> Option<u32> {
        (0..40u8)
            .flat_map(|ring| {
                let far = f32::from(ring) * 1.5;
                (0..12u8).map(move |n| {
                    let (s, c) = (f32::from(n) / 12.0 * std::f32::consts::TAU).sin_cos();
                    [p[0] + s * far, p[1] + c * far]
                })
            })
            .map(|q| self.at(g, q))
            .find(|part| *part > 0)
    }
}

/// A spot of the shore where a landing could be.
#[derive(Clone, Copy)]
struct Shore {
    at: V2,
    part: u32,
    /// How far out of the way it is, in metres.
    remote: f32,
}

/// Joins what water parts. Gives back a spot for every landing.
pub(crate) async fn join(r: &mut Raising<'_>, spots: &mut [Mark]) -> Vec<Mark> {
    let mut marks = elevators(r);
    pause().await;
    let parts = Parts::of(&r.ground).await;
    pause().await;
    let g = &r.ground;
    // Where somebody could want to go: the named spots, the ways out by land, the landings of the big boats, and the
    // streets.
    let layout = r.layout;
    let roads = layout.exits.iter().filter(|e| e.kind != "boat");
    let roads = roads.map(|e| r.plan.ground(e.at));
    let streets = r.streets.iter().filter(|s| s.is_street());
    let wanted: Vec<u32> = {
        let near = |p: V2| parts.near(g, p);
        let mut all: Vec<u32> = spots.iter().filter_map(|s| near(s.at)).collect();
        all.extend(roads.filter_map(near));
        all.extend(r.landings().filter_map(near));
        all.extend(streets.filter_map(|s| near(s.line[s.line.len() / 2])));
        all.sort_unstable();
        all.dedup();
        all
    };
    if wanted.len() < 2 {
        return marks;
    }
    // The Atlas's own crossings come first.
    let over = crossings::lay(r, spots, &|r, p| parts.near(&r.ground, p));
    pause().await;
    let shores = shores(r, &parts, &wanted, spots);
    pause().await;
    let mut ways = crossings(&r.ground, r.cliff.as_ref(), &shores).await;
    pause().await;
    ways.sort_by(|a, b| a.0.total_cmp(&b.0));
    // The cheapest first, as long as it joins two parts that nothing has joined yet.
    let mut joined: BTreeMap<u32, u32> = wanted.iter().map(|p| (*p, *p)).collect();
    let mut join = |a: u32, b: u32| {
        let (from, to) = (joined[&a], joined[&b]);
        joined
            .values_mut()
            .filter(|p| **p == to)
            .for_each(|p| *p = from);
        from != to
    };
    for (a, b) in over {
        join(a, b);
    }
    for (_, a, b) in ways {
        if !join(a.part, b.part) {
            continue;
        }
        let name = |s: &Shore| -> String {
            spots
                .iter()
                .filter(|m| m.name != m.kind && parts.near(&r.ground, m.at) == Some(s.part))
                .min_by(|x, y| gap(x.at, s.at).total_cmp(&gap(y.at, s.at)))
                .map_or_else(String::new, |m| m.name.clone())
        };
        let names = [name(&b), name(&a)];
        marks.extend(cross(r, a.at, b.at, names));
    }
    marks
}

/// Every spot of the shore of these parts where nothing stands, one for each stretch of it.
fn shores(r: &Raising<'_>, parts: &Parts, wanted: &[u32], spots: &[Mark]) -> Vec<Shore> {
    const FAR: f32 = 2000.0;
    const DOCKS: [&str; 3] = ["crossing", "dock", "port"];
    let g = &r.ground;
    let docks: Vec<V2> = spots
        .iter()
        .filter(|m| DOCKS.iter().any(|d| m.id.contains(d)))
        .map(|m| m.at)
        .collect();
    let mut found: BTreeMap<(u32, i32, i32), V2> = BTreeMap::new();
    for j in 1..g.h - 1 {
        for run in parts.row(j) {
            if wanted.binary_search(&run.part).is_err() {
                continue;
            }
            for i in (run.from.max(1)..run.to.min(g.w as u32 - 1)).map(|i| j * g.w + i as usize) {
                if [i - 1, i + 1, i - g.w, i + g.w]
                    .iter()
                    .any(|n| g.kinds[*n].floats())
                {
                    let at = g.spot(i);
                    let square = at.map(|v| (v / EVERY).floor() as i32);
                    found.entry((run.part, square[0], square[1])).or_insert(at);
                }
            }
        }
    }
    let nearest = |to: &mut dyn Iterator<Item = V2>, p: V2, most: f32| {
        to.map(|q| gap(q, p)).fold(most, f32::min)
    };
    let free = |p: V2| {
        let size = |t: &Thing| t.w.max(t.d) / 2.0;
        r.things.iter().all(|t| gap([t.x, t.z], p) > size(t) + 7.0)
    };
    found
        .into_iter()
        .filter(|(_, at)| free(*at))
        .map(|((part, ..), at)| {
            let street = r.nearest_street(at).map_or(FAR, |n| n.1.clamp(0.0, FAR));
            let spot = nearest(&mut spots.iter().map(|m| m.at), at, FAR);
            let dock = nearest(&mut docks.iter().copied(), at, 200.0);
            Shore {
                at,
                part,
                remote: street.min(spot) + 0.8 * dock,
            }
        })
        .collect()
}

/// The best crossing between every two parts: what it costs, and its two ends.
async fn crossings(
    g: &Ground,
    cliff: Option<&crate::Cliff>,
    shores: &[Shore],
) -> Vec<(f32, Shore, Shore)> {
    /// How many of the cheapest are looked at for land in the way.
    const LOOKED_AT: usize = 48;
    /// What a way around some land costs more. It is better than none at all.
    const AROUND: f32 = 3000.0;
    /// What a crossing costs, and its ends by their places among the shores of their parts.
    type Cheapest = Vec<(f32, u32, u32)>;
    let mut best: BTreeMap<(u32, u32), Cheapest> = BTreeMap::new();
    // The shores come sorted by their parts.
    for ones in shores.chunk_by(|a, b| a.part == b.part) {
        for others in shores.chunk_by(|a, b| a.part == b.part) {
            // No boat goes over the falls.
            let high = |s: &[Shore]| cliff.map(|c| c.rise(s[0].at));
            if ones[0].part >= others[0].part || high(ones) != high(others) {
                continue;
            }
            pause().await;
            let list = best.entry((ones[0].part, others[0].part)).or_default();
            let mut most = f32::MAX;
            for (n, a) in ones.iter().enumerate() {
                if n % 32 == 31 {
                    pause().await;
                }
                for (m, b) in others.iter().enumerate() {
                    let cost = gap(a.at, b.at) + a.remote + b.remote;
                    if cost >= most {
                        continue;
                    }
                    let place = list.partition_point(|c| c.0 <= cost);
                    list.insert(place, (cost, n as u32, m as u32));
                    if list.len() > LOOKED_AT {
                        list.pop();
                        most = list[LOOKED_AT - 1].0;
                    }
                }
            }
        }
    }
    let of = |part: u32| {
        let first = shores.partition_point(|s| s.part < part);
        move |n: u32| shores[first + n as usize]
    };
    best.into_iter()
        .filter_map(|((one, other), list)| {
            let (one, other) = (of(one), of(other));
            let ends = |c: &(f32, u32, u32)| (c.0, one(c.1), other(c.2));
            let clear = list.iter().map(ends).find(|(_, a, b)| open(g, a.at, b.at));
            clear.or_else(|| {
                let (cost, a, b) = ends(list.first()?);
                Some((cost + AROUND, a, b))
            })
        })
        .collect()
}

/// Is there only water between two shores?
fn open(g: &Ground, a: V2, b: V2) -> bool {
    let long = gap(a, b);
    let steps = (long / 3.0).ceil().max(2.0) as u32;
    (1..steps).all(|n| {
        let t = n as f32 / steps as f32;
        let off = (t * long).min((1.0 - t) * long);
        let p = along(a, b, t);
        off < 2.5 || g.at(p[0], p[1]).floats()
    })
}

/// Lays one crossing: a stage at each end with a boat beside it, and the way over in both directions.
fn cross(r: &mut Raising<'_>, a: V2, b: V2, names: [String; 2]) -> Vec<Mark> {
    let long = gap(a, b).max(1.0);
    let out = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
    // On a narrow water there is one boat for both sides, and it needs its own room.
    let narrow = long < 40.0;
    let stage = STAGE
        .min((long - if narrow { 12.0 } else { 0.0 }) / 2.0)
        .max(2.2);
    let ends = [(a, out), (b, out.map(|v| -v))];
    let hours = WAIT + long / BOAT_AN_HOUR;
    let mut marks = vec![];
    for (n, (at, way)) in ends.into_iter().enumerate() {
        let ahead = |far: f32| [at[0] + way[0] * far, at[1] + way[1] * far];
        let source = r.rule(
            None,
            "crossing",
            "a boat to the other side",
            "where water parts a town, boats join it: the fewest that reach every named spot, from shore to shore",
        );
        // Room to stand, and a path to the nearest street, before the houses take it.
        let room = |k: Kind| (k.country() && k.walkable()).then_some(Kind::Floor);
        r.ground.round(ahead(-4.0), 6.0, &room);
        if let Some((street, far, _)) = r.nearest_street(at)
            && far < 250.0
        {
            let path = |k: Kind| (k.country() && k.walkable()).then_some(Kind::Lane);
            r.ground.line(&[ahead(-4.0), street], 1.6, &path);
        }
        let planks = [ahead(-6.0), ahead(stage)];
        r.lay_line(source, &planks, 2.4, Kind::Planks, &|_| true);
        if n == 0 || !narrow {
            let [x, z] = ahead(stage + 5.6);
            r.things.push(Thing {
                stand: Stand::Ferry,
                x,
                z,
                w: 5.0,
                d: 10.0,
                turn: way[0].atan2(-way[1]),
                high: 3.2,
                source,
                lot: None,
            });
        }
        let (there, back) = ends[1 - n];
        // An island may have nothing with a name.
        let kind = if names[n].is_empty() {
            "ferry-over"
        } else {
            "ferry"
        };
        let on_land = [there[0] - back[0] * 3.0, there[1] - back[1] * 3.0];
        r.passages.push(Passage {
            kind,
            name: names[n].clone(),
            at: ahead(stage - 1.8),
            way,
            half: 3.0,
            // One comes off the boat with the water behind.
            to: (on_land, (-back[0]).atan2(back[1])),
            hours,
            source,
        });
        marks.push(Mark {
            id: format!("ferry-{}-{:.0}-{:.0}", n + 1, at[0], at[1]),
            name: names[n].clone(),
            kind: kind.into(),
            at: ahead(-1.0),
            begin: Some((ahead(-7.0), ahead(stage))),
            leads: vec![],
            source,
        });
    }
    marks
}

/// The elevators that the Atlas draws as lines, as in Waterfall: a shaft with a door at each end, and the cables between
/// them. "Structures controlled by cables" (the World Lore, City.md).
fn elevators(r: &mut Raising<'_>) -> Vec<Mark> {
    const SHAFT: f32 = 6.0;
    /// So high that the cables pass well over the edge of the cliff.
    const HIGH: f32 = 30.0;
    let layout = r.layout;
    let levels: Vec<(V2, String)> = layout
        .districts
        .iter()
        .filter(|d| d.kind == "level")
        .filter_map(|d| {
            let n = d.points.len().max(1) as f64;
            let sum = |k: usize| d.points.iter().map(|p| p[k]).sum::<f64>() / n;
            let middle = r.plan.ground([sum(0), sum(1)]);
            Some((middle, d.name.clone()?))
        })
        .collect();
    let level = |p: V2| {
        levels
            .iter()
            .min_by(|a, b| gap(a.0, p).total_cmp(&gap(b.0, p)))
            .map_or_else(String::new, |l| l.1.clone())
    };
    let mut marks = vec![];
    for w in layout.ways.iter().filter(|w| w.kind == "elevator") {
        let (Some(first), Some(last)) = (w.points.first(), w.points.last()) else {
            continue;
        };
        let source = r.item(Part::Ways, &w.id, &w.kind, w.name.as_deref(), &w.origin);
        let mut ends = vec![];
        for p in [first, last] {
            let at = r.settle(r.plan.ground(*p), 13.0);
            let (turn, v) = r.facing(at);
            let before = |far: f32| [at[0] + v[0] * far, at[1] + v[1] * far];
            let floor = |k: Kind| (!k.wet()).then_some(Kind::Paving);
            r.ground.round(before(3.0), 12.0, &floor);
            // Room to step back and see all of it.
            r.ground.line(&[at, before(27.0)], 5.0, &floor);
            let mut stand = |stand, [x, z]: V2, [w, d, high]: [f32; 3]| {
                r.things.push(Thing {
                    stand,
                    x,
                    z,
                    w,
                    d,
                    turn,
                    high,
                    source,
                    lot: None,
                });
            };
            let wide = 2.0 * SHAFT;
            stand(Stand::LiftShaft, at, [wide, wide, HIGH]);
            stand(Stand::Lift, before(SHAFT + 1.1), [6.6, 1.8, 5.2]);
            let yaw = v[0].atan2(-v[1]);
            ends.push((
                at,
                before(SHAFT + 2.7),
                before(SHAFT + 7.0),
                v,
                yaw,
                before(26.0),
            ));
        }
        for side in [-2.2, 2.2] {
            let ends = [ends[0].0, ends[1].0].map(|p| [p[0] + side, p[1]]);
            cable(r, source, ends, HIGH - 2.0);
        }
        for (from, to) in [(0, 1), (1, 0)] {
            let (_, line, before, v, _, sight) = ends[from];
            let (there, _, stand, _, yaw, _) = ends[to];
            let name = level(there);
            r.passages.push(Passage {
                kind: "elevator",
                name: name.clone(),
                at: line,
                way: v.map(|c| -c),
                half: 1.6,
                to: (stand, yaw),
                hours: LIFT_HOURS,
                source,
            });
            marks.push(Mark {
                id: format!("{}-{}", w.id, from + 1),
                name,
                kind: "elevator".into(),
                at: before,
                begin: Some((sight, ends[from].0)),
                leads: vec![],
                source,
            });
        }
    }
    marks
}

/// Hangs a cable between two spots, this high over the ground of both, in pieces so short that one sees those that are
/// near.
fn cable(r: &mut Raising<'_>, source: SourceId, [from, to]: [V2; 2], high: f32) {
    const PIECE: f32 = 30.0;
    /// How near to the edge of the high ground a piece ends. None lies on both sides of it.
    const NEAR: f32 = 0.05;
    let Some(cliff) = r.cliff.clone() else { return };
    let long = gap(from, to);
    let on = |t: f32| along(from, to, t);
    let over = |t: f32| {
        let p = on(t);
        p[1] - cliff.brink(p[0])
    };
    let absolute = |t: f32| {
        let [a, b] = [from, to].map(|p| cliff.rise(p));
        high + a + (b - a) * t
    };
    // Where it crosses the edge. One of its ends is above, and the other one below.
    let (mut a, mut b) = (0.0, 1.0);
    for _ in 0..24 {
        let m = (a + b) / 2.0;
        if (over(m) < 0.0) == (over(0.0) < 0.0) {
            a = m;
        } else {
            b = m;
        }
    }
    let near = NEAR * 2.0 / long;
    for [first, last] in [[0.0, a - near], [b + near, 1.0]] {
        let many = ((last - first) * long / PIECE).ceil().max(1.0) as u16;
        for n in 0..many {
            let [s, e] =
                [n, n + 1].map(|n| first + (last - first) * f32::from(n) / f32::from(many));
            let (p, q) = (on(s), on(e));
            let m = on((s + e) / 2.0);
            let ground = cliff.rise(m);
            r.things.push(Thing {
                stand: Stand::Sight(Sight::Cable {
                    up: ((absolute(e) - absolute(s)) * 100.0).round() as i16,
                }),
                x: m[0],
                z: m[1],
                w: gap(p, q),
                d: 0.5,
                turn: (q[1] - p[1]).atan2(q[0] - p[0]),
                high: absolute(s) - ground,
                source,
                lot: None,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::steps::at_once;

    #[test]
    fn two_banks_are_two_parts_until_a_bridge_joins_them() {
        let mut g = Ground::new([0.0, 0.0], [40.0, 40.0], 1.0);
        g.line(&[[0.0, 20.0], [40.0, 24.0]], 3.0, &|_| Some(Kind::Water));
        let parts = at_once(Parts::of(&g));
        let (a, b) = (parts.at(&g, [20.5, 2.5]), parts.at(&g, [20.5, 38.5]));
        assert!(a > 0 && b > 0 && a != b);
        assert_eq!(parts.at(&g, [20.5, 22.0]), 0);
        assert_eq!(parts.near(&g, [20.5, 36.0]), Some(b));
        assert!(open(&g, [20.0, 18.0], [20.0, 26.0]));
        assert!(!open(&g, [20.0, 2.0], [20.0, 36.0]));
        g.line(&[[30.0, 10.0], [30.0, 35.0]], 1.0, &|_| Some(Kind::Planks));
        let parts = at_once(Parts::of(&g));
        assert_eq!(parts.at(&g, [2.5, 2.5]), parts.at(&g, [2.5, 38.5]));
    }
}
