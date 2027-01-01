//! A ride on the Shared Wagon or the Shared Boat: it goes by itself, and one looks around.

use crate::Wanderer;
use atlas::End;
use land::{Station, Trip};
use look::{Coach, SEATS};
use walk::{Purse, Spot, Walker};
use wasm_bindgen::prelude::*;

/// Metres a second, and how many while Run is held. By the first one it takes some minutes from one circle to the next.
const PACE: [f64; 2] = [7.0, 28.0];
/// How fast it gets there, in metres a second for every second.
const GAINS: f64 = 5.0;
/// How far to the right of the middle of the road it keeps, and how fast it changes sides to get past somebody.
const RIGHT: f64 = 1.45;
const ASIDE: f64 = 2.4;
/// How fast it goes behind somebody.
const BEHIND: f64 = 2.0;
/// How high the eyes of somebody on a bench are over it, in metres.
const EYES: f32 = 1.05;
/// How near one has to be to a wagon that waits, to a gate, and to a boat, in metres.
const REACH: [f64; 3] = [9.0, 12.0, 45.0];
/// From how far one sees the boats at a dock.
const SEEN: f64 = 900.0;

/// The spots of a town from which one gets on a boat that is out of reach.
pub type Shores = std::cell::RefCell<(String, Vec<(Spot, Station)>)>;

/// Somebody's ride.
pub struct Drive {
    pub(crate) trip: Trip,
    /// How far it is on its way, and how fast it goes.
    pub(crate) far: f64,
    pace: f64,
    /// Which way it went before.
    pub(crate) way: Spot,
    /// How far to the right of the middle of the road it is.
    side: f64,
}

#[wasm_bindgen]
impl Wanderer {
    /// Where one can ride to from here, the nearest first, a line each: the id of the place, how many days it is, and what
    /// a seat costs, in pearls. Nothing where no wagon and no boat goes.
    pub fn rides(&self) -> String {
        let trips = self.station().zip(self.land.as_ref());
        let trips = trips.map_or(vec![], |(from, land)| land.trips(&from));
        let line = |t: &Trip| format!("{}\t{}\t{}", t.to, t.days, t.fare);
        trips.iter().map(line).collect::<Vec<_>>().join("\n")
    }

    /// Pays for a seat and gets on, to one of those places. Says whether one did.
    pub fn board(&mut self, to: &str) -> bool {
        let Some((from, land)) = self.station().zip(self.land.as_ref()) else {
            return false;
        };
        let Some(trip) = land.trips(&from).into_iter().find(|t| t.to == to) else {
            return false;
        };
        if !self.purse.pay(trip.fare) {
            return false;
        }
        // From where the wagon waits, or from the gate.
        let far = if self.outside() && !trip.afloat(land, 0.0) {
            trip.begins(&from)
        } else {
            0.0
        };
        let (_, way) = trip.at(land, far);
        self.walker = Walker::new(self.walker.at, way[0].atan2(-way[1]));
        self.drive = Some(Drive {
            trip,
            far,
            pace: 0.0,
            way,
            side: RIGHT,
        });
        self.go_along(0.0, false);
        true
    }

    /// How many pearls somebody has. Nothing for a purse that never gets empty.
    pub fn purse(&self) -> Option<u32> {
        match self.purse {
            Purse::Endless => None,
            Purse::Holds(pearls) => Some(pearls),
        }
    }

    /// Where the ride goes: the id of the place. Nothing for somebody on their own feet.
    pub fn rides_to(&self) -> String {
        let drive = self.drive.as_ref();
        drive.map_or_else(String::new, |d| d.trip.to.clone())
    }
}

impl Wanderer {
    /// Where one could get on: a wagon that waits beside the road, or the gate or the dock of a town.
    pub(crate) fn station(&self) -> Option<Station> {
        if self.drive.is_some() || self.ride.is_some() || self.flies() {
            return None;
        }
        let (land, there) = (self.land.as_ref()?, self.on_the_land()?);
        let far = |at: Spot| (at[0] - there[0]).hypot(at[1] - there[1]);
        if self.outside() {
            let near = land.built(there, REACH[0]).filter(|b| far(b.at) < REACH[0]);
            return near
                .filter_map(|b| b.station.clone())
                .next()
                .or_else(|| self.boat_near());
        }
        // A boat lies at its dock, and one gets on from the shore.
        if let Some(boat) = self.boat_near() {
            return Some(boat);
        }
        let town = &self.scene.as_ref()?.town;
        let here = self.walker.at.map(|v| v as f32);
        if town.room_at(here).is_some() {
            return None;
        }
        let off = |at: town::V2| f64::from(at[0] - here[0]).hypot(f64::from(at[1] - here[1]));
        let ways = town.exits.iter().filter(|e| e.kind != "boat");
        let exit = ways.min_by(|a, b| off(a.at).total_cmp(&off(b.at)));
        let exit = exit.filter(|e| off(e.at).min(off(town.gate(e))) < REACH[1])?;
        let gate = land.seat(&town.id)?.there(town.gate(exit).map(f64::from));
        land.station_at(&town.id, gate, 1.0)
    }

    fn boat_near(&self) -> Option<Station> {
        let (land, there) = (self.land.as_ref()?, self.on_the_land()?);
        let far = |at: Spot| (at[0] - there[0]).hypot(at[1] - there[1]);
        let near = land.moored(there, REACH[2]);
        let near = near.min_by(|a, b| far(a.1).total_cmp(&far(b.1)));
        near.map(|(station, ..)| station.clone())
            .or_else(|| self.boat_below())
    }

    /// Where nobody gets to the water, as at the cliffs of Waterfall, one gets on from as near to it as one can.
    fn boat_below(&self) -> Option<Station> {
        if self.outside() {
            return None;
        }
        let here = self.place();
        let mut shores = self.shores.borrow_mut();
        if shores.0 != here {
            let (land, scene) = (self.land.as_ref()?, self.scene.as_ref()?);
            let seat = land.seat(&here)?;
            let boats = land.moored(seat.at, f64::INFINITY);
            let boats = boats.filter(|(s, ..)| s.of == End::Place(here.clone()));
            let shore = |(station, at, _): &(Station, Spot, Spot)| {
                let own = seat.own(*at);
                let shore = scene.town.landing(own.map(|v| v as f32)).map(f64::from);
                let far = (shore[0] - own[0]).hypot(shore[1] - own[1]);
                (far > REACH[2]).then(|| (shore, station.clone()))
            };
            let found = boats.filter_map(shore).collect();
            *shores = (here, found);
        }
        let at = self.walker.at;
        let near = |s: &&(Spot, Station)| (s.0[0] - at[0]).hypot(s.0[1] - at[1]) < REACH[1];
        shores
            .1
            .iter()
            .find(near)
            .map(|(_, station)| station.clone())
    }

    /// The boats that lie near, in the metres of the town that one is at.
    pub(crate) fn boats(&self) -> Vec<Coach> {
        let there = self.land.as_ref().zip(self.on_the_land());
        let Some((land, there)) = there else {
            return vec![];
        };
        let here = self.place();
        let Some(seat) = land.seat(&here) else {
            return vec![];
        };
        // At a dock a boat lies on its town's own water, which is as high as the ground there.
        let high = |at: Spot| {
            let own = seat.own(at);
            let scene = self.scene.as_ref();
            if seat.off(at) <= 0.0 {
                return scene.map_or(0.0, |s| s.town.rise(own.map(|v| v as f32)).into());
            }
            let field = scene.and_then(|s| self.open_country(s).field);
            field.map_or(0.0, |f| f.height(own))
        };
        let boat = |(_, at, way): &(Station, Spot, Spot)| Coach {
            at: [seat.own(*at)[0], high(*at), seat.own(*at)[1]].map(|v| v as f32),
            way: way.map(|v| v as f32),
            step: 0.0,
            afloat: true,
        };
        land.moored(there, SEEN).map(boat).collect()
    }

    /// What somebody can do here about a ride: `board`, `leave`, or nothing.
    pub(crate) fn hop(&self) -> &'static str {
        if self.drive.is_some() {
            // Nobody gets off in the middle of the water.
            if self.afloat() { "" } else { "leave" }
        } else if self.station().is_some() {
            "board"
        } else {
            ""
        }
    }

    fn afloat(&self) -> bool {
        let there = self.drive.as_ref().zip(self.land.as_ref());
        there.is_some_and(|(d, land)| d.trip.afloat(land, d.far))
    }

    /// Goes on with the ride.
    pub(crate) fn go_along(&mut self, seconds: f64, run: bool) {
        // A slow frame doesn't throw anybody ahead.
        let seconds = seconds.min(0.25);
        let there = self.drive.as_ref().zip(self.land.as_ref());
        let there = there.map(|(d, land)| d.trip.at(land, d.far));
        let [slower, comes] = there.map_or([false; 2], |(at, way)| self.before(at, way));
        let (Some(drive), Some(land)) = (&mut self.drive, &self.land) else {
            return;
        };
        let left = drive.trip.long - drive.far;
        // It slows down before it gets there, and stays behind somebody until nobody comes the other way.
        let most = PACE[usize::from(run)].min((left * GAINS * 2.0).max(0.0).sqrt().max(1.0));
        let most = if slower && comes {
            BEHIND.min(most)
        } else {
            most
        };
        let side = if slower && !comes { -RIGHT } else { RIGHT };
        let shift = ASIDE * seconds * (1.0 + drive.pace / 12.0);
        drive.side += (side - drive.side).clamp(-shift, shift);
        let gains = GAINS * seconds * if run { 3.0 } else { 1.0 };
        drive.pace = if drive.pace < most {
            (drive.pace + gains).min(most)
        } else {
            (drive.pace - gains * 4.0).max(most)
        };
        drive.far = (drive.far + drive.pace * seconds).min(drive.trip.long);
        let (at, way) = drive.trip.at(land, drive.far);
        // The head turns with the wagon.
        let turned = |w: Spot| w[0].atan2(-w[1]);
        let by = turned(way) - turned(drive.way);
        let by =
            (by + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
        drive.way = way;
        let there = drive.far >= drive.trip.long - 0.5;
        self.walker.look(by, 0.0);
        let back = f64::from(SEATS[usize::from(self.afloat())][1]);
        let here = self.place();
        let Some(seat) = self.land.as_ref().and_then(|l| l.seat(&here)) else {
            return;
        };
        let side = self.drive.as_ref().map_or(0.0, |d| d.side);
        self.walker.at = seat.own([
            at[0] - way[0] * back - way[1] * side,
            at[1] - way[1] * back + way[0] * side,
        ]);
        if there {
            self.arrive();
        }
    }

    /// At its end one gets off, as soon as the town is there: before its gate, or on the shore beside its dock.
    fn arrive(&mut self) {
        let Some((drive, land)) = self.drive.as_ref().zip(self.land.as_ref()) else {
            return;
        };
        let here = self.place();
        let (Some(seat), Some(to)) = (land.seat(&here), land.seat(&drive.trip.to)) else {
            return;
        };
        // One goes into a mountain by its gate, as on foot, and its town is raised only then.
        let closed = to.site.closed;
        if !closed && here != drive.trip.to {
            return;
        }
        let (end, way) = drive.trip.at(land, drive.trip.long);
        let yaw = way[0].atan2(-way[1]);
        let on = |back: f64, aside: f64| {
            let to = [
                way[0] * back + way[1] * aside,
                way[1] * back - way[0] * aside,
            ];
            [end[0] - to[0], end[1] - to[1]]
        };
        if drive.trip.afloat(land, drive.trip.long) {
            let dock = seat.own(end).map(|v| v as f32);
            let scene = self.scene.as_ref();
            if let Some(at) = scene.map(|s| s.town.landing(dock)) {
                self.put(at, yaw);
            }
            return;
        }
        let at = seat.own(if closed { on(1.0, 0.0) } else { on(5.0, 2.0) });
        self.drive = None;
        self.walker = Walker::new(at, yaw);
    }

    /// Gets off on the way, beside the wagon.
    pub(crate) fn hop_off(&mut self) {
        let Some(drive) = self.drive.take() else {
            return;
        };
        let yaw = self.walker.yaw;
        let Some(scene) = &self.scene else { return };
        let Some(land) = &self.land else { return };
        let Some(seat) = land.seat(&scene.town.id) else {
            return;
        };
        let (at, way) = drive.trip.at(land, drive.far);
        let open = self.open_country(scene);
        let beside = |far: f64| seat.own([at[0] - way[1] * far, at[1] + way[0] * far]);
        let free = |at: &Spot| walk::Land::holds(&open, *at);
        let spots = [4.2, -2.4, 5.4, -4.0, 0.0].map(beside);
        let spot = spots.into_iter().find(free).unwrap_or(spots[4]);
        self.walker = Walker::new(spot, yaw);
    }

    /// What one rides on, in the metres of the town that one is at.
    pub(crate) fn coach(&self) -> Option<Coach> {
        let (drive, land) = self.drive.as_ref().zip(self.land.as_ref())?;
        let scene = self.scene.as_ref()?;
        let field = self.open_country(scene).field?;
        let (at, way) = drive.trip.at(land, drive.far);
        let own = field
            .seat
            .own([at[0] - way[1] * drive.side, at[1] + way[0] * drive.side]);
        Some(Coach {
            at: [own[0], field.height(own), own[1]].map(|v| v as f32),
            way: way.map(|v| v as f32),
            step: (drive.far / 1.8).fract() as f32,
            afloat: self.afloat(),
        })
    }

    /// How fast the ride goes, in metres a second.
    pub(crate) fn drives_at(&self) -> f32 {
        self.drive.as_ref().map_or(0.0, |d| d.pace as f32)
    }

    /// How high the eyes are of somebody who rides.
    pub(crate) fn eyes_on_the_coach(&self) -> Option<f32> {
        let coach = self.coach()?;
        let bob = if self.steady || coach.afloat {
            0.0
        } else {
            (coach.step * std::f32::consts::TAU).sin() * 0.03
        };
        Some(coach.at[1] + SEATS[usize::from(coach.afloat)][0] + EYES + bob)
    }
}
