//! A town inside a mountain: Sundeath.
//!
//! "A lot of Sundeath is inside the mountain, roads included. It has a main door on the front of the mountain" (the World
//! Lore, City.md). The Atlas says so with `cave` (`drafts/pixel.json`), and draws the town as one great cavern around its
//! houses, with that door in its wall and two wide public ways from there, the Pathway (`drafts/sides.json`). This file
//! hollows the same cavern out: rock where nobody lives, a wall around the rest, and a roof over it. How high the roof is,
//! the Atlas doesn't say.

use crate::boats;
use crate::geometry::{V2, gap, walk};
use crate::ground::Kind;
use crate::outside;
use crate::plan::Plan;
use crate::raise::{Mark, Raising, Street};
use crate::thing::{Source, Stand, Thing};
use atlas::Sides;

/// How far apart the points are at which the outline is measured, in metres.
const STEP: f32 = 8.0;
/// How far the rock is from a street and from the wall of a house.
const FROM_STREET: f32 = 30.0;
const FROM_HOUSE: f32 = 9.0;
/// Bays of rock between the houses that are narrower than twice this many steps are hollowed out too.
const BAY: usize = 5;
/// How wide a piece of the roof is.
const PIECE: f32 = 32.0;
/// How high the wall is. The roof is as high at least, and [`RISE`] higher at most.
const HIGH: f32 = 52.0;
/// How much the height of the roof changes.
pub const RISE: f32 = 16.0;
/// Half as wide as one of the two public ways.
const PATHWAY: f32 = 5.5;
/// The main door: how wide, deep and high it is.
pub(crate) const DOOR: [f32; 3] = [30.0, 5.0, 25.0];

/// The door of a town inside a mountain, where all its roads begin.
fn gate(r: &Raising<'_>) -> Option<V2> {
    r.look
        .cave
        .then(|| door(r.sides, &r.layout.id, &r.plan))
        .flatten()
}

/// The same, before anything of the town is raised.
pub(crate) fn door(sides: &Sides, town: &str, plan: &Plan) -> Option<V2> {
    let doors = sides.doors.iter();
    let at = doors.filter(|d| d.view == town).find_map(|d| d.at)?;
    Some(plan.ground(at.map(f64::from)))
}

/// Which way the door leads in: along the axis that the town lies on.
pub(crate) fn inward(gate: V2) -> V2 {
    if gate[0].abs() > gate[1].abs() {
        [-gate[0].signum(), 0.0]
    } else {
        [0.0, -gate[1].signum()]
    }
}

/// The public ways from the door through the town. They join the streets before those are paved.
pub(crate) fn pathways(r: &mut Raising<'_>) {
    if !r.look.cave {
        return;
    }
    let sides = r.sides;
    for w in sides.ways.iter().filter(|w| w.view == r.layout.id) {
        let name = w.name.clone().unwrap_or_else(|| w.id.clone());
        let source = r.add_source(Source {
            part: None,
            item: w.id.clone(),
            label: name,
            origin: atlas::Origin {
                line: w.line,
                basis: w.basis.clone(),
                source: w.source.clone(),
            },
            rule: None,
            file: Some("drafts/sides.json".into()),
        });
        let line = w.points.iter().map(|p| r.plan.ground(*p)).collect();
        r.streets.push(Street {
            surface: None,
            middle: 0.0,
            id: w.id.clone(),
            kind: "main-street".into(),
            line,
            half: PATHWAY,
            source,
        });
    }
}

/// The points at which the cavern's outline is measured, and which of them are inside.
struct Hollow {
    x0: f32,
    z0: f32,
    w: usize,
    h: usize,
    open: Vec<bool>,
}

impl Hollow {
    fn spot(&self, i: usize, j: usize) -> V2 {
        [self.x0 + i as f32 * STEP, self.z0 + j as f32 * STEP]
    }

    fn round(&mut self, m: V2, r: f32) {
        let from = |v: f32, v0: f32| (((v - r - v0) / STEP).ceil().max(0.0)) as usize;
        let to = |v: f32, v0: f32, n: usize| ((v + r - v0) / STEP).floor().min(n as f32 - 1.0);
        for j in from(m[1], self.z0)..=to(m[1], self.z0, self.h).max(0.0) as usize {
            for i in from(m[0], self.x0)..=to(m[0], self.x0, self.w).max(0.0) as usize {
                if gap(self.spot(i, j), m) <= r {
                    self.open[j * self.w + i] = true;
                }
            }
        }
    }

    /// Every point becomes `what` that has one like that this many steps away, or nearer.
    fn grow(&mut self, steps: usize, what: bool) {
        for _ in 0..steps {
            let old = self.open.clone();
            for j in 1..self.h - 1 {
                for i in 1..self.w - 1 {
                    let n = j * self.w + i;
                    let beside = [n - 1, n + 1, n - self.w, n + self.w];
                    if old[n] != what && beside.iter().any(|k| old[*k] == what) {
                        self.open[n] = what;
                    }
                }
            }
        }
    }

    /// Is a spot inside? The line between two points lies halfway.
    fn holds(&self, p: V2) -> bool {
        let (u, v) = ((p[0] - self.x0) / STEP, (p[1] - self.z0) / STEP);
        if u < 0.0 || v < 0.0 || u >= self.w as f32 - 1.0 || v >= self.h as f32 - 1.0 {
            return false;
        }
        let (i, j) = (u as usize, v as usize);
        let (u, v) = (u.fract(), v.fract());
        let at = |i: usize, j: usize| f32::from(u8::from(self.open[j * self.w + i]));
        let north = at(i, j) * (1.0 - u) + at(i + 1, j) * u;
        let south = at(i, j + 1) * (1.0 - u) + at(i + 1, j + 1) * u;
        north * (1.0 - v) + south * v >= 0.5
    }

    /// The outline, as lines with the inside on their left as one looks along them.
    fn outline(&self) -> Vec<[V2; 2]> {
        let mut lines = vec![];
        for j in 0..self.h - 1 {
            for i in 0..self.w - 1 {
                let corners = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
                let open = corners.map(|(i, j)| self.open[j * self.w + i]);
                // Where the outline crosses the sides of this square: going around it, into the open and out of it.
                let middle = |k: usize| {
                    let (a, b) = (corners[k], corners[(k + 1) % 4]);
                    let (a, b) = (self.spot(a.0, a.1), self.spot(b.0, b.1));
                    [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]
                };
                let into = (0..4).filter(|k| !open[*k] && open[(k + 1) % 4]);
                for k in into {
                    let out = (1..4).map(|n| (k + n) % 4);
                    let out = out.into_iter().find(|k| open[*k] && !open[(k + 1) % 4]);
                    if let Some(out) = out {
                        lines.push([middle(k), middle(out)]);
                    }
                }
            }
        }
        lines
    }
}

/// Hollows the cavern out around everything that stands, and closes it with a wall and a roof.
pub(crate) fn close(r: &mut Raising<'_>, spots: &mut Vec<Mark>) {
    let Some(gate) = gate(r) else {
        return;
    };
    let ground = &r.ground;
    let size = |n: usize| (n as f32 * ground.cell / STEP) as usize + 1;
    let (w, h) = (size(ground.w), size(ground.h));
    let mut hollow = Hollow {
        x0: ground.x0,
        z0: ground.z0,
        w,
        h,
        open: vec![false; w * h],
    };
    // Rock is never straight.
    let rough = |p: V2| 7.0 * (p[0] / 31.0 + p[1] / 57.0).sin() + 5.0 * (p[1] / 23.0).sin();
    for s in &r.streets {
        walk(&s.line, STEP, |p, _, _| {
            hollow.round(p, s.half + FROM_STREET + rough(p));
        });
    }
    for t in &r.things {
        hollow.round([t.x, t.z], t.w.hypot(t.d) / 2.0 + FROM_HOUSE);
    }
    for s in spots
        .iter()
        .filter(|s| !boats::KINDS.contains(&s.kind.as_str()))
    {
        hollow.round(s.at, FROM_HOUSE * 2.0);
    }
    hollow.grow(BAY, true);
    hollow.grow(BAY, false);
    // The front of the mountain is flat, and the door is in it.
    let into = inward(gate);
    for j in 0..h {
        for i in 0..w {
            let p = hollow.spot(i, j);
            if (p[0] - gate[0]) * into[0] + (p[1] - gate[1]) * into[1] < 0.0 {
                hollow.open[j * w + i] = false;
            }
        }
    }

    for n in 0..r.ground.kinds.len() {
        if !hollow.holds(r.ground.spot(n)) {
            r.ground.kinds[n] = Kind::Cliff;
        } else if r.ground.kinds[n] == Kind::Cliff {
            r.ground.kinds[n] = Kind::Desert;
        }
    }
    let inside = |t: &Thing| hollow.holds([t.x, t.z]);
    r.things.retain(inside);

    let rock = r.rule(
        None,
        "cave",
        "the mountain around the town",
        "a wall of rock around the houses, and a roof over them, 52 metres high at least",
    );
    let mut stand = |stand: Stand, [x, z]: V2, [w, d, high]: [f32; 3], turn: f32, source| {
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
    for [a, b] in hollow.outline() {
        let way = [b[0] - a[0], b[1] - a[1]];
        let long = gap(a, b);
        // Its front looks into the cavern, and a little of it reaches behind the next piece.
        let out = [-way[1] / long, way[0] / long];
        let m = [0, 1].map(|i| (a[i] + b[i]) / 2.0 + out[i] * 0.5);
        let turn = (-out[0]).atan2(out[1]);
        let size = [long + 0.4, 1.0, HIGH + RISE];
        stand(Stand::CaveWall, m, size, turn, rock);
    }
    let across = (STEP * w as f32 / PIECE) as usize + 1;
    let down = (STEP * h as f32 / PIECE) as usize + 1;
    let mut spikes = vec![];
    for j in 0..down {
        for i in 0..across {
            let m = [
                hollow.x0 + (i as f32 + 0.5) * PIECE,
                hollow.z0 + (j as f32 + 0.5) * PIECE,
            ];
            let part = |u: f32, v: f32| hollow.holds([m[0] + u * PIECE, m[1] + v * PIECE]);
            let steps = [-0.5, -0.25, 0.0, 0.25, 0.5];
            if !steps.iter().any(|u| steps.iter().any(|v| part(*u, *v))) {
                continue;
            }
            stand(Stand::CaveRoof, m, [PIECE, PIECE, HIGH], 0.0, rock);
            if part(0.0, 0.0) {
                spikes.push(m);
            }
        }
    }
    let mut dice = r.dice("cave/spikes");
    for m in spikes {
        if dice.chance(0.45) {
            let at = m.map(|v| v + dice.between(-0.4, 0.4) * PIECE);
            let wide = dice.between(3.0, 8.0);
            r.things.push(Thing {
                stand: Stand::CaveSpike,
                x: at[0],
                z: at[1],
                w: wide,
                d: wide,
                turn: 0.0,
                // How far down it hangs.
                high: wide * dice.between(1.6, 2.8),
                source: rock,
                lot: None,
            });
        }
    }
    // The door stands in the wall, wherever that came to lie.
    let steps = (0..200).map(|n| n as f32 * 0.25 - 25.0);
    let step = |far: f32| [gate[0] + into[0] * far, gate[1] + into[1] * far];
    let wall = steps.into_iter().find(|far| hollow.holds(step(*far)));
    let [x, z] = step(wall.unwrap_or(0.0) + DOOR[1] / 2.0);
    let source = r.rule(
        None,
        "main door",
        "the main door",
        "as large as the great halls of a mountain need",
    );
    r.things.push(Thing {
        stand: Stand::GreatDoor,
        x,
        z,
        w: DOOR[0],
        d: DOOR[1],
        turn: into[0].atan2(-into[1]),
        high: DOOR[2],
        source,
        lot: None,
    });
    outside::lay(r, spots, gate, [x, z]);
}

/// How much higher than its wall the roof is over a spot, in metres. Its low folds are where the walls are.
pub fn roof(p: V2) -> f32 {
    let wave = |a: f32, b: f32, s: f32| (p[0] / a + p[1] / b + s).sin();
    let sum = wave(41.0, 67.0, 0.4) + wave(-29.0, 53.0, 1.9) + 0.6 * wave(17.0, -23.0, 0.0);
    RISE * (0.5 + 0.5 * sum / 2.6)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_outline_has_the_open_on_one_side() {
        let mut h = Hollow {
            x0: 0.0,
            z0: 0.0,
            w: 20,
            h: 20,
            open: vec![false; 400],
        };
        h.round([76.0, 76.0], 40.0);
        let lines = h.outline();
        assert!(lines.len() > 20);
        for [a, b] in lines {
            let m = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
            let out = [-(b[1] - a[1]), b[0] - a[0]].map(|v| v / gap(a, b) * 2.0);
            assert!(!h.holds([m[0] + out[0], m[1] + out[1]]), "{m:?}");
            assert!(h.holds([m[0] - out[0], m[1] - out[1]]), "{m:?}");
        }
    }
}
