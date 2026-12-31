//! Those whom one meets on the road: traders with their wagons and boats, and guards on patrol.
//!
//! [`Land::going`] says who is under way today. Whoever passes a circle is a day older all at once, and by the date alone
//! everybody in sight would be somewhere else. So whoever is in sight goes on by their own date ([`Met::behind`]), and
//! nobody comes or goes before one's eyes.

use crate::Wanderer;
use land::{Going, Land, Seen};
use look::{Coach, Mesh, Watching};
use town::Person;
use walk::Spot;

/// From how far one sees them, and how far away whoever is new begins at least, before one and behind one's back, in
/// metres.
const SEEN: f64 = 800.0;
const NEW: f64 = 300.0;
const UNSEEN: f64 = 40.0;
/// How long a leap of the clock is, in days, that isn't just the next moment.
const LEAP: f64 = 0.02;

/// Somebody who is near.
struct Met {
    going: Going,
    /// How many days behind the date they are.
    behind: f64,
}

/// Everybody who is near.
#[derive(Default)]
pub struct Company {
    /// The day that those under way were looked up for.
    day: Option<i64>,
    today: Vec<Going>,
    near: Vec<Met>,
    /// The date when it was looked at last.
    date: f64,
}

impl Company {
    /// The clock leaps by some days, because somebody passed a circle.
    pub fn skip(&mut self, days: f64) {
        for m in &mut self.near {
            m.behind += days;
        }
        self.date += days;
    }

    /// Goes on to a date, for somebody at a spot of the land who looks `ahead`.
    fn go_on(
        &mut self,
        land: &Land,
        date: f64,
        light: impl Fn(i64) -> [f64; 2],
        at: Spot,
        ahead: Spot,
    ) {
        let day = date.floor() as i64;
        let leaps = (date - self.date).abs() > LEAP;
        self.date = date;
        if self.day != Some(day) {
            self.day = Some(day);
            self.today = land.going(day, light(day));
        }
        if leaps {
            self.near.clear();
        }
        let far = |s: &Seen| (s.at[0] - at[0]).hypot(s.at[1] - at[1]);
        // Whoever has arrived stays before the gate until one goes away.
        self.near.retain(|m| {
            let s = land.seen(&m.going, date - m.behind);
            far(&s) < if s.there { NEW } else { SEEN * 1.2 }
        });
        for going in self.today.iter().filter(|g| g.on_the_way(date)) {
            let s = land.seen(going, date);
            let away = far(&s);
            let to = [s.at[0] - at[0], s.at[1] - at[1]];
            let behind = to[0] * ahead[0] + to[1] * ahead[1] < 0.0;
            let new = if behind { UNSEEN } else { NEW };
            if away > SEEN
                || !leaps && away < new
                || self.near.iter().any(|m| m.going.key == going.key)
            {
                continue;
            }
            self.near.push(Met {
                going: going.clone(),
                behind: 0.0,
            });
        }
    }

    /// How many there are, and where the nearest is, for the debug screen.
    pub fn words(&self, land: &Land, at: Spot) -> String {
        let to = |s: &Seen| [s.at[0] - at[0], s.at[1] - at[1]];
        let far = |t: &Spot| t[0].hypot(t[1]);
        let all = self
            .seen(land)
            .map(|(s, m)| (to(&s), &land.route(&m.going).name));
        let Some((to, name)) = all.min_by(|a, b| far(&a.0).total_cmp(&far(&b.0))) else {
            return "nobody near".into();
        };
        let side = to[0].atan2(-to[1]).to_degrees().rem_euclid(360.0);
        let many = self.near.len();
        format!("{many} near, {name} {:.0} m away at {side:.0}°", far(&to))
    }

    /// Everybody who is near, where they are now.
    fn seen(&self, land: &Land) -> impl Iterator<Item = (Seen, &Met)> {
        self.near
            .iter()
            .map(|m| (land.seen(&m.going, self.date - m.behind), m))
    }
}

impl Wanderer {
    /// Lets those on the road go on.
    pub(crate) fn pass_by(&mut self) {
        let mut company = std::mem::take(&mut self.company);
        if let Some((land, at)) = self.land.as_ref().zip(self.on_the_land()) {
            let light = |day: i64| {
                self.heavens
                    .sky
                    .light(day as f64, at.map(|v| v / land::SCALE))
            };
            let (east, south) = (self.walker.yaw.sin(), -self.walker.yaw.cos());
            company.go_on(land, self.date(), light, at, [east, south]);
        }
        self.company = company;
    }

    /// The nearest trader who is under way, for whoever listens.
    pub(crate) fn trader_near(&self) -> Option<hear::Ride> {
        /// Farther away one hears no wagon.
        const FAR: f64 = 90.0;
        let land = self.land.as_ref()?;
        let at = self.on_the_land()?;
        let far = |s: &Seen| (s.at[0] - at[0]).hypot(s.at[1] - at[1]);
        let all = self.company.seen(land);
        let all = all.filter(|(s, _)| !s.patrol && !s.rests && far(s) < FAR);
        let (s, met) = all.min_by(|a, b| far(&a.0).total_cmp(&far(&b.0)))?;
        // How far they get in the next second. The clock of the walk has a day in 24 minutes.
        const SECOND: f64 = 1.0 / (24.0 * 60.0);
        let next = land.seen(&met.going, self.company.date - met.behind + SECOND);
        let seat = land.seat(&self.place())?;
        Some(hear::Ride {
            at: seat.own(s.at).map(|v| v as f32),
            way: s.way.map(|v| v as f32),
            pace: (next.gone - s.gone) as f32,
            afloat: s.afloat,
        })
    }

    /// Is somebody right before the wagon that one rides on who goes the same way, and does somebody come the other way?
    pub(crate) fn before(&self, at: Spot, way: Spot) -> [bool; 2] {
        let Some(land) = &self.land else {
            return [false; 2];
        };
        let mut found = [false; 2];
        for (s, _) in self.company.seen(land).filter(|(s, _)| !s.rests) {
            let to = [s.at[0] - at[0], s.at[1] - at[1]];
            let ahead = to[0] * way[0] + to[1] * way[1];
            let aside = to[1] * way[0] - to[0] * way[1];
            let same = s.way[0] * way[0] + s.way[1] * way[1] > 0.0;
            let reach = if same { 60.0 } else { 160.0 };
            if (-14.0..reach).contains(&ahead) && aside.abs() < 9.0 {
                found[usize::from(!same)] = true;
            }
        }
        found
    }

    /// Those on the road, in the metres of the town that one is at.
    pub(crate) fn others(&self) -> Vec<Other> {
        let Some((land, scene)) = self.land.as_ref().zip(self.scene.as_ref()) else {
            return vec![];
        };
        let Some(field) = self.open_country(scene).field else {
            return vec![];
        };
        let eye = self.walker.at;
        let one = |(s, met): (Seen, &Met)| {
            // The town has its own people in its streets.
            if field.seat.off(s.at) <= 0.0 && !s.afloat {
                return None;
            }
            let own = field.seat.own(s.at);
            let high = if s.afloat { 0.0 } else { field.height(own) } as f32;
            let [x, z] = own.map(|v| v as f32);
            let way = s.way.map(|v| v as f32);
            let route = land.route(&met.going);
            if let Some(kind) = &route.patrol {
                // One only sees them from as far as anybody else.
                let far = (own[0] - eye[0]).hypot(own[1] - eye[1]);
                if far > f64::from(crate::PEOPLE_FAR) {
                    return None;
                }
                let town = &scene.town;
                // Each town has the models that are loaded for it, so they are found anew.
                let all = town.on_patrol(kind, &format!("{} {}", route.name, met.going.key.1));
                let all = town.group(&all, [x, z], way, s.gone as f32, s.rests);
                return Some(Other::Patrol(all, high));
            }
            let step = if s.rests { 0.0 } else { (s.gone / 1.8).fract() };
            Some(Other::Trader(Coach {
                at: [x, high, z],
                way,
                step: step as f32,
                afloat: s.afloat,
            }))
        };
        self.company.seen(land).filter_map(one).collect()
    }
}

/// Somebody to paint.
pub enum Other {
    /// A wagon or a boat.
    Trader(Coach),
    /// Guards, and how high the ground is under them.
    Patrol(Vec<Person>, f32),
}

impl Other {
    /// Adds them to what moves in the street.
    pub fn paint(&self, street: &mut Mesh, see: &Watching<'_>) {
        match self {
            Other::Trader(coach) => street.trader(coach),
            Other::Patrol(all, high) => street.higher(Mesh::of_people(all, see), *high),
        }
    }
}
