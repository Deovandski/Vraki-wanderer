//! Somebody on foot, or whatever else gets about on the ground.

use crate::{Flight, Gait, Land, STEP, Spot};
use std::f64::consts::{PI, TAU};

/// What a walker wants to do, from the keys, the mouse or a thumb.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Intent {
    /// Straight ahead, from -1 (back) to 1.
    pub ahead: f64,
    /// To the side, from -1 (left) to 1.
    pub aside: f64,
    /// How fast to turn, in radians a second, clockwise.
    pub turn: f64,
    /// Run instead of walking.
    pub run: bool,
    /// Up, from -1 (down) to 1. Only somebody in the air can.
    pub climb: f64,
}

/// Where a walker is, and how it is going.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Walker {
    /// Where it stands.
    pub at: Spot,
    /// Which way it looks: 0 is north, clockwise, in radians.
    pub yaw: f64,
    /// How far up it looks, in half pictures.
    pub pitch: f64,
    /// How it gets about right now.
    pub gait: Gait,
    /// How it is up in the air, when it is.
    pub flight: Option<Flight>,
    /// How high its feet are over the ground of its place, on stairs.
    pub up: f64,
    /// The same as its eyes have it, which don't jump from step to step.
    eased: f64,
    pub(crate) speed: Spot,
    /// How far it has walked, for the rise and fall of the view.
    walked: f64,
    pub(crate) left_over: f64,
    /// Where it was a step or two ago, and how high, the older place first.
    behind: [(Spot, f64); 2],
}

/// How far up or down one can look.
const MOST_PITCH: f64 = 1.6;
/// Farther down than up, for there are one's own feet, and the town under somebody who flies.
const LEAST_PITCH: f64 = -2.4;
/// How much the view rises and falls with every step.
const BOB: f32 = 0.035;
/// How long the eyes take to follow the feet up a step, in seconds.
const EASE: f64 = 0.09;

impl Walker {
    /// Somebody standing still.
    pub fn new(at: Spot, yaw: f64) -> Walker {
        Walker {
            at,
            yaw,
            pitch: 0.0,
            gait: Gait::WALK,
            flight: None,
            up: 0.0,
            eased: 0.0,
            speed: [0.0, 0.0],
            walked: 0.0,
            left_over: 0.0,
            behind: [(at, 0.0); 2],
        }
    }

    /// The same one with its feet this high over the ground of its place.
    pub fn on(self, up: f64) -> Walker {
        Walker {
            up,
            eased: up,
            behind: [(self.at, up); 2],
            ..self
        }
    }

    /// Turns the head: radians clockwise, and half pictures up.
    pub fn look(&mut self, clockwise: f64, up: f64) {
        self.yaw = (self.yaw + clockwise + PI).rem_euclid(TAU) - PI;
        self.pitch = (self.pitch + up).clamp(LEAST_PITCH, MOST_PITCH);
    }

    /// Lets some seconds go by.
    pub fn go(&mut self, land: &impl Land, intent: &Intent, seconds: f64) {
        self.gait = if intent.run { Gait::RUN } else { Gait::WALK };
        // After a pause (a hidden tab, a slow frame) it goes on from where it stood instead of leaping.
        self.left_over = (self.left_over + seconds).min(0.25);
        while self.left_over >= STEP {
            self.left_over -= STEP;
            self.step(land, intent);
        }
    }

    fn step(&mut self, land: &impl Land, intent: &Intent) {
        self.look(intent.turn * STEP, 0.0);
        let (s, c) = self.yaw.sin_cos();
        let (mut ahead, mut aside) = (intent.ahead, intent.aside);
        let push = ahead.hypot(aside);
        if push > 1.0 {
            (ahead, aside) = (ahead / push, aside / push);
        }
        let want = [
            (ahead * s + aside * c) * self.gait.speed,
            (aside * s - ahead * c) * self.gait.speed,
        ];
        let catch_up = 1.0 - (-STEP / self.gait.start).exp();
        for i in 0..2 {
            self.speed[i] += (want[i] - self.speed[i]) * catch_up;
        }
        /// How far apart the places are that one remembers.
        const BACK: f64 = 0.3;
        let last = self.behind[1].0;
        if (last[0] - self.at[0]).hypot(last[1] - self.at[1]) > BACK {
            self.behind = [self.behind[1], (self.at, self.up)];
        }
        let before = self.at;
        self.slide(land);
        let went = [self.at[0] - before[0], self.at[1] - before[1]];
        self.walked += went[0].hypot(went[1]);
        self.up = land.step(self.at, self.up);
        if let Some((there, up)) = land.climbs(self.at, self.up) {
            let up = land.step(there, up);
            self.eased += up - self.up;
            (self.at, self.up) = (there, up);
        }
        self.eased += (self.up - self.eased) * (1.0 - (-STEP / EASE).exp());
        // Whoever runs into a wall loses the speed that went into it.
        self.speed = went.map(|v| v / STEP);
    }

    /// Goes as far as the land allows: along the shore instead of into the water, along a wall instead of through it.
    fn slide(&mut self, land: &impl Land) {
        /// How often one is pushed out of what one walked into, before that way counts as none.
        const PUSHES: u8 = 4;
        let go = self.speed.map(|v| v * STEP);
        if self.slide_by(land, go, PUSHES, f64::MIN) {
            return;
        }
        let pace = go[0].hypot(go[1]);
        if pace == 0.0 {
            return;
        }
        /// Between two walls that are nearly parallel one gets out only a little at a time, and not at all with the first
        /// step from a stand, which is a millimetre long. So there one tries harder, as long as that leads anywhere: before
        /// a shut door it doesn't, and one stands still.
        const HARDER: (f64, u8, f64) = (0.02, 24, 0.008);
        let (long, pushes, least) = HARDER;
        let [x, y] = go.map(|v| v / pace * long);
        if self.slide_by(land, [x, y], pushes, least) {
            return;
        }
        // Between the feet of furniture there are gaps as large as a point, and no way leads out of one. Whoever got into
        // one goes back to where they were just before.
        let mut trying = *self;
        let (there, up) = self.behind[0];
        if ![[-x, -y], [y, -x], [-y, x]]
            .into_iter()
            .any(|way| trying.slide_by(land, way, pushes, least))
            && (there[0] - self.at[0]).hypot(there[1] - self.at[1]) < 1.0
        {
            (self.at, self.up) = (there, up);
        }
    }

    /// One step this way, or beside it. False when that leads nowhere, or brings one less
    /// than `least` farther the way one wants to go.
    fn slide_by(&mut self, land: &impl Land, go: Spot, pushes: u8, least: f64) -> bool {
        let push = |to: Spot| land.push_out(to, self.up, self.gait.body);
        let pace = go[0].hypot(go[1]);
        // Whoever stands free is pushed about as far as they went, and in the frame of a door a little farther. Without that
        // one was pushed from the side of a table over the next chair, into a gap that is too narrow to leave it again.
        let most = if push(self.at).is_none() {
            2.0 * pace + 0.05
        } else {
            f64::MAX
        };
        for part in [go, [go[0], 0.0], [0.0, go[1]]] {
            let mut to = [self.at[0] + part[0], self.at[1] + part[1]];
            let free = (0..=pushes).any(|_| match push(to) {
                Some(out) => {
                    to = out;
                    false
                }
                None => true,
            });
            let went = [to[0] - self.at[0], to[1] - self.at[1]];
            let on = (went[0] * go[0] + went[1] * go[1]) / pace.max(1e-9);
            if free && on >= least && went[0].hypot(went[1]) <= most && land.holds(to) {
                self.at = to;
                return true;
            }
        }
        false
    }

    /// Where its eyes are: east, up and south. With `bob` they rise and fall with every step.
    pub fn eyes(&self, land: &impl Land, bob: bool) -> [f64; 3] {
        let sway = (self.walked / self.gait.stride * TAU).cos() as f32;
        let dip = if bob { BOB * (1.0 - sway) / 2.0 } else { 0.0 };
        let up = land.height(self.at) + self.eased as f32 + self.gait.eyes - dip;
        [self.at[0], f64::from(up), self.at[1]]
    }

    /// How many times both feet have made a step.
    pub fn steps(&self) -> f64 {
        self.walked / self.gait.stride / 2.0
    }

    /// Metres a second, right now.
    pub fn pace(&self) -> f64 {
        self.speed[0].hypot(self.speed[1])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A field with a pond to the east and a post in the middle.
    struct Field;

    impl Land for Field {
        fn holds(&self, at: Spot) -> bool {
            at[0] < 10.0
        }
        fn height(&self, _: Spot) -> f32 {
            0.0
        }
        fn push_out(&self, at: Spot, _: f64, body: f64) -> Option<Spot> {
            let (far, need) = (at[0].hypot(at[1]), 1.0 + body);
            (far < need).then(|| [at[0] / far * need, at[1] / far * need])
        }
    }

    const EAST: f64 = PI / 2.0;

    fn walk(from: Spot, yaw: f64, seconds: f64, frame: f64) -> Walker {
        let mut w = Walker::new(from, yaw);
        let ahead = Intent {
            ahead: 1.0,
            ..Intent::default()
        };
        for _ in 0..(seconds / frame).round() as usize {
            w.go(&Field, &ahead, frame);
        }
        w
    }

    #[test]
    fn north_is_up_the_map() {
        let w = walk([-5.0, 0.0], 0.0, 2.0, 1.0 / 60.0);
        assert!(w.at[1] < -4.5 && (w.at[0] + 5.0).abs() < 1e-9, "{:?}", w.at);
    }

    #[test]
    fn a_slow_screen_walks_as_far_as_a_fast_one() {
        let (a, b) = (
            walk([-5.0, 0.0], 0.0, 3.0, 1.0 / 20.0),
            walk([-5.0, 0.0], 0.0, 3.0, 1.0 / 144.0),
        );
        assert!((a.at[1] - b.at[1]).abs() < 0.05, "{:?} {:?}", a.at, b.at);
    }

    #[test]
    fn nobody_walks_into_the_pond_but_one_can_walk_along_it() {
        let w = walk([5.0, 5.0], EAST, 6.0, 1.0 / 60.0);
        assert!(w.at[0] < 10.0 && w.at[0] > 9.5, "{:?}", w.at);
        let slanted = walk([5.0, 5.0], EAST + 0.6, 6.0, 1.0 / 60.0);
        assert!(slanted.at[1] > 8.0, "{:?}", slanted.at);
    }

    #[test]
    fn one_slides_around_the_post() {
        let w = walk([-4.0, 0.2], EAST, 5.0, 1.0 / 60.0);
        assert!(w.at[0] > 3.0, "{:?}", w.at);
    }

    #[test]
    fn a_long_pause_is_no_leap() {
        let mut w = Walker::new([-5.0, 0.0], 0.0);
        let ahead = Intent {
            ahead: 1.0,
            ..Intent::default()
        };
        w.go(&Field, &ahead, 600.0);
        assert!(w.at[1] > -1.0, "{:?}", w.at);
    }
}
