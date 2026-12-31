//! The way of somebody who walks or flies by a road, from the town they left to the next one with a name.
//!
//! Nobody says where they want to go. It is found from the road that is the nearest: one came there the shortest way from
//! the town, and goes on to the nearest place behind its other end.

use crate::ways::Way;
use crate::{Land, Spot, Trip};
use atlas::End;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// A journey along the roads.
#[derive(Debug, Clone, PartialEq)]
pub struct Journey {
    /// The id of the town one left.
    pub from: String,
    /// The whole way, to [`Trip::to`].
    pub trip: Trip,
}

/// Some roads after each other, each with whether it goes back on it.
type Roads = Vec<(usize, bool)>;

impl Land {
    /// The journey of somebody who left a town and is at most this far from a road, and how far along they are, in metres.
    /// `last` is the one that they were on before: it goes on until another road is clearly nearer.
    pub fn journey(
        &self,
        from: &str,
        at: Spot,
        reach: f64,
        last: Option<Journey>,
    ) -> Option<(Journey, f64)> {
        /// So many metres nearer. Several roads meet at a circle.
        const CLEARLY: f64 = 40.0;
        let near = self.ways().iter().enumerate();
        let near = near.filter(|(_, w)| w.near(at, reach));
        let near = near.map(|(n, w)| (n, w.nearest(at).0));
        let (road, off) = near.min_by(|a, b| a.1.total_cmp(&b.1))?;
        if off > reach {
            return None;
        }
        if let Some(last) = last.filter(|j| j.from == from) {
            let (off_that, far) = last.trip.nearest(self, at);
            if off_that < off + CLEARLY {
                return Some((last, far));
            }
        }
        let found = self.find_journey(from, road)?;
        let (_, far) = found.trip.nearest(self, at);
        Some((found, far))
    }

    fn find_journey(&self, from: &str, road: usize) -> Option<Journey> {
        let way = &self.ways()[road];
        let start = End::Place(from.to_string());
        // One came in by the end that is the nearer one. A road that nothing joins to the town begins where it begins.
        let to = [0, 1].map(|n| self.roads_to(&start, road, |e| *e == way.ends[n]));
        let long = |r: &Option<(Roads, f64)>| r.as_ref().map_or(f64::INFINITY, |(_, long)| *long);
        let back = long(&to[1]) < long(&to[0]);
        let [first, last] = to;
        let before = if back { last } else { first };
        let (mut roads, _) = before.unwrap_or_default();
        roads.push((road, back));
        let end = &way.ends[usize::from(!back)];
        let goes_on = |e: &End| matches!(e, End::Place(id) if id != from && self.named(id));
        let mut to = end.clone();
        if !goes_on(end)
            && let Some((on, _)) = self.roads_to(end, road, goes_on)
            && let Some((n, back)) = on.last().copied()
        {
            to = self.ways()[n].ends[usize::from(!back)].clone();
            roads.extend(on);
        }
        // A road can end at a circle or a shore, where nobody lives.
        let End::Place(to) = to else {
            return None;
        };
        if to.is_empty() || to == from {
            return None;
        }
        let mut trip = self.trip_over(&roads);
        trip.to = to;
        Some(Journey {
            from: from.to_string(),
            trip,
        })
    }

    fn named(&self, id: &str) -> bool {
        self.seat(id).is_some() && !id.starts_with("unnamed-")
    }

    /// The shortest way from an end to one that fits, without one of the roads, and how long it is.
    fn roads_to(
        &self,
        from: &End,
        without: usize,
        fits: impl Fn(&End) -> bool,
    ) -> Option<(Roads, f64)> {
        let mut seen: Vec<End> = vec![];
        let mut found: Vec<(End, Roads, f64)> = vec![(from.clone(), vec![], 0.0)];
        // By whole metres.
        let mut open = BinaryHeap::from([Reverse((0u64, 0usize))]);
        while let Some(Reverse((_, n))) = open.pop() {
            let (at, roads, long) = found[n].clone();
            if fits(&at) {
                return Some((roads, long));
            }
            if seen.contains(&at) {
                continue;
            }
            seen.push(at.clone());
            let all = self.ways().iter().enumerate();
            for (n, way) in all.filter(|(n, _)| *n != without) {
                for back in [false, true] {
                    // A shore has no name, and nothing goes on from there.
                    let ends = &way.ends;
                    let to = &ends[usize::from(!back)];
                    if ends[usize::from(back)] != at || nowhere(to) || seen.contains(to) {
                        continue;
                    }
                    let long = long + Way::long(way);
                    let roads = roads.iter().copied().chain([(n, back)]).collect();
                    found.push((to.clone(), roads, long));
                    open.push(Reverse((long as u64, found.len() - 1)));
                }
            }
        }
        None
    }
}

fn nowhere(end: &End) -> bool {
    matches!(end, End::Place(id) if id.is_empty())
}
