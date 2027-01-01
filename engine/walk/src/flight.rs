//! Riding through the air on the back of something with wings.
//!
//! A [`Walker`] that has a [`Flight`] is up there. It goes over a [`Sky`], which knows what stands how high and nothing
//! else, so a town is one sky and the open country can be another one.

use crate::{Intent, STEP, Spot, Walker};
use std::f64::consts::{PI, TAU};
use town::Steed;

/// What somebody asks of the air they fly through.
pub trait Sky {
    /// Is there air to fly in over this spot? No inside a mountain, and beyond the edge of the land.
    fn open(&self, at: Spot) -> bool;

    /// How high what stands within so many metres of this spot is. 0 for the bare ground.
    fn top(&self, at: Spot, body: f64) -> f64;

    /// How high the bare ground lies here. Nobody flies much higher than [`Wings::most`] over that.
    fn floor(&self, _at: Spot) -> f64 {
        0.0
    }

    /// The nearest spot where one can get off and stand.
    fn ground(&self, at: Spot) -> Spot;
}

/// How something with wings gets about, in metres and seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wings {
    /// Straight ahead.
    pub speed: f64,
    /// Straight ahead in a hurry.
    pub fast: f64,
    /// Up and down.
    pub climb: f64,
    /// Up and down in a hurry.
    pub climb_fast: f64,
    /// How long it takes to get to that speed, or to stop.
    pub start: f64,
    /// On its feet.
    pub walk: f64,
    /// How much room it needs to each side.
    pub body: f64,
    /// How high its rider's eyes are over its feet.
    pub seat: f64,
    /// How high it goes.
    pub most: f64,
}

impl Wings {
    /// How a creature of the Atlas flies, by its own numbers. How soon it gets to its speed, how it goes on its feet and how
    /// much room it needs are this engine's. Nothing where the Atlas doesn't say how fast it is.
    pub fn of(steed: &Steed) -> Option<Wings> {
        let is = |about: &str| steed.creature.is(about);
        Some(Wings {
            speed: is("speed")?,
            fast: is("fast")?,
            climb: is("climb")?,
            climb_fast: is("climb-fast")?,
            start: 0.45,
            walk: 2.5,
            body: 1.4,
            seat: is("eyes")?,
            most: is("highest")?,
        })
    }
}

/// Whoever gets on goes up this far at once, so that one is in the air.
const HOVER: f64 = 4.0;
/// How much higher than its feet something may be that it still gets over.
const STEP_UP: f64 = 0.4;
/// How fast it goes up beside a wall, in metres a second.
const UP_A_WALL: f64 = 9.0;
/// How fast it sinks where the ground lies far lower all at once, as beyond the edge of a cliff.
const OVER_AN_EDGE: f64 = 24.0;
/// How much the back rises and falls with the wings.
const HEAVE: f64 = 0.09;
/// Nobody has to wait longer than this for the ground, in seconds.
const PATIENCE: f64 = 25.0;

/// Somebody in the air: what [`Walker::at`] and its yaw don't say.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flight {
    /// What one rides.
    pub wings: Wings,
    /// How high its feet are.
    pub height: f64,
    /// Which way it points, as the walker's yaw. It turns after its rider once it goes somewhere, so while it floats one
    /// can look around on its back.
    pub heading: f64,
    /// How often its wings have beaten.
    pub beat: f64,
    /// How hard they beat, from 0 for a glide to 1.
    pub effort: f64,
    /// How far they are spread, from 0 (folded) to 1.
    pub spread: f64,
    rise: f64,
    /// It still goes up to where it floats.
    leaving: bool,
    /// Where it sets its rider down, and for how long it has been on the way.
    landing: Option<(Spot, f64)>,
}

impl Flight {
    fn from(wings: Wings, yaw: f64) -> Flight {
        Flight {
            wings,
            height: 0.0,
            heading: yaw,
            beat: 0.0,
            effort: 1.0,
            spread: 0.0,
            rise: 0.0,
            leaving: true,
            landing: None,
        }
    }

    /// How high the rider's eyes are over the ground. With `bob` they rise and fall with the wings.
    pub fn eyes(&self, bob: bool) -> f64 {
        let heave = if bob {
            HEAVE * self.effort * self.spread
        } else {
            0.0
        };
        self.height + self.wings.seat - heave * (self.beat * TAU).sin()
    }

    /// Metres a second, up or down.
    pub fn rise(&self) -> f64 {
        self.rise
    }

    /// Is it on its way down to let its rider off?
    pub fn lands(&self) -> bool {
        self.landing.is_some()
    }
}

/// Goes part of the way to somewhere, as far as something slow does in one step of time.
fn ease(from: f64, to: f64, seconds: f64) -> f64 {
    from + (to - from) * (1.0 - (-STEP / seconds).exp())
}

impl Walker {
    /// Gets on the back of something with wings, right here.
    /// `ground` is how high it lies.
    pub fn mount(&mut self, wings: Wings, ground: f64) {
        self.flight = Some(Flight {
            height: ground,
            ..Flight::from(wings, self.yaw)
        });
    }

    /// Asks to get off: it flies down to the nearest spot where one can stand. Asking again calls that off.
    pub fn dismount(&mut self, sky: &impl Sky) {
        let ground = sky.ground(self.at);
        if let Some(f) = &mut self.flight {
            f.landing = match f.landing {
                None => Some((ground, 0.0)),
                Some(_) => None,
            };
            f.leaving = false;
        }
    }

    /// Lets some seconds go by in the air.
    pub fn fly(&mut self, sky: &impl Sky, intent: &Intent, seconds: f64) {
        self.left_over = (self.left_over + seconds).min(0.25);
        while self.left_over >= STEP {
            self.left_over -= STEP;
            let Some(flight) = self.flight else { return };
            self.wing_step(sky, intent, flight);
        }
    }

    fn wing_step(&mut self, sky: &impl Sky, intent: &Intent, mut f: Flight) {
        self.look(intent.turn * STEP, 0.0);
        let wings = f.wings;
        let low = sky.top(self.at, wings.body);
        let stands = f.height <= low + 0.05;
        let mut climb = intent.climb.clamp(-1.0, 1.0);

        // Along the ground.
        let mut want = if let Some((to, _)) = f.landing {
            let way = [to[0] - self.at[0], to[1] - self.at[1]];
            let far = way[0].hypot(way[1]);
            // It slows down as it comes near.
            let speed = wings.fast.min(far * 1.5).max(wings.walk.min(far * 3.0));
            climb = if far > 0.5 { 0.0 } else { -1.0 };
            way.map(|v| if far > 1e-6 { v / far * speed } else { 0.0 })
        } else {
            let (s, c) = self.yaw.sin_cos();
            let push = intent.ahead.hypot(intent.aside).max(1.0);
            let (ahead, aside) = (intent.ahead / push, intent.aside / push);
            let speed = match (stands && climb <= 0.0 && !f.leaving, intent.run) {
                (true, _) => wings.walk,
                (_, true) => wings.fast,
                _ => wings.speed,
            };
            [
                (ahead * s + aside * c) * speed,
                (aside * s - ahead * c) * speed,
            ]
        };
        for (speed, want) in self.speed.iter_mut().zip(&mut want) {
            *speed = ease(*speed, *want, wings.start);
        }
        let go = self.speed.map(|v| v * STEP);
        let before = self.at;
        let mut blocked = true;
        for part in [go, [go[0], 0.0], [0.0, go[1]]] {
            let to = [self.at[0] + part[0], self.at[1] + part[1]];
            if sky.open(to) && sky.top(to, wings.body) <= f.height + STEP_UP {
                self.at = to;
                blocked = false;
                break;
            }
        }
        self.speed = [0, 1].map(|i| (self.at[i] - before[i]) / STEP);

        // Up and down.
        if f.leaving {
            // It needs a moment to stop.
            let up = f.height - sky.floor(self.at);
            f.leaving = up + f.rise * wings.start * 0.6 < HOVER && climb >= 0.0;
            climb = if f.leaving { 1.0 } else { climb };
        }
        if f.landing.is_some() && blocked {
            climb = 1.0; // over what is in the way
        }
        let hurry = if intent.run && f.landing.is_none() {
            wings.climb_fast / wings.climb
        } else {
            1.0
        };
        // Down from high up it hurries by itself, so that nobody waits for the ground.
        let hurry = if f.landing.is_some() && climb < 0.0 {
            ((f.height - low) / 8.0).clamp(1.0, 4.0)
        } else {
            hurry
        };
        f.rise = ease(f.rise, climb * wings.climb * hurry, wings.start * 0.6);
        let most = sky.floor(self.at).max(0.0) + wings.most;
        let low = sky.top(self.at, wings.body).min(most);
        let to = f.height + f.rise * STEP;
        // Whoever gets on beside a wall has its top over them. They go up along it, and aren't on the roof at once.
        let low_now = low.min(f.height + UP_A_WALL * STEP);
        // And whoever comes over the edge of a cliff sinks to where it flies there, and doesn't fall.
        let most_now = most.max(low).max(f.height - OVER_AN_EDGE * STEP);
        f.height = to.clamp(low_now, most_now);
        if f.height != to {
            f.rise = 0.0;
        }

        // The wings: hard when it floats or climbs, and hardly at all when it sinks or goes fast.
        let stands = f.height <= low + 0.05 && climb <= 0.0;
        f.spread = ease(f.spread, if stands { 0.0 } else { 1.0 }, 0.18);
        let pace = self.speed[0].hypot(self.speed[1]);
        let glide = (pace / wings.fast).min(1.0) * 0.5;
        let effort = 0.7 - glide + 0.5 * f.rise / wings.climb;
        f.effort = ease(f.effort, effort.clamp(0.12, 1.0), 0.35);
        f.beat += (0.55 + 0.75 * f.effort) * f.spread * STEP;
        if pace > 0.8 {
            let off = (self.yaw - f.heading + PI).rem_euclid(TAU) - PI;
            f.heading += off * (1.0 - (-STEP / 0.3f64).exp());
            f.heading = (f.heading + PI).rem_euclid(TAU) - PI;
        }

        if let Some((to, since)) = &mut f.landing {
            *since += STEP;
            let far = (to[0] - self.at[0]).hypot(to[1] - self.at[1]);
            let down = far < 0.6 && f.height <= low + 0.05;
            if down || *since > PATIENCE {
                let pitch = self.pitch;
                *self = Walker::new(*to, self.yaw);
                self.pitch = pitch;
                return;
            }
        }
        self.flight = Some(f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BIRD: Wings = Wings {
        speed: 12.0,
        fast: 28.0,
        climb: 7.0,
        climb_fast: 14.0,
        start: 0.45,
        walk: 2.5,
        body: 1.4,
        seat: 2.3,
        most: 120.0,
    };

    /// A field with a house of 6 metres in the middle, 20 by 20, and the end of the land in the east.
    struct Yard;

    impl Sky for Yard {
        fn open(&self, at: Spot) -> bool {
            at[0] < 200.0
        }
        fn top(&self, at: Spot, body: f64) -> f64 {
            let far = at[0].abs().max(at[1].abs());
            if far < 10.0 + body { 6.0 } else { 0.0 }
        }
        fn ground(&self, at: Spot) -> Spot {
            if self.top(at, 0.4) > 0.0 {
                [at[0], 12.0]
            } else {
                at
            }
        }
    }

    fn up(at: Spot, yaw: f64) -> Walker {
        let mut w = Walker::new(at, yaw);
        w.mount(BIRD, 0.0);
        w.fly(&Yard, &Intent::default(), 0.0);
        go(&mut w, Intent::default(), 3.0);
        w
    }

    fn go(w: &mut Walker, intent: Intent, seconds: f64) {
        for _ in 0..(seconds * 60.0) as usize {
            w.fly(&Yard, &intent, 1.0 / 60.0);
        }
    }

    const AHEAD: Intent = Intent {
        ahead: 1.0,
        aside: 0.0,
        turn: 0.0,
        run: false,
        climb: 0.0,
    };

    fn height(w: &Walker) -> f64 {
        w.flight.expect("it flies").height
    }

    #[test]
    fn it_goes_up_at_once_and_floats() {
        let mut w = up([-50.0, 0.0], 0.0);
        let there = height(&w);
        assert!((HOVER - 0.5..HOVER + 0.5).contains(&there), "{there}");
        go(&mut w, Intent::default(), 5.0);
        assert!((height(&w) - there).abs() < 0.5, "it stays where it is");
        assert!((w.at[0] + 50.0).abs() < 1e-6);
        assert!(w.flight.unwrap().beat > 3.0, "and its wings beat");
    }

    #[test]
    fn up_and_down_have_an_end() {
        let mut w = up([-50.0, 0.0], 0.0);
        go(
            &mut w,
            Intent {
                climb: 1.0,
                ..Intent::default()
            },
            40.0,
        );
        assert!((height(&w) - BIRD.most).abs() < 1e-6);
        go(
            &mut w,
            Intent {
                climb: -1.0,
                ..Intent::default()
            },
            40.0,
        );
        assert!(height(&w).abs() < 1e-6);
        assert!(w.flight.unwrap().spread < 0.01, "its wings are folded");
    }

    #[test]
    fn it_flies_over_a_house_and_not_through_it() {
        let east = std::f64::consts::FRAC_PI_2;
        let mut w = up([-50.0, 0.0], east);
        assert!(height(&w) < 6.0);
        go(&mut w, AHEAD, 8.0);
        assert!(w.at[0] < -11.0, "the house is in the way: {:?}", w.at);
        go(
            &mut w,
            Intent {
                climb: 1.0,
                ..AHEAD
            },
            1.5,
        );
        go(&mut w, AHEAD, 3.0);
        assert!(w.at[0] > 0.0, "and now it isn't: {:?}", w.at);
        // The land ends somewhere.
        go(&mut w, AHEAD, 60.0);
        assert!(w.at[0] < 200.0 && w.at[0] > 199.0, "{:?}", w.at);
    }

    /// The Buhraies Plains lie 200 metres over what is at their foot, and nobody flies higher than 120 over the ground.
    #[test]
    fn it_gets_up_a_cliff_higher_than_it_flies() {
        struct Plains;
        impl Sky for Plains {
            fn open(&self, _: Spot) -> bool {
                true
            }
            fn top(&self, at: Spot, _: f64) -> f64 {
                let t = (at[0] / 32.0).clamp(0.0, 1.0);
                214.0 * t * t * (3.0 - 2.0 * t)
            }
            fn floor(&self, at: Spot) -> f64 {
                self.top(at, 0.0)
            }
            fn ground(&self, at: Spot) -> Spot {
                at
            }
        }
        let mut w = up([-50.0, 0.0], std::f64::consts::FRAC_PI_2);
        let climbing = Intent {
            climb: 1.0,
            ..AHEAD
        };
        let mut last = height(&w);
        for _ in 0..60 * 60 {
            w.fly(&Plains, &climbing, 1.0 / 60.0);
            let now = height(&w);
            assert!((now - last).abs() < 1.0, "it jumps from {last} to {now}");
            last = now;
        }
        assert!(w.at[0] > 60.0 && last > 214.0, "{:?}, {last} m", w.at);
    }

    /// Between the two halves of Waterfall is a wall. Right before it one may fly as high as over its top.
    #[test]
    fn it_gets_up_a_wall_and_sinks_slowly_beyond_its_edge() {
        struct Falls;
        impl Sky for Falls {
            fn open(&self, _: Spot) -> bool {
                true
            }
            fn top(&self, at: Spot, _: f64) -> f64 {
                if at[0] > 0.0 { 215.0 } else { 0.0 }
            }
            fn floor(&self, at: Spot) -> f64 {
                if at[0] > -40.0 { 215.0 } else { 0.0 }
            }
            fn ground(&self, at: Spot) -> Spot {
                at
            }
        }
        let mut w = up([-50.0, 0.0], std::f64::consts::FRAC_PI_2);
        let climbing = Intent {
            climb: 1.0,
            ..AHEAD
        };
        for _ in 0..60 * 60 {
            w.fly(&Falls, &climbing, 1.0 / 60.0);
        }
        assert!(w.at[0] > 60.0 && height(&w) > 215.0, "{:?}", w.at);
        // And back again.
        w.yaw = -std::f64::consts::FRAC_PI_2;
        let mut last = height(&w);
        for _ in 0..60 * 90 {
            w.fly(&Falls, &AHEAD, 1.0 / 60.0);
            let now = height(&w);
            assert!((now - last).abs() < 1.0, "it jumps from {last} to {now}");
            last = now;
        }
        assert!(w.at[0] < -60.0 && last < 130.0, "{:?}, {last} m", w.at);
    }

    #[test]
    fn whoever_gets_on_beside_a_wall_goes_up_along_it() {
        let mut w = Walker::new([0.0, 10.5], 0.0);
        w.mount(BIRD, 0.0);
        let mut last = 0.0;
        for _ in 0..200 {
            w.fly(&Yard, &AHEAD, 0.02);
            let now = height(&w);
            assert!(
                now - last < 0.3,
                "it isn't on the roof at once: {last}, {now}"
            );
            assert!(now > 5.5 || w.at[1] > 10.0, "nor in the house: {:?}", w.at);
            last = now;
        }
        assert!(last > 5.9, "{last}");
    }

    #[test]
    fn it_sets_its_rider_down_beside_the_house() {
        let mut w = up([-50.0, 0.0], 0.0);
        go(
            &mut w,
            Intent {
                climb: 1.0,
                ..Intent::default()
            },
            3.0,
        );
        w.at = [0.0, 0.0];
        w.dismount(&Yard);
        go(&mut w, Intent::default(), 15.0);
        assert!(w.flight.is_none(), "{w:?}");
        assert_eq!(w.at, [0.0, 12.0]);
    }

    #[test]
    fn one_looks_around_while_it_floats() {
        let mut w = up([-50.0, 0.0], 0.0);
        w.look(1.0, 0.0);
        go(&mut w, Intent::default(), 2.0);
        assert!(w.flight.unwrap().heading.abs() < 1e-9);
        go(&mut w, AHEAD, 2.0);
        assert!((w.flight.unwrap().heading - 1.0).abs() < 0.05);
    }
}
