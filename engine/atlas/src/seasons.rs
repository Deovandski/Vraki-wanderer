//! Which season a town shows on a day, and how much snow lies there.
//!
//! The days of the turns and how snow falls and melts are the Atlas's (`seasons/seasons.json`), and so are the steps: they
//! are the ones of `src/atlas/seasons.ts` there, explained in its `seasons/README.md`. A day is counted as everywhere:
//! `year × 365 + the days of the year that went by + the time of day`.

use crate::{Climate, HUNKS, Point, Refused, Sort, Weathers, read_format, refuse};
use serde::{Deserialize, Serialize};

const YEAR: f64 = 365.0;
/// Snow is worked out four times a day.
const TIMES: f64 = 4.0;

/// One of the four.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[allow(missing_docs)]
pub enum Season {
    Spring,
    Summer,
    Fall,
    Winter,
}

impl Season {
    /// All four, in the order of a year.
    pub const ALL: [Season; 4] = [Season::Spring, Season::Summer, Season::Fall, Season::Winter];

    /// Its name, as in the Atlas's files.
    pub const fn name(self) -> &'static str {
        match self {
            Season::Spring => "spring",
            Season::Summer => "summer",
            Season::Fall => "fall",
            Season::Winter => "winter",
        }
    }
}

/// How far a day is on the way from one season to the next.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Turn {
    /// The season that ends.
    pub from: Season,
    /// The one that begins. Between two turns it is the same as `from`.
    pub to: Season,
    /// How much of the turn is done, 0 to 1. Between two turns it is 1.
    pub part: f64,
}

impl Turn {
    /// One season, and no turn.
    pub const fn whole(season: Season) -> Turn {
        Turn {
            from: season,
            to: season,
            part: 1.0,
        }
    }
}

/// A turn to a season: its first day of the year, and the day after its last.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Days {
    to: Season,
    from: f64,
    until: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct SnowRules {
    falls: f64,
    melts: f64,
    rain: f64,
    days: f64,
}

/// The rules of `seasons/seasons.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Seasons {
    turns: Vec<Days>,
    snow: SnowRules,
}

impl Seasons {
    /// Reads `seasons/seasons.json`.
    pub fn read(file: &str, text: &str) -> Result<Seasons, Refused> {
        #[derive(Deserialize)]
        struct Raw {
            months: Vec<(String, f64)>,
            turns: Vec<RawTurn>,
            snow: SnowRules,
        }
        #[derive(Deserialize)]
        struct RawTurn {
            to: Season,
            from: (String, f64),
            until: (String, f64),
        }
        let Raw {
            months,
            turns,
            snow,
        } = read_format(file, text, 1)?;
        let of_year = |(month, date): &(String, f64)| {
            let Some(m) = months.iter().position(|m| m.0 == *month) else {
                return refuse(format!("{file}: there is no month called {month}"));
            };
            Ok(months[..m].iter().map(|m| m.1).sum::<f64>() + date - 1.0)
        };
        let turns = turns
            .iter()
            .map(|t| {
                Ok(Days {
                    to: t.to,
                    from: of_year(&t.from)?,
                    until: of_year(&t.until)? + 1.0,
                })
            })
            .collect::<Result<Vec<_>, Refused>>()?;
        if turns.is_empty() {
            return refuse(format!("{file}: it has no turns"));
        }
        for (i, t) in turns.iter().enumerate() {
            let next = turns.get(i + 1).map_or(YEAR, |n| n.from);
            if t.until <= t.from || t.until > next {
                return refuse(format!(
                    "{file}: the turn to {} doesn't fit between the others",
                    t.to.name()
                ));
            }
        }
        Ok(Seasons { turns, snow })
    }

    /// The season on a day.
    pub fn on(&self, day: f64) -> Turn {
        let now = day.rem_euclid(YEAR);
        let last = self.turns.len() - 1;
        let Some(i) = self.turns.iter().rposition(|t| t.from <= now) else {
            // Before the first turn of a year it is still the last season of the old one.
            return Turn::whole(self.turns[last].to);
        };
        let t = &self.turns[i];
        if now >= t.until {
            return Turn::whole(t.to);
        }
        Turn {
            from: self.turns[if i == 0 { last } else { i - 1 }].to,
            to: t.to,
            part: (now - t.from) / (t.until - t.from),
        }
    }

    /// How many whole days it is from a day to the middle of the season that comes next.
    pub fn to_next(&self, day: f64) -> f64 {
        let now = day.rem_euclid(YEAR);
        let middles = self.turns.iter().enumerate().map(|(i, t)| {
            let next = &self.turns[(i + 1) % self.turns.len()];
            let end = next.from + if next.from < t.until { YEAR } else { 0.0 };
            ((t.until + end) / 2.0).floor()
        });
        let here = self.on(day).to;
        middles
            .zip(&self.turns)
            .filter(|(_, t)| t.to != here)
            .map(|(m, _)| (m - now).rem_euclid(YEAR).ceil())
            .fold(YEAR, f64::min)
    }

    /// How much of the ground is white at a spot of the map, 0 to 1. It starts from nothing some days earlier, so a date
    /// always looks the same.
    pub fn snow(&self, day: f64, at: Point, weathers: &Weathers, climate: &Climate) -> f64 {
        let step = (day * TIMES).floor();
        let first = step - self.snow.days * TIMES + 1.0;
        let mut lies = 0.0f64;
        let mut now = 0.0;
        for n in 0..=(step - first) as u32 + 1 {
            let s = first + f64::from(n);
            let whole = (s / TIMES).floor();
            let hunk = (s - whole * TIMES) as u32 * (HUNKS / TIMES as u32);
            let w = weathers.at(whole, hunk, at, climate);
            let wet = matches!(w.sort, Sort::Rain | Sort::Storm);
            now = lies;
            lies += if w.sort == Sort::Snow {
                self.snow.falls
            } else {
                -w.degrees.max(0.0) * self.snow.melts * if wet { self.snow.rain } else { 1.0 }
            };
            lies = lies.clamp(0.0, 1.0);
        }
        now + (lies - now) * (day * TIMES - step)
    }
}
