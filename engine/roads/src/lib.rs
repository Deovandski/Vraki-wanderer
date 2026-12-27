//! How many days it is from one place to another, by the Atlas's roads and lanes.
//!
//! The rules are the Atlas's (`world/travel.json`): a circle on a road is a day, and where no road runs one makes so
//! many kilometres a day. Most villages have no road of their own on the world map. This crate walks them to the
//! roads and villages around them in a straight line, which is its own rule and not lore, so such days are "about".

use atlas::{End, MapPlace, Paths, TravelRules, WorldMap};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

/// How far a village without a road looks for one, in kilometres. It always finds the nearest few.
const LOOKS: f64 = 240.0;
const ALWAYS: usize = 3;
/// Days are counted in thousandths, because whole numbers can be compared.
const DAY: f64 = 1000.0;

/// The ways between all places.
pub struct Roads {
    numbers: HashMap<End, usize>,
    names: Vec<End>,
    /// What it costs to pass through: a day for a circle, nothing for a place.
    pass: Vec<u64>,
    /// Where one can go from here, and what the way costs by itself.
    ways: Vec<Vec<(usize, u64)>>,
}

impl Roads {
    /// Joins the stretches of road, and the villages that have none. Flights aren't for travellers.
    pub fn new(map: &WorldMap, paths: &Paths, rules: &TravelRules) -> Roads {
        let mut roads = Roads {
            numbers: HashMap::new(),
            names: vec![],
            pass: vec![],
            ways: vec![],
        };
        let circle = (rules.stage.days_per_circle * DAY) as u64;
        for p in paths.paths.iter().filter(|p| p.on != "air") {
            let (a, b) = (roads.number(&p.a, circle), roads.number(&p.b, circle));
            roads.join(a, b, 0);
        }
        roads.join_villages(map, rules, circle);
        roads
    }

    fn join_villages(&mut self, map: &WorldMap, rules: &TravelRules, circle: u64) {
        let on_road = self.names.len();
        let lives = |p: &&MapPlace| p.kind != "poi" && p.kind != "landmark";
        let mut spots: Vec<(usize, [f64; 2])> = vec![];
        for p in map.places.iter().chain(&map.unnamed).filter(lives) {
            spots.push((self.number(&End::Place(p.id.clone()), circle), [p.x, p.y]));
        }
        for c in &map.circles {
            if let Some(n) = self.numbers.get(&End::Circle(c.id)) {
                spots.push((*n, [c.x, c.y]));
            }
        }
        let km = |a: [f64; 2], b: [f64; 2]| {
            (a[0] - b[0]).hypot(a[1] - b[1]) * map.metres_per_pixel() / 1000.0
        };
        for &(n, at) in spots.iter().filter(|s| s.0 >= on_road) {
            let mut near: Vec<(f64, usize)> = spots
                .iter()
                .filter(|s| s.0 != n)
                .map(|s| (km(at, s.1), s.0))
                .collect();
            near.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (i, &(far, to)) in near.iter().enumerate() {
                if i >= ALWAYS && far > LOOKS {
                    break;
                }
                let joined = far <= rules.off_road.join_km && self.pass[to] > 0;
                let days = if joined {
                    0.0
                } else {
                    far / rules.off_road.km_per_day
                };
                self.join(n, to, (days * DAY) as u64);
            }
        }
    }

    fn number(&mut self, end: &End, circle: u64) -> usize {
        if let Some(n) = self.numbers.get(end) {
            return *n;
        }
        let n = self.names.len();
        self.numbers.insert(end.clone(), n);
        self.names.push(end.clone());
        self.pass.push(match end {
            End::Circle(_) => circle,
            End::Place(_) => 0,
        });
        self.ways.push(vec![]);
        n
    }

    fn join(&mut self, a: usize, b: usize, costs: u64) {
        self.ways[a].push((b, costs));
        self.ways[b].push((a, costs));
    }

    /// The days from one place to every place one can get to, by their ids. Never less than one.
    pub fn days_from(&self, id: &str) -> HashMap<&str, u32> {
        let mut costs = vec![u64::MAX; self.names.len()];
        let mut next = BinaryHeap::new();
        if let Some(&n) = self.numbers.get(&End::Place(id.into())) {
            costs[n] = 0;
            next.push(Reverse((0, n)));
        }
        while let Some(Reverse((cost, n))) = next.pop() {
            if cost > costs[n] {
                continue;
            }
            for &(to, way) in &self.ways[n] {
                let there = cost + way + self.pass[to];
                if there < costs[to] {
                    costs[to] = there;
                    next.push(Reverse((there, to)));
                }
            }
        }
        let days = |c: u64| (c as f64 / DAY).ceil().max(1.0) as u32;
        self.names
            .iter()
            .zip(costs)
            .filter_map(|(end, cost)| match end {
                End::Place(p) if p == id => Some((p.as_str(), 0)),
                End::Place(p) if cost < u64::MAX => Some((p.as_str(), days(cost))),
                _ => None,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two towns with two circles between them, a flight that would be faster, a hamlet 60 km from the first town and a
    /// farm next to the second circle.
    fn small() -> Roads {
        let map = r#"{"size": [400, 100], "scale": {"km_per_px": 1.5}, "places": [
            {"id": "a", "name": "A", "kind": "city", "x": 0, "y": 0}, {"id": "b", "name": "B", "kind": "city", "x": 300, "y": 0},
            {"id": "farm", "name": "Farm", "kind": "village", "x": 200, "y": 20}, {"id": "rock", "name": "Rock", "kind": "landmark", "x": 1, "y": 0}],
            "unnamed": [{"id": "hamlet", "x": -40, "y": 0}], "circles": [{"id": 1, "x": 100, "y": 0}, {"id": 2, "x": 200, "y": 0}]}"#;
        let paths = r#"{"format": 1, "paths": [{"id": "", "a": "a", "b": 1, "on": "land"}, {"id": "", "a": 1, "b": 2, "on": "sea"},
            {"id": "", "a": 2, "b": "b", "on": "land"}, {"id": "", "a": "a", "b": "b", "on": "air"}]}"#;
        let rules =
            r#"{"stage": {"days_per_circle": 1}, "off_road": {"km_per_day": 30, "join_km": 45}}"#;
        Roads::new(
            &WorldMap::read("map", map).unwrap(),
            &Paths::read("paths", paths).unwrap(),
            &TravelRules::read("rules", rules).unwrap(),
        )
    }

    #[test]
    fn a_circle_is_a_day_and_nobody_flies() {
        assert_eq!(small().days_from("a")["b"], 2);
        assert_eq!(small().days_from("b")["a"], 2);
        assert_eq!(small().days_from("a")["a"], 0);
    }

    #[test]
    fn a_village_without_a_road_walks_to_one() {
        let roads = small();
        assert_eq!(roads.days_from("hamlet")["a"], 2, "60 km at 30 a day");
        assert_eq!(roads.days_from("hamlet")["b"], 4);
        assert_eq!(
            roads.days_from("a")["farm"],
            2,
            "it sits on the second circle"
        );
    }

    #[test]
    fn a_landmark_is_no_destination() {
        assert!(!small().days_from("a").contains_key("rock"));
        assert!(small().days_from("nowhere").is_empty());
    }
}
