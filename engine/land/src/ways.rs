//! The roads and trails of the land, from the gate of one town to the gate of the next, over the circles in between.
//!
//! The Atlas says which circles a road goes over. How it bends between two of them is this engine's own rule. So is what
//! it is made of outside a town, and how wide it is there.

use crate::site::{Gate, Seat};
use crate::{SCALE, Spot};
use atlas::{End, Paths, WorldMap};
use serde::{Deserialize, Serialize};
use town::{Drift, Kind};

/// Half as wide as a road and as a trail, in metres.
const ROAD: f64 = 3.0;
const TRAIL: f64 = 1.9;
/// How far a road bends to each side, how far apart its bends are, and how far from a town it bends as much as it likes.
const BENDS: [(f32, f64); 2] = [(420.0, 90.0), (120.0, 14.0)];
const STRAIGHT: f64 = 240.0;
/// How far from the ground of a town a circle stays, and up to where a road runs straight out of its gate.
const OFF: f64 = 70.0;

/// A stretch of road as the Atlas has it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Link {
    /// Its two ends.
    pub ends: [End; 2],
    /// What it goes over in between, in pixels of the map.
    pub over: Vec<Spot>,
    /// A trail, and no road.
    pub trail: bool,
}

impl Link {
    /// Every way of the Atlas that one can walk: the roads, and the trails to the villages. Those over water are for
    /// boats, and the flights for Wingas.
    pub fn all(map: &WorldMap, paths: &Paths) -> Vec<Link> {
        let roads = paths.paths.iter();
        let roads = roads.filter(|p| p.on == "land" || p.on == "swamp");
        let roads = roads.map(|p| Link {
            ends: [p.a.clone(), p.b.clone()],
            over: vec![],
            trail: false,
        });
        let trails = map.small_roads.iter().filter(|r| r.kind != "boat");
        let trails = trails.map(|r| Link {
            ends: [End::Place(r.id.clone()), r.to.clone()],
            over: r.points.clone(),
            trail: true,
        });
        roads.chain(trails).collect()
    }
}

/// A circle on a road: a day of the way.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Circle {
    /// Its number on the Atlas.
    pub id: u32,
    /// Where it is: in pixels of the map in what [`crate::Land::new`] takes, and in metres of the land in what it gives.
    pub at: Spot,
}

/// A road or a trail on the land.
#[derive(Debug, Clone, PartialEq)]
pub struct Way {
    /// Where it goes, before it bends.
    pub line: Vec<Spot>,
    /// Half as wide as it is.
    pub half: f64,
    /// What it is made of.
    pub kind: Kind,
}

fn nearest_on([a, b]: [Spot; 2], p: Spot) -> f64 {
    let d = [b[0] - a[0], b[1] - a[1]];
    let long = d[0] * d[0] + d[1] * d[1];
    let t = if long > 0.0 {
        (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / long).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p[0] - a[0] - d[0] * t).hypot(p[1] - a[1] - d[1] * t)
}

impl Way {
    fn far(&self, p: Spot) -> f64 {
        let all = self.line.windows(2).map(|s| nearest_on([s[0], s[1]], p));
        all.fold(f64::INFINITY, f64::min)
    }

    /// Could it come this near to a spot, with all its bends?
    pub(crate) fn near(&self, at: Spot, reach: f64) -> bool {
        self.far(at) < reach + BENDS.iter().map(|b| b.1).sum::<f64>()
    }
}

/// The nearest of some ways, and how far from its middle a spot is.
pub(crate) fn nearest<'a>(
    near: &[&'a Way],
    drift: &Drift,
    about: &[&Seat],
    at: Spot,
) -> Option<(f64, &'a Way)> {
    if near.is_empty() {
        return None;
    }
    // It comes straight to the gate of a town.
    let town = about.iter().map(|s| s.off(at)).fold(STRAIGHT, f64::min);
    let k = ((town - OFF) / (STRAIGHT - OFF)).clamp(0.0, 1.0);
    let mut p = at;
    for (size, far) in BENDS {
        let bend = drift.at(at[0] as f32, at[1] as f32 + 300.0, size);
        for i in 0..2 {
            p[i] += (f64::from(bend[i]) - 0.5) * 2.0 * far * k;
        }
    }
    let all = near.iter().map(|w| (w.far(p), *w));
    all.min_by(|a, b| (a.0 - a.1.half).total_cmp(&(b.0 - b.1.half)))
}

/// Puts a spot beside the towns that it would be in: a circle that the map has right at a large city.
fn beside(seats: &[Seat], mut at: Spot) -> Spot {
    for s in seats {
        if s.off(at) >= OFF {
            continue;
        }
        let own = s.own(at);
        let to = [
            (own[0] - s.site.low[0], 0, s.site.low[0] - OFF),
            (s.site.high[0] - own[0], 0, s.site.high[0] + OFF),
            (own[1] - s.site.low[1], 1, s.site.low[1] - OFF),
            (s.site.high[1] - own[1], 1, s.site.high[1] + OFF),
        ];
        let near = to.iter().min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, k, v)) = near {
            let mut own = own;
            own[*k] = *v;
            at = s.there(own);
        }
    }
    at
}

/// Lays the roads. The circles come back where they are on the land.
pub(crate) fn lay(seats: &[Seat], links: &[Link], circles: Vec<Circle>) -> (Vec<Way>, Vec<Circle>) {
    let there = |at: Spot| beside(seats, at.map(|v| v * SCALE));
    let circles: Vec<Circle> = circles
        .into_iter()
        .map(|c| Circle {
            at: there(c.at),
            ..c
        })
        .collect();
    let seat = |end: &End| match end {
        End::Place(id) => seats.iter().find(|s| s.site.id == *id),
        End::Circle(_) => None,
    };
    let spot = |end: &End| match end {
        End::Circle(n) => circles.iter().find(|c| c.id == *n).map(|c| c.at),
        End::Place(_) => seat(end).map(|s| s.at),
    };
    let lay = |l: &Link| {
        let mut line = vec![spot(&l.ends[0])?];
        // The Atlas draws such a trail up to the edge of a city's picture, which isn't where its ground ends here.
        line.extend(l.over.iter().map(|p| there(*p)));
        line.push(spot(&l.ends[1])?);
        for last in [false, true] {
            let end = &l.ends[usize::from(last)];
            if let Some(s) = seat(end) {
                let other = &l.ends[usize::from(!last)];
                let next = if last { line[line.len() - 2] } else { line[1] };
                let gate = gate(s, other, next, l.trail);
                let n = if last { line.len() - 1 } else { 0 };
                line[n] = s.there(gate);
                // Straight out of the gate first.
                let out = beside(std::slice::from_ref(s), line[n]);
                line.insert(if last { n } else { 1 }, out);
            }
        }
        Some(Way {
            line,
            half: if l.trail { TRAIL } else { ROAD },
            kind: if l.trail { Kind::Lane } else { Kind::Street },
        })
    };
    let mut ways: Vec<Way> = links.iter().filter_map(lay).collect();
    // A town can have a road to its neighbour that the world map draws from the neighbour's side only, or not at all.
    for s in seats {
        for g in &s.site.gates {
            let at = s.there(g.at);
            let ends = |w: &Way| [w.line[0], w.line[w.line.len() - 1]];
            let has = |w: &Way| {
                let near = |e: Spot| (e[0] - at[0]).hypot(e[1] - at[1]) < 1.0;
                ends(w).into_iter().any(near)
            };
            if ways.iter().any(has) {
                continue;
            }
            let to = g
                .leads
                .iter()
                .filter_map(|id| seats.iter().find(|o| o.site.id == *id));
            let far = |o: &&Seat| (o.at[0] - at[0]).hypot(o.at[1] - at[1]);
            let Some(to) = to.min_by(|a, b| far(a).total_cmp(&far(b))) else {
                continue;
            };
            let ends = [s, to].map(|s| End::Place(s.site.id.clone()));
            ways.extend(lay(&Link {
                ends,
                over: vec![],
                trail: g.trail,
            }));
        }
    }
    (ways, circles)
}

/// Where a way leaves a town: by the gate that leads there, or else by the one on that side. A town without any has
/// none, and its trail ends at its ground.
fn gate(s: &Seat, other: &End, next: Spot, trail: bool) -> Spot {
    let own = s.own(next);
    let leads = |g: &&Gate| matches!(other, End::Place(id) if g.leads.contains(id));
    let far = |g: &Gate| (g.at[0] - own[0]).hypot(g.at[1] - own[1]);
    let near = |a: &&Gate, b: &&Gate| far(a).total_cmp(&far(b));
    let gates = &s.site.gates;
    let gate = gates.iter().filter(leads).min_by(near);
    let gate = gate.or_else(|| gates.iter().filter(|g| g.trail == trail).min_by(near));
    let gate = gate.or_else(|| gates.iter().min_by(near));
    gate.map_or_else(
        || [0, 1].map(|i| own[i].clamp(s.site.low[i], s.site.high[i])),
        |g| g.at,
    )
}
