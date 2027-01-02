//! The roads and trails of the land, from the gate of one town to the gate of the next, over the circles in between.
//!
//! The Atlas says which circles a road goes over. How it bends between two of them is this engine's own rule. So is what
//! it is made of outside a town, and how wide it is there.

use crate::site::{Gate, Seat};
use crate::stops::Stop;
use crate::{SCALE, Spot};
use atlas::{End, Fares, Paths, WorldMap};
use serde::{Deserialize, Serialize};
use town::{Drift, Kind};

/// Half as wide as a road and as a trail, in metres.
const ROAD: f64 = 3.0;
const TRAIL: f64 = 1.9;
/// How far a road bends to each side of its course, and how far apart its bends are.
const BENDS: [(f32, f64); 2] = [(420.0, 46.0), (120.0, 11.0)];
/// How long it takes from the end of a road until it bends as much as it likes.
const STRAIGHT: f64 = 170.0;
/// How far from the ground of a town a circle stays, and up to where a road runs straight out of its gate.
const OFF: f64 = 70.0;
/// How far apart two spots of a road are.
const EVERY: f64 = 16.0;
/// How much a road rises from the end of a bridge at the most, in metres for every metre.
const TO_A_BRIDGE: f64 = 0.2;
/// How far before the middle of an inn or a tower the way to it ends.
const DOOR: f64 = 7.0;

/// A stretch of road as the Atlas has it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Link {
    /// Its two ends.
    pub ends: [End; 2],
    /// What it goes over in between, in pixels of the map, where the Atlas has that.
    pub over: Vec<Spot>,
    /// Where it goes in between, in whole metres of the land, by this engine's own guess: [`crate::Land::courses`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub guess: Vec<Spot>,
    /// A trail, and no road.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub trail: bool,
    /// Which of the corners in [`Link::over`] a boat's way gets to over land, from 0.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dry: Vec<usize>,
    /// A way over the water, for a boat.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub water: bool,
    /// What a seat on the Shared Wagon or the Shared Boat costs there, in pearls for a circle. Nothing where none goes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fare: Option<u32>,
}

impl Link {
    /// Every way of the Atlas: the roads, the trails to the villages, and the lanes of the Shared Boats. Those through the
    /// air are for wings.
    pub fn all(map: &WorldMap, paths: &Paths, fares: &Fares) -> Vec<Link> {
        let on = |p: &&atlas::Path| matches!(p.on.as_str(), "land" | "swamp");
        let lane = |p: &&atlas::Path| matches!(p.on.as_str(), "sea" | "lake");
        let shared = |p: &atlas::Path| p.who.iter().any(|w| w == "shared");
        // A boat that has to go over land all the way is a wagon.
        let ashore = |p: &atlas::Path| !p.dry.is_empty() && p.dry.len() == p.line.len();
        let ways = (paths.paths.iter()).filter(|p| on(p) || lane(p) && shared(p));
        let roads = ways.map(|p| Link {
            ends: [p.a.clone(), p.b.clone()],
            over: p.line.clone(),
            guess: vec![],
            trail: false,
            dry: if ashore(p) { vec![] } else { p.dry.clone() },
            water: lane(&p) && !ashore(p),
            fare: shared(p).then(|| fares.of(p)),
        });
        let trails = map.small_roads.iter().filter(|r| r.kind != "boat");
        let trails = trails.map(|r| {
            let mut over = r.points.clone();
            // The Atlas draws some of them from their other end.
            let from = map.place(&r.id).map(|p| [p.x, p.y]);
            if let (Some(from), [first, .., last]) = (from, &over[..])
                && gap(from, *last) < gap(from, *first)
            {
                over.reverse();
            }
            Link {
                ends: [End::Place(r.id.clone()), r.to.clone()],
                over,
                guess: vec![],
                trail: true,
                dry: vec![],
                water: false,
                fare: None,
            }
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
    /// What it joins.
    pub ends: [End; 2],
    /// Its middle, a spot every few metres.
    pub line: Vec<Spot>,
    /// How far each of them is from its beginning.
    pub far: Vec<f64>,
    /// Half as wide as it is.
    pub half: f64,
    /// What it is made of. Water, for the lane of a boat.
    pub kind: Kind,
    /// See [`Link::fare`].
    pub fare: Option<u32>,
    /// Where it goes over water: from how far to how far.
    pub bridges: Vec<[f64; 2]>,
    /// How high it lies at each of its spots, in metres over the sea.
    pub levels: Vec<f64>,
    /// Where a boat's way goes over land: from how far to how far.
    pub dry: Vec<[f64; 2]>,
    /// The corners of the land that it is on.
    low: Spot,
    high: Spot,
}

/// How far a spot is from a straight piece of a line, and at which part of it that is, from 0 to 1.
pub(crate) fn nearest_on([a, b]: [Spot; 2], p: Spot) -> (f64, f64) {
    let d = [b[0] - a[0], b[1] - a[1]];
    let long = d[0] * d[0] + d[1] * d[1];
    let t = if long > 0.0 {
        (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / long).clamp(0.0, 1.0)
    } else {
        0.0
    };
    ((p[0] - a[0] - d[0] * t).hypot(p[1] - a[1] - d[1] * t), t)
}

pub(crate) fn gap(a: Spot, b: Spot) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

impl Way {
    fn new(ends: [End; 2], line: Vec<Spot>, link: &Link) -> Way {
        let mut far = vec![0.0; line.len()];
        for n in 1..line.len() {
            far[n] = far[n - 1] + gap(line[n - 1], line[n]);
        }
        let corner = |pick: fn(f64, f64) -> f64, from: f64| {
            let all = line.iter();
            all.fold([from; 2], |c, p| [pick(c[0], p[0]), pick(c[1], p[1])])
        };
        Way {
            low: corner(f64::min, f64::INFINITY),
            high: corner(f64::max, f64::NEG_INFINITY),
            ends,
            line,
            far,
            half: if link.trail { TRAIL } else { ROAD },
            kind: match (link.water, link.trail) {
                (true, _) => Kind::Water,
                (_, true) => Kind::Lane,
                _ => Kind::Street,
            },
            fare: link.fare,
            bridges: vec![],
            levels: vec![],
            dry: vec![],
        }
    }

    /// Another way along a piece of this one. Where that isn't its end, it ends at a shore, which has no name.
    pub(crate) fn cut(&self, line: Vec<Spot>, kind: Kind, ends: [bool; 2]) -> Way {
        let shore = || End::Place(String::new());
        let ends = [0, 1].map(|n| {
            if ends[n] {
                self.ends[n].clone()
            } else {
                shore()
            }
        });
        let link = Link {
            ends: ends.clone(),
            over: vec![],
            guess: vec![],
            trail: false,
            dry: vec![],
            water: false,
            fare: None,
        };
        Way {
            kind,
            ..Way::new(ends, line, &link)
        }
    }

    /// How long it is.
    pub fn long(&self) -> f64 {
        self.far[self.far.len() - 1]
    }

    /// How high it is so many metres from its beginning.
    pub(crate) fn height(&self, far: f64) -> f64 {
        // It comes down to a bridge, which lies on the water.
        let down = self.bridges.iter().map(|[from, to]| {
            let on = far.clamp(*from, *to);
            self.level(on) + (far - on).abs() * TO_A_BRIDGE
        });
        down.fold(self.level(far), f64::min)
    }

    /// The same by its own levels alone.
    fn level(&self, far: f64) -> f64 {
        let n = self.far.partition_point(|f| *f <= far);
        let n = n.clamp(1, self.line.len() - 1);
        let t = (far - self.far[n - 1]) / (self.far[n] - self.far[n - 1]).max(1e-9);
        let [a, b] = [n - 1, n].map(|n| self.levels.get(n).copied().unwrap_or(0.0));
        a + (b - a) * t.clamp(0.0, 1.0)
    }

    /// The spot so many metres from its beginning, and which way it goes there, one metre long.
    pub fn at(&self, far: f64) -> (Spot, Spot) {
        let n = self.far.partition_point(|f| *f <= far);
        let n = n.clamp(1, self.line.len() - 1);
        let (a, b) = (self.line[n - 1], self.line[n]);
        let long = (self.far[n] - self.far[n - 1]).max(1e-9);
        let way = [0, 1].map(|i| (b[i] - a[i]) / long);
        let on = (far - self.far[n - 1]).clamp(0.0, long);
        ([0, 1].map(|i| a[i] + way[i] * on), way)
    }

    /// Does it come this near to a spot, as far as its corners tell?
    pub fn near(&self, at: Spot, reach: f64) -> bool {
        (0..2).all(|i| at[i] > self.low[i] - reach && at[i] < self.high[i] + reach)
    }

    /// How far a spot is from its middle, and how far from its beginning that is.
    pub fn nearest(&self, at: Spot) -> (f64, f64) {
        let all = (1..self.line.len()).map(|n| self.on(n, at));
        all.min_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap_or((f64::INFINITY, 0.0))
    }

    fn on(&self, n: usize, at: Spot) -> (f64, f64) {
        let (far, t) = nearest_on([self.line[n - 1], self.line[n]], at);
        (far, self.far[n - 1] + (self.far[n] - self.far[n - 1]) * t)
    }
}

/// The straight pieces of the ways that come by somewhere.
#[derive(Clone, Default)]
pub(crate) struct Near<'a>(Vec<(&'a Way, usize)>);

impl<'a> Near<'a> {
    /// Does none come by?
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn new(ways: &'a [Way], at: Spot, reach: f64) -> Near<'a> {
        let ways = ways.iter().filter(|w| w.near(at, reach));
        let pieces = ways.flat_map(|w| (1..w.line.len()).map(move |n| (w, n)));
        Near(pieces.filter(|(w, n)| w.on(*n, at).0 < reach).collect())
    }

    /// Those of them that come so near to a spot.
    pub fn within(&self, at: Spot, reach: f64) -> Near<'a> {
        let near = self.0.iter().filter(|(w, n)| w.on(*n, at).0 < reach);
        Near(near.copied().collect())
    }

    /// Does a spot lie on another way than this one, or right beside that?
    pub fn crossed(&self, way: &Way, at: Spot, room: f64) -> bool {
        let others = self.0.iter().filter(|(w, _)| !std::ptr::eq(*w, way));
        others
            .into_iter()
            .any(|(w, n)| w.on(*n, at).0 < w.half + room)
    }

    /// From how far to how far along a way its pieces are here.
    pub fn along(&self, way: &Way) -> [f64; 2] {
        let own = self.0.iter().filter(|(w, _)| std::ptr::eq(*w, way));
        own.fold([f64::INFINITY, 0.0], |[a, b], (w, n)| {
            [a.min(w.far[n - 1]), b.max(w.far[*n])]
        })
    }

    /// Each of the ways that has a piece there, once.
    pub fn all(&self) -> impl Iterator<Item = &'a Way> {
        let all = self.0.iter().enumerate();
        // Those of one way follow each other.
        all.filter(|(n, (w, _))| *n == 0 || !std::ptr::eq(self.0[n - 1].0, *w))
            .map(|(_, (w, _))| *w)
    }

    /// Each of the ways that has a piece there, how far from its middle a spot is, and how far from its beginning.
    pub fn each(&self, at: Spot) -> impl Iterator<Item = (&'a Way, f64, f64)> {
        // Those of one way follow each other.
        let ways = self.0.chunk_by(|a, b| std::ptr::eq(a.0, b.0));
        ways.filter_map(move |pieces| {
            let on = pieces.iter().map(|(w, n)| w.on(*n, at));
            let (off, far) = on.min_by(|a, b| a.0.total_cmp(&b.0))?;
            Some((pieces[0].0, off, far))
        })
    }

    /// The nearest of them, how far from its middle a spot is, and how far from its beginning.
    pub fn nearest(&self, at: Spot) -> Option<(f64, f64, &'a Way)> {
        let all = self.0.iter().map(|(w, n)| {
            let (off, far) = w.on(*n, at);
            (off, far, *w)
        });
        all.min_by(|a, b| (a.0 - a.2.half).total_cmp(&(b.0 - b.2.half)))
    }
}

/// Rounds the corners of a line, and leaves its ends where they are.
fn rounded(line: &[Spot]) -> Vec<Spot> {
    let mut round = vec![line[0]];
    for s in line.windows(2) {
        let on = |t: f64| [0, 1].map(|i| s[0][i] + (s[1][i] - s[0][i]) * t);
        round.extend([on(0.25), on(0.75)]);
    }
    // The first and the last piece stay straight.
    round.remove(1);
    round.pop();
    round.push(line[line.len() - 1]);
    round
}

/// Gives a course its bends. Both ends stay where they are.
fn bent(course: &Course, drift: &Drift) -> Vec<Spot> {
    let whole = &course.line;
    let [first, last] = course.gates.map(usize::from);
    let mut line = whole[first..whole.len() - last].to_vec();
    line.dedup_by(|a, b| gap(*a, *b) < 1.0);
    if line.len() < 2 {
        return whole.clone();
    }
    for _ in 0..3 {
        line = rounded(&line);
    }
    line.splice(0..0, whole[..first].iter().copied());
    line.extend(&whole[whole.len() - last..]);
    let plain = Way::new(course.link.ends.clone(), line, &course.link);
    // Nobody sees the bends of a lane, and one might end on land.
    if course.link.water {
        return plain.line;
    }
    let long = plain.long();
    let many = (long / EVERY).ceil().max(1.0) as usize;
    (0..=many)
        .map(|n| {
            let far = long * n as f64 / many as f64;
            let (at, way) = plain.at(far);
            let k = ((far.min(long - far) - OFF) / STRAIGHT).clamp(0.0, 1.0);
            let bend: f64 = BENDS
                .iter()
                .map(|(size, most)| {
                    let bend = drift.at(at[0] as f32, at[1] as f32 + 300.0, *size)[0];
                    (f64::from(bend) - 0.5) * 2.0 * most
                })
                .sum();
            [at[0] - way[1] * bend * k, at[1] + way[0] * bend * k]
        })
        .collect()
}

/// Puts a spot beside the towns that it would be in: a circle that the map has right at a large city.
pub(crate) fn beside(seats: &[Seat], mut at: Spot) -> Spot {
    for s in seats {
        if s.beside(at) >= OFF {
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

/// Everything that a road needs to know before it is laid.
pub(crate) struct Course {
    pub link: Link,
    /// From gate to gate or from circle to circle, with whatever it has to go over in between.
    pub line: Vec<Spot>,
    /// The two ends of every piece of a boat's way that is on land.
    pub dry: Vec<[Spot; 2]>,
    /// Does it begin and end at a gate? Then its first piece runs straight out of that.
    pub gates: [bool; 2],
}

/// How many spots a course has at a gate: the gate itself, and two straight before it.
const AT_A_GATE: usize = 3;

impl Course {
    /// The two spots between which nobody has said where it goes, when the Atlas hasn't.
    pub fn open(&self) -> [Spot; 2] {
        let from = if self.gates[0] { AT_A_GATE - 1 } else { 0 };
        let to = if self.gates[1] { AT_A_GATE } else { 1 };
        [self.line[from], self.line[self.line.len() - to]]
    }
}

/// Where the circles are on the land.
pub(crate) fn circles(seats: &[Seat], circles: Vec<Circle>) -> Vec<Circle> {
    let there = |c: Circle| Circle {
        at: beside(seats, c.at.map(|v| v * SCALE)),
        ..c
    };
    circles.into_iter().map(there).collect()
}

/// Every road from end to end, before it bends.
pub(crate) fn courses(
    seats: &[Seat],
    links: &[Link],
    circles: &[Circle],
    stops: &[Stop],
) -> Vec<Course> {
    let there = |at: Spot| beside(seats, at.map(|v| v * SCALE));
    let seat = |end: &End| match end {
        End::Place(id) => seats.iter().find(|s| s.site.id == *id),
        End::Circle(_) => None,
    };
    let spot = |end: &End| match end {
        End::Circle(n) => circles.iter().find(|c| c.id == *n).map(|c| c.at),
        End::Place(id) => {
            let stop = || stops.iter().find(|s| s.id == *id).map(|s| s.at);
            seat(end).map(|s| s.at).or_else(stop)
        }
    };
    let lay = |l: &Link| {
        let mut line = vec![spot(&l.ends[0])?];
        // The Atlas draws such a trail up to the edge of a city's picture, which isn't where its ground ends here.
        line.extend(l.over.iter().map(|p| there(*p)));
        line.extend(&l.guess);
        line.push(spot(&l.ends[1])?);
        // Up to the door of an inn, and not into it.
        if let End::Place(id) = &l.ends[1]
            && stops.iter().any(|s| s.id == *id)
            && let [.., a, b] = &mut line[..]
        {
            let far = gap(*a, *b);
            *b = [0, 1].map(|i| b[i] + (a[i] - b[i]) / far.max(1.0) * DOOR.min(far / 2.0));
        }
        for last in [false, true] {
            let end = &l.ends[usize::from(last)];
            if let Some(s) = seat(end) {
                let other = &l.ends[usize::from(!last)];
                // Which gate it is doesn't go by a guess.
                let over = if last { l.over.last() } else { l.over.first() };
                let next = over.map_or_else(|| spot(other), |p| Some(there(*p)))?;
                let gate = gate(s, other, next, l);
                let n = if last { line.len() - 1 } else { 0 };
                line[n] = s.there(gate.at);
                // Straight out of the gate first.
                let out = beside(std::slice::from_ref(s), line[n]);
                let on = [0, 1].map(|i| line[n][i] + (out[i] - line[n][i]) * 1.8);
                if last {
                    line.splice(n..n, [on, out]);
                } else {
                    line.splice(1..1, [out, on]);
                }
                // A boat comes from where it lies.
                if let Some(pier) = gate.pier {
                    let n = if last { line.len() } else { 0 };
                    line.insert(n, s.there(pier));
                }
            }
        }
        // The Atlas numbers the corners that one gets to over land.
        let dry = l.dry.iter().filter_map(|n| {
            let to = there(*l.over.get(*n)?);
            let from = n.checked_sub(1).map_or(line[0], |n| there(l.over[n]));
            Some([from, to])
        });
        Some(Course {
            dry: dry.collect(),
            link: l.clone(),
            line,
            gates: [0, 1].map(|n| seat(&l.ends[n]).is_some()),
        })
    };
    let mut all: Vec<Course> = links.iter().filter_map(lay).collect();
    if links.iter().all(|l| l.water) {
        return all;
    }
    // A town can have a road to its neighbour that the world map draws from the neighbour's side only, or not at all.
    for s in seats {
        for g in &s.site.gates {
            let at = s.there(g.at);
            let has = |c: &Course| {
                let ends = [c.line[0], c.line[c.line.len() - 1]];
                ends.into_iter().any(|e| gap(e, at) < 1.0)
            };
            if all.iter().any(has) {
                continue;
            }
            let to = g
                .leads
                .iter()
                .filter_map(|id| seats.iter().find(|o| o.site.id == *id));
            let far = |o: &&Seat| gap(o.at, at);
            let Some(to) = to.min_by(|a, b| far(a).total_cmp(&far(b))) else {
                continue;
            };
            let ends = [s, to].map(|s| End::Place(s.site.id.clone()));
            all.extend(lay(&Link {
                ends,
                over: vec![],
                guess: vec![],
                trail: g.trail,
                dry: vec![],
                water: false,
                fare: None,
            }));
        }
    }
    all
}

/// Lays the roads with all their bends.
pub(crate) fn lay(courses: Vec<Course>) -> Vec<Way> {
    let drift = Drift::new("land/roads");
    let lay = |c: Course| {
        let mut way = Way::new(c.link.ends.clone(), bent(&c, &drift), &c.link);
        way.dry = c
            .dry
            .iter()
            .map(|ends| ends.map(|at| way.nearest(at).1))
            .collect();
        way
    };
    courses.into_iter().map(lay).collect()
}

/// Where a way leaves a town: by the gate that leads there, or else by the one on that side. A town without any has
/// none, and its trail ends at its ground. A lane goes by the docks.
fn gate(s: &Seat, other: &End, next: Spot, link: &Link) -> Gate {
    let own = s.own(next);
    let leads = |g: &&Gate| matches!(other, End::Place(id) if g.leads.contains(id));
    let far = |g: &Gate| (g.at[0] - own[0]).hypot(g.at[1] - own[1]);
    let near = |a: &&Gate, b: &&Gate| far(a).total_cmp(&far(b));
    let gates = if link.water {
        &s.site.docks
    } else {
        &s.site.gates
    };
    let gate = gates.iter().filter(leads).min_by(near);
    let gate = gate.or_else(|| gates.iter().filter(|g| g.trail == link.trail).min_by(near));
    let gate = gate.or_else(|| gates.iter().min_by(near));
    gate.cloned().unwrap_or_else(|| Gate {
        at: [0, 1].map(|i| own[i].clamp(s.site.low[i], s.site.high[i])),
        leads: vec![],
        trail: link.trail,
        pier: None,
    })
}
