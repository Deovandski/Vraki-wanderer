//! The trip from one town to the next, for the small map: "goes into a extended mode to show the trip journey from one
//! city to the next" (Deovandski, 2026-12-31). The page draws it (`src/scripts/walk/trip.ts`).

use crate::Wanderer;
use land::{Journey, Way as Road};
use town::Kind;
use walk::Spot;
use wasm_bindgen::prelude::*;

/// How near a road one comes to be on the way along it, and how far away one still is, in metres: on the ground, and in
/// the air. Whoever only crosses one goes on to where they went.
const REACH: [[f64; 2]; 2] = [[60.0, 400.0], [200.0, 900.0]];
/// How far apart the spots of its line are, in metres.
const APART: f64 = 24.0;

/// Where somebody comes from who is out on the land.
#[derive(Default)]
pub struct Way {
    /// The town that they were in last.
    left: String,
    /// By which road they go, when they go by themselves.
    found: Option<Journey>,
    /// Far from every road: straight from the one town to the other.
    across: Option<[Spot; 2]>,
}

#[wasm_bindgen]
impl Wanderer {
    /// The trip that somebody is on who rides or is out on the land: the ids of the town they left and of the next one,
    /// how far they are and how long all of it is, in metres, divided by tabs. Nothing in a town.
    pub fn trip(&mut self) -> String {
        self.leave();
        let Some((land, there)) = self.land.as_ref().zip(self.on_the_land()) else {
            return String::new();
        };
        if let Some(d) = &self.drive {
            let left = &self.journey.left;
            return format!("{left}\t{}\t{:.0}\t{:.0}", d.trip.to, d.far, d.trip.long);
        }
        if !self.outside() {
            return String::new();
        }
        let last = self.journey.found.take();
        let reach = REACH[usize::from(self.flies())][usize::from(last.is_some())];
        let found = land.journey(&self.journey.left, there, reach, last);
        let Some((journey, far)) = found else {
            return self.trip_across(there).unwrap_or_default();
        };
        let (from, trip) = (&journey.from, &journey.trip);
        let line = format!("{from}\t{}\t{far:.0}\t{:.0}", trip.to, trip.long);
        self.journey.found = Some(journey);
        line
    }

    /// The way of [`Wanderer::trip`] from above: metres of the land to the east and to the south, spot after spot.
    pub fn trip_line(&self) -> Vec<f64> {
        let Some(land) = &self.land else {
            return vec![];
        };
        let ride = self.drive.as_ref().map(|d| &d.trip);
        let trip = ride.or(self.journey.found.as_ref().map(|j| &j.trip));
        let across = || self.journey.across.map_or(vec![], |ends| ends.concat());
        trip.map_or_else(across, |t| t.line(land, APART).concat())
    }

    /// Where the walker is on the land, in those metres, and which way it looks, or its wagon goes.
    pub fn on_land(&self) -> Vec<f64> {
        let Some([x, z]) = self.on_the_land() else {
            return vec![];
        };
        let way = self.drive.as_ref().map(|d| d.way[0].atan2(-d.way[1]));
        vec![x, z, way.unwrap_or(self.walker.yaw)]
    }

    /// Every town of the land, a line each: its id and where its middle is, in those metres.
    pub fn towns(&self) -> String {
        let seats = self.land.as_ref().map_or(&[][..], |l| l.seats());
        let line = |s: &land::Seat| format!("{}\t{:.0}\t{:.0}", s.site.id, s.at[0], s.at[1]);
        seats.iter().map(line).collect::<Vec<_>>().join("\n")
    }

    /// The land from above around one of its spots: so many cells across and down, each so many metres wide. Its size
    /// first, and then four bytes a cell, like [`Wanderer::ground_map`].
    pub fn land_map(&self, x: f64, z: f64, cell: f64, wide: usize, high: usize) -> Vec<u8> {
        let Some((scene, land)) = self.scene.as_ref().zip(self.land.as_ref()) else {
            return vec![];
        };
        let size = [wide, high];
        let corner: Spot = [x - cell * wide as f64 / 2.0, z - cell * high as f64 / 2.0];
        let next = self.next.as_ref().map(|n| &n.scene.town);
        let raised = [Some(&scene.town), next].into_iter().flatten();
        let raised: Vec<_> = raised
            .filter_map(|t| Some((t, land.seat(&t.id).filter(|s| !s.site.sealed())?)))
            .collect();
        let mut kinds: Vec<Kind> = Vec::with_capacity(wide * high);
        for j in 0..high {
            for i in 0..wide {
                let there = [
                    corner[0] + (i as f64 + 0.5) * cell,
                    corner[1] + (j as f64 + 0.5) * cell,
                ];
                let town = raised.iter().find(|(_, seat)| seat.off(there) < 0.0);
                kinds.push(if let Some((town, seat)) = town {
                    let own = seat.own(there);
                    town.ground.at(own[0] as f32, own[1] as f32)
                } else if let Some(piece) = self.around.at(there) {
                    let from = piece.corner();
                    piece.kind(there[0] - from[0], there[1] - from[1])
                } else {
                    let map = there.map(|v| v / land::SCALE);
                    Kind::of_letter(self.country.scenery.at(map))
                });
            }
        }
        // From higher up a road is thinner than a cell, and the pieces around the walker end somewhere.
        let mut draw = |road: &Road| {
            for ends in road.line.windows(2) {
                let long = (ends[1][0] - ends[0][0]).hypot(ends[1][1] - ends[0][1]);
                let steps = (long / cell).ceil().max(1.0) as usize;
                for n in 0..steps {
                    let t = n as f64 / steps as f64;
                    let at = [0, 1].map(|i| {
                        let v = ends[0][i] + (ends[1][i] - ends[0][i]) * t;
                        ((v - corner[i]) / cell).floor()
                    });
                    if (0..2).all(|i| at[i] >= 0.0 && at[i] < size[i] as f64) {
                        kinds[at[1] as usize * wide + at[0] as usize] = road.kind;
                    }
                }
            }
        };
        let far = cell * wide.max(high) as f64;
        land.ways()
            .iter()
            .filter(|w| w.near([x, z], far))
            .for_each(&mut draw);
        let mut out = Vec::with_capacity(8 + kinds.len() * 4);
        out.extend(size.iter().flat_map(|n| (*n as u32).to_le_bytes()));
        for kind in kinds {
            let c = look::palette::ground(kind)[0];
            out.extend([(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]);
        }
        out
    }
}

impl Wanderer {
    /// The same far from every road: straight to a town with a name, the nearest one that lies ahead.
    fn trip_across(&mut self, there: Spot) -> Option<String> {
        let land = self.land.as_ref()?;
        let from = land.seat(&self.journey.left)?;
        let gap = |a: Spot, b: Spot| (a[0] - b[0]).hypot(a[1] - b[1]);
        let others = land.seats().iter().filter(|s| s.site.id != from.site.id);
        let named = others.filter(|s| !s.site.id.starts_with("unnamed-"));
        // One that lies back counts for ten times as far as one straight on.
        let ahead = |to: Spot| {
            let (gone, left) = (gap(there, from.at), gap(to, there));
            let on = [0, 1].map(|i| (there[i] - from.at[i]) * (to[i] - there[i]));
            left * (1.2 - (on[0] + on[1]) / (gone * left).max(1.0))
        };
        let to = named.min_by(|a, b| ahead(a.at).total_cmp(&ahead(b.at)))?;
        // From the edge of the one to the edge of the other: a city is as wide as the way to a village beside it.
        let edge = |of: &land::Seat, to: Spot| {
            const STEP: f64 = 20.0;
            let steps = (gap(of.at, to) / STEP).ceil().max(1.0);
            let mut on = (0..=steps as usize).map(|n| {
                let t = n as f64 / steps;
                [0, 1].map(|i| of.at[i] + (to[i] - of.at[i]) * t)
            });
            on.find(|p| of.off(*p) > 0.0).unwrap_or(of.at)
        };
        let ends = [edge(from, to.at), edge(to, from.at)];
        let [a, b] = ends;
        let long = gap(a, b).max(1.0);
        let on = [0, 1].map(|i| (there[i] - a[i]) * (b[i] - a[i]) / long);
        let far = (on[0] + on[1]).clamp(0.0, long);
        self.journey.across = Some(ends);
        let line = format!("{}\t{}\t{far:.0}\t{long:.0}", from.site.id, to.site.id);
        Some(line)
    }

    /// Remembers the town that one leaves.
    pub(crate) fn leave(&mut self) {
        let here = self.place();
        if self.journey.left != here && (self.journey.left.is_empty() || !self.outside()) {
            self.journey.left = here;
            self.journey.found = None;
        }
    }
}
