//! What moves through a town: Eguas and their wagons, Wingas, and other people's feet.

use crate::{Listening, tread};
use town::{Animal, Beast, Kind, Person, V2};

/// How far one looks for them, in metres: no cue of theirs carries farther, but for the call of a Winga.
const EGUAS: f32 = 70.0;
const WINGAS: f32 = 150.0;
const PEOPLE: f32 = 13.0;
/// How many of each one tells apart.
const MOST: usize = 3;

fn gap(a: V2, b: V2) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// The moments, from 0 to 1, at which something that goes round from `a` to `b` comes by one of `beats` marks, and which
/// mark that is.
fn passed(a: f32, b: f32, beats: f32) -> Option<(f32, i64)> {
    let on = (b - a).rem_euclid(1.0);
    // More than half a round in so short a time was another one of them.
    if on > 0.5 || on <= 0.0 {
        return None;
    }
    let mark = (a * beats).floor() + 1.0;
    let part = (mark / beats - a) / on;
    (part <= 1.0).then_some((part, mark as i64 % beats as i64))
}

impl Listening<'_> {
    /// Everybody in the street who is near.
    pub(crate) fn moving(&mut self, ground: &impl Fn(V2) -> Kind) {
        let Some(at) = self.who.street else { return };
        let (moment, town) = (self.now, self.town);
        let beasts = |t: f64| town.animals_now(at, WINGAS, moment.at(t));
        let (now, soon) = (beasts(self.from), beasts(self.to));
        let near = |all: &[Beast], which: fn(&Animal) -> bool, far: f32| {
            let mut all: Vec<Beast> = all
                .iter()
                .filter(|b| which(&b.animal) && gap(b.at, at) < far)
                .copied()
                .collect();
            all.sort_by(|a, b| gap(a.at, at).total_cmp(&gap(b.at, at)));
            all
        };
        let egua = |a: &Animal| matches!(a, Animal::Egua);
        let winga = |a: &Animal| matches!(a, Animal::Winga { .. });
        let later = near(&soon, egua, EGUAS + 5.0);
        for (n, b) in near(&now, egua, EGUAS).iter().take(MOST).enumerate() {
            self.egua(n, b, &later, ground);
        }
        let wingas = near(&now, winga, WINGAS);
        let later = near(&soon, winga, WINGAS);
        for b in wingas.iter().take(2) {
            self.flap(b, &later);
        }
        self.call(&wingas);
        self.others(at, ground);
    }

    /// The same one a moment later, and how much of the time between its beat needs.
    fn beat(&self, b: &Beast, later: &[Beast], beats: f32) -> Option<(f64, i64)> {
        const WENT: f32 = 1.5;
        let same = later.iter().min_by(|p, q| {
            let [p, q] = [p, q].map(|o| gap(o.at, b.at));
            p.total_cmp(&q)
        })?;
        let (from, to) = b.step.zip(same.step)?;
        let (part, mark) = passed(from, to, beats).filter(|_| gap(same.at, b.at) < WENT)?;
        Some((self.from + (self.to - self.from) * f64::from(part), mark))
    }

    fn egua(&mut self, n: usize, b: &Beast, later: &[Beast], ground: &impl Fn(V2) -> Kind) {
        // Its hooves come down one after the other, and one of them always harder.
        const HARD: [f32; 4] = [1.0, 0.62, 0.85, 0.55];
        // It pulls the wagon, so it goes ahead of the middle of both.
        let front = [b.at[0] + b.way[0] * 2.0, 0.0, b.at[1] + b.way[1] * 2.0];
        let on = if self.now.snow > 0.4 {
            "earth"
        } else {
            match tread(ground([front[0], front[2]])) {
                "stone" | "wood" => "stone",
                _ => "earth",
            }
        };
        if let Some((when, hoof)) = self.beat(b, later, 4.0) {
            let slot = (when * 10.0) as i64;
            let mut dice = self.family.numbered([slot, n as i64, 6]);
            let much = HARD[hoof as usize];
            self.outside(&format!("hoof/{on}"), when, front, much, &mut dice);
        }
        let wheels = [b.at[0] - b.way[0], 0.4, b.at[1] - b.way[1]];
        let much = if on == "stone" { 1.0 } else { 0.7 };
        self.on("wagon", n, wheels, much, true);
        for k in self.slots(2.5) {
            let mut dice = self.family.numbered([k, n as i64, 7]);
            if dice.chance(0.4) {
                let when = k as f64 * 2.5 + f64::from(dice.roll()) * 2.0;
                self.outside("wagon/creak", when, wheels, 1.0, &mut dice);
            }
        }
    }

    fn flap(&mut self, b: &Beast, later: &[Beast]) {
        if let Some((when, _)) = self.beat(b, later, 1.0) {
            let mut dice = self.family.numbered([(when * 10.0) as i64, 0, 8]);
            let at = [b.at[0], b.high, b.at[1]];
            self.outside("winga/flap", when, at, 1.0, &mut dice);
        }
    }

    /// Now and then one of the Wingas in the air calls, a few times: "Quil! Quil! Quil! Quil!" (Vol 1).
    fn call(&mut self, wingas: &[Beast]) {
        for n in self.slots(1.0) {
            let mut dice = self.family.numbered([n, 0, 9]);
            if wingas.is_empty() || !dice.chance(0.1 + 0.03 * wingas.len().min(4) as f32) {
                continue;
            }
            let b = *dice.pick(wingas);
            let Some(c) = self.sounds.cue("winga/call") else {
                return;
            };
            let at = [b.at[0], b.high, b.at[1]];
            let how = self.walls(self.how(c.near, c.far, at, c.gain));
            let how = crate::shaded(how, self.behind.shade(self.who.at, at));
            let sound = dice.pick(&c.sounds);
            let every = f64::from(dice.between(0.36, 0.55));
            for k in 0..1 + (dice.roll() * 4.0) as i64 {
                self.play_that(sound, n as f64 + k as f64 * every, how, &mut dice);
            }
        }
    }

    /// The feet of those who walk by.
    fn others(&mut self, at: V2, ground: &impl Fn(V2) -> Kind) {
        const MUCH: f32 = 0.35;
        let (moment, town) = (self.now, self.town);
        let people = |t: f64| town.people_now(at, PEOPLE, moment.at(t));
        let later = people(self.to);
        let mut now: Vec<Person> = people(self.from);
        now.retain(|p| !p.stays);
        now.sort_by(|a, b| gap(a.at, at).total_cmp(&gap(b.at, at)));
        let mut heard = 0;
        for p in &now {
            let same = later.iter().min_by(|a, b| {
                let [a, b] = [a, b].map(|o| gap(o.at, p.at));
                a.total_cmp(&b)
            });
            let Some(same) = same.filter(|s| s.step != p.step && gap(s.at, p.at) < 0.6) else {
                continue;
            };
            heard += 1;
            if heard > 2 {
                break;
            }
            let on = if self.now.snow > 0.4 {
                "snow"
            } else {
                tread(ground(same.at))
            };
            let seed = [(p.at[0] * 10.0) as i64, (p.at[1] * 10.0) as i64, 10];
            let mut dice = self.family.numbered(seed);
            let when = self.from + (self.to - self.from) * f64::from(dice.roll());
            let foot = [same.at[0], 0.0, same.at[1]];
            self.outside(&format!("step/{on}"), when, foot, MUCH, &mut dice);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hoof_comes_down_once_a_beat() {
        // A stride a second, looked at every tenth of one.
        let mut hits = vec![];
        for n in 0..40 {
            let [a, b] = [n, n + 1].map(|n| (n as f32 * 0.1 + 0.03).fract());
            if let Some((part, mark)) = passed(a, b, 4.0) {
                hits.push((n as f32 * 0.1 + part * 0.1, mark));
            }
        }
        assert_eq!(hits.len(), 16, "{hits:?}");
        for pair in hits.windows(2) {
            assert!((pair[1].0 - pair[0].0 - 0.25).abs() < 0.01, "{pair:?}");
            assert_eq!((pair[0].1 + 1) % 4, pair[1].1);
        }
        assert_eq!(passed(0.9, 0.3, 4.0).map(|p| p.1), Some(0));
        assert_eq!(passed(0.3, 0.2, 4.0), None);
    }
}
