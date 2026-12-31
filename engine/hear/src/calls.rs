//! Whoever calls: the Wingas in the air, the birds in the trees by day, and the crickets by night.
//!
//! They take turns, so there is quiet between two calls and never two of them at once. "It is a lot", said Deovandski of
//! the high ones on 2026-12-31, when each kind still called whenever it liked: 55 times a minute in a street of Sanbi.

use crate::{Around, Listening};
use atlas::GROUNDS;
use town::{Beast, Dice};

/// How long a turn is, in seconds. In each of them one calls, or nobody.
const TURN: f64 = 5.0;
/// A call begins within so many seconds of its turn, so that none goes on into the next one.
const BEGINS: f64 = 1.0;

/// How much an hour is within others, with half an hour to come and to go.
fn within([from, to]: [f32; 2], hour: f32) -> f32 {
    ((hour - from) * 2.0).min((to - hour) * 2.0).clamp(0.0, 1.0)
}

impl Listening<'_> {
    pub(crate) fn crickets(&mut self, about: &Around) {
        let now = self.now;
        let night = 1.0 - within([5.5, 20.0], now.hour);
        let green = about.homes[0] + about.homes[1] + 0.25 * about.homes[3];
        let warm = (1.0 - 2.0 * now.snow).max(0.0);
        let crickets = night * green.min(1.0) * (1.0 - now.rain) * warm;
        self.all_around("crickets", crickets, true);
    }

    /// Those whose turn it is. `about` is what lies around where there are birds, and `wingas` are those in hearing.
    pub(crate) fn calls(&mut self, about: Option<&Around>, wingas: &[Beast]) {
        for n in (self.from / TURN).floor() as i64..=(self.to / TURN).floor() as i64 {
            let mut dice = self.family.numbered([n, 0, 5]);
            let when = n as f64 * TURN + f64::from(dice.roll()) * BEGINS;
            if when <= self.from || when > self.to {
                continue;
            }
            // How likely each of them is to call in this turn: first the birds, then the Wingas.
            let mut likely = about.map_or(vec![], |about| self.birds(about));
            likely.push(if wingas.is_empty() {
                0.0
            } else {
                0.12 + 0.03 * wingas.len().min(4) as f32
            });
            // Where there are more than one turn has room for, all of them wait longer.
            let all = likely.iter().sum::<f32>().max(1.0);
            let mut roll = dice.roll() * all;
            let whose = likely.iter().position(|part| {
                roll -= part;
                roll < 0.0
            });
            match whose {
                Some(i) if i + 1 == likely.len() => self.winga(dice.pick(wingas), when, &mut dice),
                Some(i) => self.bird(i, when, &mut dice),
                None => {}
            }
        }
    }

    /// How likely each bird that nobody sees is to call in a turn.
    fn birds(&self, about: &Around) -> Vec<f32> {
        let now = self.now;
        // Winter is mild by the sea of Sanbi: it is the snow that silences them.
        let quiet = (1.0 - 0.8 * now.rain) * (1.0 - 0.7 * now.snow);
        let wild = self.sounds.wild.iter().map(|w| {
            // There are more of them the more green there is, and none in a desert.
            let on = w.on.iter().filter_map(|on| {
                let n = GROUNDS.iter().position(|g| g == on)?;
                // A street has a tree here and there.
                Some(about.homes[n] * if n == 3 { 0.7 } else { 1.0 })
            });
            // At dawn all of them sing.
            let dawn = 1.0 + 0.8 * within([w.hours[0], 8.0], now.hour);
            on.sum::<f32>() * TURN as f32 / w.every * within(w.hours, now.hour) * quiet * dawn
        });
        wild.collect()
    }

    /// A bird calls from a tree somewhere, and sometimes once more.
    fn bird(&mut self, i: usize, when: f64, dice: &mut Dice) {
        let Some(c) = self.sounds.cue(&self.sounds.wild[i].cue) else {
            return;
        };
        let (s, k) = (dice.roll() * std::f32::consts::TAU).sin_cos();
        let (far, high) = (dice.between(12.0, 60.0), dice.between(4.0, 9.0));
        let [x, _, z] = self.who.at;
        // Nobody sees where it sits, so nothing is between.
        let how = self.how(c.near, c.far, [x + k * far, high, z + s * far], c.gain);
        let how = self.walls(how);
        self.play(c, when, how, dice);
        if dice.chance(0.4) {
            let again = when + f64::from(dice.between(1.9, 2.1));
            self.play(c, again, how, dice);
        }
    }

    /// One of the Wingas in the air calls, a few times: "Quil! Quil! Quil! Quil!" (Vol 1).
    fn winga(&mut self, b: &Beast, when: f64, dice: &mut Dice) {
        let Some(c) = self.sounds.cue("winga/call") else {
            return;
        };
        let at = [b.at[0], b.high, b.at[1]];
        let how = self.walls(self.how(c.near, c.far, at, c.gain));
        let how = crate::shaded(how, self.behind.shade(self.who.at, at));
        let sound = dice.pick(&c.sounds);
        let every = f64::from(dice.between(0.36, 0.55));
        for k in 0..1 + (dice.roll() * 4.0) as i64 {
            self.play_that(sound, when + k as f64 * every, how, dice);
        }
    }
}
