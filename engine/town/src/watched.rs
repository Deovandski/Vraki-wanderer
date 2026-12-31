//! Whom somebody sees at this moment, so that nobody disappears before their eyes.
//!
//! The hour says who is out: many by day, few at night. When it changes, somebody who is in the picture stays there until
//! one looks away, and nobody new appears in the middle of it.

use crate::geometry::{V2, dot, gap, sub};
use std::cell::RefCell;
use std::collections::HashMap;

/// Somebody or something that comes and goes with the hour: what it is, and two numbers that only it has.
pub(crate) type Key = (Going, i64, i64);

/// What comes and goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Going {
    /// Somebody in a street: its number and theirs.
    Person,
    /// An animal in a street, alone.
    Alone,
    /// A wagon in a street.
    Wagon,
    /// A Winga in a square of the sky.
    Winga,
    /// Somebody who sits or stands somewhere, by where that is.
    Regular,
    /// Somebody with a name, and where they are.
    Named,
    /// A patrol from elsewhere, by when it comes.
    Patrol,
    /// A Benti: its family, and which one of it.
    Benti,
}

/// Whom one saw a moment ago, and what one sees now.
#[derive(Debug, Default)]
pub struct Watched(RefCell<Seen>);

#[derive(Debug, Default)]
struct Seen {
    turn: u64,
    eye: V2,
    way: V2,
    /// Were they there, and at which turn?
    all: HashMap<Key, (bool, u64)>,
}

/// Farther away than this, nobody notices who comes and who goes.
const FAR: f32 = 120.0;
/// The part of a circle that one may see: the picture of a wide screen, and somewhat more. As a cosine.
const WITHIN: f32 = 0.3;

impl Watched {
    /// Once for every picture: where the eyes are, and which way they look.
    pub fn look(&self, eye: V2, yaw: f32) {
        let seen = &mut *self.0.borrow_mut();
        seen.turn += 1;
        seen.eye = eye;
        seen.way = [yaw.sin(), -yaw.cos()];
        // Whoever has been far away for a while is somebody new.
        let turn = seen.turn;
        if turn.is_multiple_of(64) {
            seen.all.retain(|_, (_, last)| *last + 64 > turn);
        }
    }

    /// Somebody skips an hour, or goes somewhere else: everybody is where the hour has them.
    pub fn forget(&self) {
        self.0.borrow_mut().all.clear();
    }
}

impl Seen {
    fn sees(&self, at: V2) -> bool {
        let far = gap(at, self.eye);
        far < FAR && dot(sub(at, self.eye), self.way) > WITHIN * far - 2.0
    }
}

/// A moment in a town.
#[derive(Debug, Clone, Copy)]
pub struct Moment<'a> {
    /// How many seconds the visit has lasted.
    pub seconds: f64,
    /// The hour of the day.
    pub hour: f32,
    /// Who watches, if somebody does.
    pub watched: Option<&'a Watched>,
}

impl Moment<'_> {
    /// Is somebody there who is at this spot, when the hour says whether they should be?
    pub(crate) fn shows(&self, key: Key, due: bool, at: V2) -> bool {
        let Some(watched) = self.watched else {
            return due;
        };
        let seen = &mut *watched.0.borrow_mut();
        let turn = seen.turn;
        let last = seen.all.get(&key).filter(|l| l.1 + 2 > turn).map(|l| l.0);
        let there = match last {
            Some(was) if was != due && seen.sees(at) => was,
            _ => due,
        };
        seen.all.insert(key, (there, turn));
        there
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whoever_is_seen_stays_until_one_looks_away() {
        let watched = Watched::default();
        let key = (Going::Person, 1, 2);
        let ahead = [0.0, -10.0];
        let there = |yaw: f32, due: bool| {
            watched.look([0.0; 2], yaw);
            let now = Moment {
                seconds: 0.0,
                hour: 12.0,
                watched: Some(&watched),
            };
            now.shows(key, due, ahead)
        };
        let back = std::f32::consts::PI;
        assert!(there(0.0, true));
        assert!(there(0.0, false), "gone before one's eyes");
        assert!(!there(back, false));
        assert!(!there(0.0, true), "there out of nothing");
        assert!(there(back, true));
        watched.forget();
        assert!(!there(0.0, false));
    }
}
