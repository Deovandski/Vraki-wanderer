//! What a building takes away from a sound behind it.
//!
//! Sound goes around a house and over its roof. The longer that way is than the straight one, the quieter and the duller
//! it gets, which is also how it is outdoors. At a corner both ways are equally long, so nothing jumps there.

use std::collections::HashMap;
use town::{Cover, Town, V2};

/// From how near one looks for buildings, in metres, and how far one may walk before that is done again.
const NEAR: f32 = 120.0;
const MOVED: f32 = 8.0;
/// How much of a gap between two houses is none, on each side of both.
const GAP: f32 = 0.4;
/// So many metres more take half of the most that can be taken away.
const HALF: f32 = 0.8;
/// More houses than that in a row, and the way goes over the roofs.
const ROW: usize = 8;
/// How long it takes something that goes on to get used to it, in seconds.
const EASE: f64 = 0.3;

#[derive(Debug, Clone)]
struct House {
    /// Its corners as they are, and with half of a gap around them.
    own: Vec<V2>,
    wide: Vec<V2>,
    high: f32,
    at: V2,
    reach: f32,
}

/// The buildings of a town, for the ears.
#[derive(Debug, Clone, Default)]
pub struct Behind {
    town: String,
    all: Vec<House>,
    /// Those that are near, from where.
    near: Vec<usize>,
    from: Option<V2>,
    /// How much is taken away from what goes on, and since when.
    eased: HashMap<(String, usize), (f32, f64)>,
}

fn sub(a: V2, b: V2) -> V2 {
    [a[0] - b[0], a[1] - b[1]]
}
fn cross(a: V2, b: V2) -> f32 {
    a[0] * b[1] - a[1] * b[0]
}
fn gap(a: V2, b: V2) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn holds(corners: &[V2], p: V2) -> bool {
    let next = corners.iter().cycle().skip(1);
    corners
        .iter()
        .zip(next)
        .all(|(a, b)| cross(sub(*b, *a), sub(p, *a)) >= 0.0)
}

/// From where to where of a line, 0 to 1, a house is in its way.
fn crossed(corners: &[V2], a: V2, b: V2) -> Option<[f32; 2]> {
    let way = sub(b, a);
    let (mut from, mut to) = (0.0f32, 1.0f32);
    let next = corners.iter().cycle().skip(1);
    for (p, q) in corners.iter().zip(next) {
        let side = sub(*q, *p);
        // How far within that side the line begins, and how that changes along it.
        let (begins, gains) = (cross(side, sub(a, *p)), cross(side, way));
        if gains.abs() < 1e-6 {
            if begins < 0.0 {
                return None;
            }
            continue;
        }
        let at = -begins / gains;
        if gains > 0.0 {
            from = from.max(at);
        } else {
            to = to.min(at);
        }
        if from >= to {
            return None;
        }
    }
    ((to - from) * way[0].hypot(way[1]) > 0.02).then_some([from, to])
}

/// A thread pulled tight from one spot to another, with all these on its inner side.
fn thread(a: V2, b: V2, over: &[V2]) -> Vec<V2> {
    let mut way = vec![a];
    let mut left: Vec<V2> = over.to_vec();
    left.push(b);
    while let Some(&here) = way.last() {
        // The next one is the one that has all the others on one side.
        let mut next = left[0];
        for p in &left[1..] {
            let turn = cross(sub(next, here), sub(*p, here));
            if turn > 1e-5 || (turn.abs() <= 1e-5 && gap(*p, here) > gap(next, here)) {
                next = *p;
            }
        }
        way.push(next);
        if next == b || way.len() > over.len() + 1 {
            break;
        }
        left.retain(|p| *p != next);
    }
    way
}

fn long(way: &[V2]) -> f32 {
    way.windows(2).map(|w| gap(w[0], w[1])).sum()
}

impl Behind {
    /// Looks around for the buildings that count now.
    pub fn look(&mut self, town: &Town, at: V2) {
        if self.town != town.id {
            *self = Behind::of(&town.covers());
            self.town.clone_from(&town.id);
        }
        if self.from.is_some_and(|f| gap(f, at) < MOVED) {
            return;
        }
        self.from = Some(at);
        let near = |h: &House| gap(h.at, at) - h.reach < NEAR;
        let all = self.all.iter().enumerate();
        self.near = all.filter(|(_, h)| near(h)).map(|(n, _)| n).collect();
    }

    fn of(covers: &[Cover]) -> Behind {
        let house = |c: &Cover| {
            let many = c.corners.len() as f32;
            let sum = c
                .corners
                .iter()
                .fold([0.0, 0.0], |s, p| [s[0] + p[0], s[1] + p[1]]);
            let at = [sum[0] / many, sum[1] / many];
            let reach = c.corners.iter().map(|p| gap(*p, at)).fold(0.0, f32::max);
            let out = |p: &V2| {
                let much = 1.0 + GAP * std::f32::consts::SQRT_2 / gap(*p, at).max(0.1);
                [at[0] + (p[0] - at[0]) * much, at[1] + (p[1] - at[1]) * much]
            };
            House {
                wide: c.corners.iter().map(out).collect(),
                own: c.corners.clone(),
                high: c.high,
                at,
                reach: reach + GAP * std::f32::consts::SQRT_2,
            }
        };
        Behind {
            all: covers.iter().map(house).collect(),
            ..Behind::default()
        }
    }

    /// How much longer the way of a sound is than the straight one, in metres: 0 when nothing is between.
    fn around(&self, ears: [f32; 3], at: [f32; 3]) -> f32 {
        let (a, b) = ([ears[0], ears[2]], [at[0], at[2]]);
        let straight = gap(a, b);
        if straight < 0.5 {
            return 0.0;
        }
        // Whoever is in a house, or stands in front of its wall, isn't behind it.
        let shape = |h: &'_ House| -> Option<Vec<V2>> {
            if holds(&h.own, a) || holds(&h.own, b) {
                None
            } else if holds(&h.wide, a) || holds(&h.wide, b) {
                Some(h.own.clone())
            } else {
                Some(h.wide.clone())
            }
        };
        let high = |t: f32| ears[1] + (at[1] - ears[1]) * t;
        let mut first: Vec<(usize, Vec<V2>)> = vec![];
        let mut roofs: Vec<V2> = vec![];
        for n in &self.near {
            let h = &self.all[*n];
            // Most of them are nowhere near the line.
            let off = cross(sub(b, a), sub(h.at, a)).abs() / straight;
            if off > h.reach || h.high <= ears[1].min(at[1]) {
                continue;
            }
            let Some(corners) = shape(h) else { continue };
            let Some([from, to]) = crossed(&corners, a, b) else {
                continue;
            };
            if h.high <= high(from).min(high(to)) {
                continue;
            }
            roofs.extend([from, to].map(|t| [t * straight, h.high]));
            first.push((*n, corners));
        }
        if first.is_empty() {
            return 0.0;
        }
        let (low, end) = ([0.0, ears[1]], [straight, at[1]]);
        roofs.retain(|p| p[1] > high(p[0] / straight));
        let over = long(&thread(low, end, &roofs)) - long(&[low, end]);
        // Nobody goes farther around than over the roof, so only houses within that much of the way count.
        let within = |h: &House| gap(h.at, a) + gap(h.at, b) - 2.0 * h.reach < straight + over;
        let others: Vec<(usize, Vec<V2>)> = self
            .near
            .iter()
            .filter(|n| !first.iter().any(|f| f.0 == **n))
            .map(|n| (*n, &self.all[*n]))
            .filter(|(_, h)| h.high > ears[1].min(at[1]) && within(h))
            .filter_map(|(n, h)| Some((n, shape(h)?)))
            .collect();
        [1.0, -1.0]
            .into_iter()
            .map(|side| Self::beside(a, b, side, &first, &others, straight + over) - straight)
            .fold(over, f32::min)
            .max(0.0)
    }

    /// How long the way is on one side of all that is in it.
    fn beside(
        a: V2,
        b: V2,
        side: f32,
        first: &[(usize, Vec<V2>)],
        others: &[(usize, Vec<V2>)],
        most: f32,
    ) -> f32 {
        // Seen in a mirror, the other side is this one.
        let seen = |p: &V2| [p[0], p[1] * side];
        let (from, to) = (seen(&a), seen(&b));
        let of = |corners: &[V2]| -> Vec<V2> {
            let all = corners.iter().map(seen);
            all.filter(|p| cross(sub(to, from), sub(*p, from)) > 0.0)
                .collect()
        };
        let mut posts: Vec<V2> = first.iter().flat_map(|f| of(&f.1)).collect();
        let mut used: Vec<usize> = vec![];
        for _ in 0..ROW {
            let way = thread(from, to, &posts);
            let length = long(&way);
            if length >= most {
                return most;
            }
            let way: Vec<V2> = way.iter().map(seen).collect();
            let stands = |c: &[V2]| way.windows(2).any(|w| crossed(c, w[0], w[1]).is_some());
            let more: Vec<_> = others
                .iter()
                .filter(|o| !used.contains(&o.0) && stands(&o.1))
                .collect();
            if more.is_empty() {
                return length;
            }
            for (n, corners) in more {
                used.push(*n);
                posts.extend(of(corners));
            }
        }
        most
    }

    /// How much of what a building can take away it takes from a sound at a spot, 0 to 1.
    pub fn shade(&self, ears: [f32; 3], at: [f32; 3]) -> f32 {
        let more = self.around(ears, at);
        more / (more + HALF)
    }

    /// The same for something that goes on: it gets there little by little.
    pub fn eased(&mut self, cue: &str, n: usize, target: f32, now: f64) -> f32 {
        let key = (cue.to_string(), n);
        let last = self.eased.get(&key).filter(|l| now - l.1 < 1.0);
        let much = last.map_or(target, |(was, when)| {
            was + (target - was) * (1.0 - (-(now - when) / EASE).exp()) as f32
        });
        self.eased.insert(key, (much, now));
        much
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn house([x, z]: V2, [w, d]: V2, high: f32) -> Cover {
        let (w, d) = (w / 2.0, d / 2.0);
        Cover {
            corners: vec![
                [x - w, z - d],
                [x + w, z - d],
                [x + w, z + d],
                [x - w, z + d],
            ],
            high,
        }
    }

    fn town(covers: &[Cover]) -> Behind {
        let mut b = Behind::of(covers);
        b.near = (0..b.all.len()).collect();
        b
    }

    const LOW: f32 = 1.5;

    #[test]
    fn nothing_between_takes_nothing() {
        let b = town(&[house([0.0, 0.0], [10.0, 10.0], 9.0)]);
        assert_eq!(b.shade([-20.0, LOW, 8.0], [20.0, LOW, 8.0]), 0.0);
        // Beside it, both on the same side.
        assert_eq!(b.shade([-20.0, LOW, 0.0], [-8.0, LOW, 0.0]), 0.0);
        // From high up over the roof.
        assert_eq!(b.shade([-20.0, 40.0, 0.0], [20.0, 10.0, 0.0]), 0.0);
    }

    #[test]
    fn a_house_takes_more_the_deeper_one_is_behind_it() {
        let b = town(&[house([0.0, 0.0], [10.0, 10.0], 9.0)]);
        let at = |z: f32| b.shade([-15.0, LOW, z], [15.0, LOW, z]);
        assert!(at(5.3) < 0.1, "{}", at(5.3));
        assert!(at(0.0) > at(3.0) && at(3.0) > at(5.0), "{}", at(0.0));
        assert!(at(0.0) > 0.4, "{}", at(0.0));
        // Whoever walks around the corner hears no jump, a step of ten centimetres at a time.
        for n in 0..120 {
            let z = -6.0 + n as f32 * 0.1;
            assert!((at(z) - at(z + 0.1)).abs() < 0.05, "at {z}");
        }
    }

    #[test]
    fn a_row_of_houses_is_one_wall() {
        let row = |step: f32| {
            let all: Vec<Cover> = (-9..=9)
                .map(|n| house([0.0, n as f32 * step], [8.0, 7.0], 9.0))
                .collect();
            town(&all)
        };
        let glued = row(7.3);
        let across = |b: &Behind, z: f32| b.shade([-12.0, LOW, z], [14.0, LOW, z]);
        let all: Vec<f32> = (0..80).map(|n| across(&glued, n as f32 * 0.1)).collect();
        let (low, most) = (
            all.iter().copied().fold(1.0, f32::min),
            all.iter().copied().fold(0.0, f32::max),
        );
        assert!(low > 0.6 && most - low < 0.12, "{low} to {most}");
        // Through an alley of four metres one hears it well.
        let alleys = row(11.0);
        assert!(across(&alleys, 5.5) < 0.01, "{}", across(&alleys, 5.5));
        assert!(across(&alleys, 0.0) < low);
    }

    #[test]
    fn whoever_is_inside_is_not_behind() {
        let b = town(&[house([0.0, 0.0], [10.0, 10.0], 9.0)]);
        assert_eq!(b.shade([0.0, LOW, 0.0], [20.0, LOW, 0.0]), 0.0);
    }

    #[test]
    fn what_goes_on_gets_there_little_by_little() {
        let mut b = Behind::default();
        assert_eq!(b.eased("sea", 0, 0.0, 10.0), 0.0);
        let soon = b.eased("sea", 0, 1.0, 10.07);
        assert!(soon > 0.1 && soon < 0.3, "{soon}");
        assert!(b.eased("sea", 0, 1.0, 10.9) > 0.9);
    }
}
