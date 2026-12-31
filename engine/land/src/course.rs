//! Where a road goes between two circles.
//!
//! The Atlas only says that it does. A straight line would cross lakes and mountains, so this looks for the easiest way
//! over the Atlas's own ground, as its small roads were found. It takes a moment, so `inspect pack` does it once and the
//! walk reads what came out ([`crate::Link::guess`]). As soon as the Atlas has the course of a road, that goes first.

use crate::ways::{self, Link};
use crate::{Land, Spot};
use atlas::Scenery;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use town::Kind;

/// How wide a step is, in metres.
const STEP: f64 = 48.0;
/// How many steps to every side of its two ends a road may go around something.
const ROOM: i32 = 22;

/// How hard a step over some ground is. A meadow is 10, and so is the sea for a boat.
fn hard(kind: Kind, water: bool) -> u32 {
    match kind {
        k if water => {
            if k.wet() {
                10
            } else {
                400
            }
        }
        k if k.wet() => 50,
        Kind::Mountain | Kind::Snow | Kind::Cliff => 45,
        Kind::Rock => 22,
        Kind::Forest | Kind::Redtree | Kind::Desert | Kind::Beach => 13,
        _ => 10,
    }
}

impl Land {
    /// Every road of the outline, and those that a town has beside them, each with a guess where it goes.
    pub fn courses(&self, scenery: &Scenery, links: &[Link]) -> Vec<Link> {
        let plain: Vec<Link> = links
            .iter()
            .map(|l| Link {
                guess: vec![],
                ..l.clone()
            })
            .collect();
        let (lanes, roads): (Vec<Link>, Vec<Link>) = plain.into_iter().partition(|l| l.water);
        let lay = |l: &[Link]| ways::courses(&self.seats, l, &self.circles, &self.stops);
        let all = lay(&roads).into_iter().chain(lay(&lanes));
        let guess = |c: ways::Course| {
            // The Atlas knows better.
            if !c.link.over.is_empty() {
                return c.link;
            }
            Link {
                guess: self.easiest(scenery, c.open(), c.link.water),
                ..c.link
            }
        };
        all.map(guess).collect()
    }

    fn easiest(&self, scenery: &Scenery, [from, to]: [Spot; 2], water: bool) -> Vec<Spot> {
        let cell = |p: Spot| p.map(|v| (v / STEP).round() as i32);
        let (a, b) = (cell(from), cell(to));
        let low = [0, 1].map(|i| a[i].min(b[i]) - ROOM);
        let high = [0, 1].map(|i| a[i].max(b[i]) + ROOM);
        let spot = |c: [i32; 2]| c.map(|v| f64::from(v) * STEP);
        let mut hardness: HashMap<[i32; 2], u32> = HashMap::new();
        let mut hard_at = |c: [i32; 2]| {
            *hardness.entry(c).or_insert_with(|| {
                let at = spot(c);
                let about: Vec<_> = self.about(at, 0.0).collect();
                // A town is no thoroughfare.
                let town = about.iter().any(|s| s.off(at) < 60.0);
                hard(self.wild(scenery, &about, at), water) + if town { 200 } else { 0 }
            })
        };
        let left = |c: [i32; 2]| {
            let [x, y] = [0, 1].map(|i| (c[i] - b[i]).unsigned_abs());
            10 * (10 * x.max(y) + 4 * x.min(y))
        };
        let mut best: HashMap<[i32; 2], (u32, [i32; 2])> = HashMap::from([(a, (0, a))]);
        let mut open = BinaryHeap::from([Reverse((left(a), a))]);
        while let Some(Reverse((cost, at))) = open.pop() {
            if at == b {
                break;
            }
            let here = best[&at].0;
            if cost > here + left(at) {
                continue;
            }
            for (dx, dy) in (-1..=1).flat_map(|x| (-1..=1).map(move |y| (x, y))) {
                let to = [at[0] + dx, at[1] + dy];
                if to == at || (0..2).any(|i| to[i] < low[i] || to[i] > high[i]) {
                    continue;
                }
                let long = if dx != 0 && dy != 0 { 14 } else { 10 };
                let cost = here + long * (hard_at(at) + hard_at(to)) / 2;
                if best.get(&to).is_none_or(|b| cost < b.0) {
                    best.insert(to, (cost, at));
                    open.push(Reverse((cost + left(to), to)));
                }
            }
        }
        let mut line = vec![to];
        let mut at = b;
        while let Some((_, before)) = best.get(&at).filter(|b| b.1 != at) {
            at = *before;
            line.push(spot(at));
        }
        line.pop();
        line.push(from);
        line.reverse();
        let line = simple(&line, STEP * 0.8);
        let inner = line.iter().skip(1).take(line.len().saturating_sub(2));
        inner.map(|p| p.map(f64::round)).collect()
    }
}

/// The same line with fewer spots: none that is left out was farther from it than so many metres.
fn simple(line: &[Spot], most: f64) -> Vec<Spot> {
    let (first, last) = (line[0], line[line.len() - 1]);
    let off = |p: &Spot| ways::nearest_on([first, last], *p).0;
    let far = line.iter().enumerate().skip(1).take(line.len().max(2) - 2);
    let far = far.map(|(n, p)| (off(p), n));
    match far.max_by(|a, b| a.0.total_cmp(&b.0)) {
        Some((far, n)) if far > most => {
            let mut whole = simple(&line[..=n], most);
            whole.pop();
            whole.extend(simple(&line[n..], most));
            whole
        }
        _ => vec![first, last],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_keeps_its_corners_and_nothing_else() {
        let line = [[0.0, 0.0], [10.0, 1.0], [20.0, 0.0], [20.0, 30.0]];
        assert_eq!(
            simple(&line, 5.0),
            vec![[0.0, 0.0], [20.0, 0.0], [20.0, 30.0]]
        );
        assert_eq!(simple(&line[..2], 5.0), line[..2]);
    }
}
