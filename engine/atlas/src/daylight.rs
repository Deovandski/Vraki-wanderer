//! Where the sun and the moon stand over a spot of the world, and what day it is there.
//!
//! The numbers are the Atlas's (`daylight/daylight.json`, `world/calendar.json`), and so are the steps: they are the ones
//! of `src/atlas/sun.ts` there, explained in its `daylight/README.md`. Day 0 is the first day of the year 0, and what
//! comes after the point is the time from midnight, on one clock for all of Vraki. Angles are in degrees.

use crate::{Point, Refused, WorldMap, read_format, refuse};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct RawRules {
    clock: RawClock,
    planet: RawPlanet,
    midsummer: RawMidsummer,
    moon: RawMoon,
    look: RawLook,
}
#[derive(Deserialize)]
struct RawClock {
    place: String,
}
#[derive(Deserialize)]
struct RawPlanet {
    km_around: f64,
    middle_south: f64,
    tilt: f64,
}
#[derive(Deserialize)]
struct RawMidsummer {
    of: f64,
}
#[derive(Deserialize)]
struct RawMoon {
    days: f64,
    full: RawFull,
    colour: String,
}
#[derive(Deserialize)]
struct RawFull {
    year: f64,
    of: f64,
}
#[derive(Deserialize)]
struct RawLook {
    glow: [f32; 3],
}

/// The sky over Vraki.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sky {
    noon: f64,
    middle: f64,
    across: f64,
    down: f64,
    middle_south: f64,
    tilt: f64,
    midsummer: f64,
    month: f64,
    /// A day with a full moon.
    pub full_moon: f64,
    /// The moon's colour, which the World Lore gives the night sky too: red, green and blue from 0 to 1.
    pub moon: [f32; 3],
    /// The colour of a sunrise.
    pub glow: [f32; 3],
}

/// Where something stands in the sky.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Seen {
    /// Degrees above the horizon, and below it with a minus.
    pub height: f64,
    /// Which way to look: 0 is north, 90 east, 180 south, 270 west.
    pub side: f64,
}

/// The sky over one spot at one moment.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Heavens {
    /// The sun.
    pub sun: Seen,
    /// The moon.
    pub moon: Seen,
    /// How much of the moon is lit, 0 to 1.
    pub lit: f64,
}

const YEAR: f64 = 365.0;

impl Sky {
    /// Reads `daylight/daylight.json`. The world map says how large the world is, and where the place whose clock counts.
    pub fn read(file: &str, text: &str, world: &WorldMap) -> Result<Sky, Refused> {
        let raw: RawRules =
            serde_json::from_str(text).map_err(|e| Refused(format!("{file}: {e}")))?;
        let Some(home) = world.places.iter().find(|p| p.id == raw.clock.place) else {
            return refuse(format!(
                "{file}: its clock is {}'s, and the map has no such place",
                raw.clock.place
            ));
        };
        let colour = raw.moon.colour.strip_prefix('#').unwrap_or_default();
        let Ok(colour) = u32::from_str_radix(colour, 16) else {
            return refuse(format!(
                "{file}: {} isn't a colour for the moon",
                raw.moon.colour
            ));
        };
        let down = world.metres_per_pixel() / 1000.0 * 360.0 / raw.planet.km_around;
        Ok(Sky {
            noon: home.x,
            middle: world.size[1] / 2.0,
            across: down / raw.planet.middle_south.to_radians().cos(),
            down,
            middle_south: raw.planet.middle_south,
            tilt: raw.planet.tilt,
            midsummer: raw.midsummer.of,
            month: raw.moon.days,
            full_moon: raw.moon.full.year * YEAR + raw.moon.full.of - 1.0,
            moon: [16, 8, 0].map(|s| ((colour >> s) & 255) as f32 / 255.0),
            glow: raw.look.glow.map(|v| v / 255.0),
        })
    }

    /// When the sun comes up over a spot and when it goes down, in days after midnight.
    pub fn light(&self, day: f64, at: Point) -> [f64; 2] {
        let noon = day.floor() + 0.5 - (at[0] - self.noon) * self.across / 360.0;
        let up = |day: f64| self.over(day, at).sun.height > 0.0;
        // Between midnight and noon it comes up once, if it does at all.
        [-0.5, 0.5].map(|half| {
            let (mut dark, mut bright) = (noon + half, noon);
            for _ in 0..12 {
                let middle = (dark + bright) / 2.0;
                if up(middle) {
                    bright = middle;
                } else {
                    dark = middle;
                }
            }
            bright - day.floor()
        })
    }

    /// The sky over a spot of the world map.
    pub fn over(&self, day: f64, [x, y]: Point) -> Heavens {
        let of = day.rem_euclid(YEAR);
        let hour = (day.rem_euclid(1.0) - 0.5) * 360.0;
        let season = (of - (self.midsummer - 1.0)) / YEAR * 360.0;
        // How far south of the equator something stands that is this far past the sun's midsummer place.
        let leans = |on: f64| {
            (self.tilt.to_radians().sin() * on.to_radians().cos())
                .asin()
                .to_degrees()
        };
        let at = (self.middle_south + (y - self.middle) * self.down).to_radians();
        let seen = |hour: f64, south: f64| {
            let h = (hour + (x - self.noon) * self.across).to_radians();
            let s = south.to_radians();
            let up = at.sin() * s.sin() + at.cos() * s.cos() * h.cos();
            let north = at.sin() * s.cos() * h.cos() - at.cos() * s.sin();
            let east = -s.cos() * h.sin();
            Seen {
                height: up.clamp(-1.0, 1.0).asin().to_degrees(),
                side: east.atan2(north).to_degrees().rem_euclid(360.0),
            }
        };
        // The moon follows the sun, later every day. 0 is a new moon, a half a full one.
        let age = ((day - self.full_moon) / self.month + 0.5).rem_euclid(1.0);
        let behind = age * 360.0;
        Heavens {
            sun: seen(hour, leans(season)),
            moon: seen(hour - behind, leans(season + behind)),
            lit: (1.0 - behind.to_radians().cos()) / 2.0,
        }
    }
}

/// The Vraki calendar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Calendar {
    months: Vec<Month>,
    earth: Earth,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Month {
    name: String,
    days: u32,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Earth {
    year: f64,
    vraki: f64,
}

impl Calendar {
    /// Reads `world/calendar.json`.
    pub fn read(file: &str, text: &str) -> Result<Calendar, Refused> {
        #[derive(Deserialize)]
        struct Raw {
            months: Vec<Month>,
            earth: Earth,
        }
        let Raw { months, earth } = read_format(file, text, 1)?;
        if f64::from(months.iter().map(|m| m.days).sum::<u32>()) != YEAR {
            return refuse(format!("{file}: its months don't have 365 days together"));
        }
        Ok(Calendar { months, earth })
    }

    /// The Vraki day beside a day on Earth: its year, and how many days of it went by. February 29 is February 28's.
    pub fn beside(&self, year: f64, of: f64) -> f64 {
        let leap = year % 4.0 == 0.0 && (year % 100.0 != 0.0 || year % 400.0 == 0.0);
        let of = if leap && of >= 59.0 { of - 1.0 } else { of };
        (self.earth.vraki + year - self.earth.year) * YEAR + of
    }

    /// The same day of another year.
    pub fn in_year(&self, year: i32, day: f64) -> f64 {
        f64::from(year) * YEAR + day.rem_euclid(YEAR)
    }

    /// The year of a day, its month from 0, and its date.
    pub fn date(&self, day: f64) -> [i32; 3] {
        let mut left = day.rem_euclid(YEAR) as u32;
        let mut month = 0;
        for (n, m) in self.months.iter().enumerate() {
            month = n;
            if left < m.days {
                break;
            }
            left -= m.days;
        }
        [(day / YEAR).floor() as i32, month as i32, left as i32 + 1]
    }

    /// A date in words: "Adrian 80th, 1039 A.G."
    pub fn words(&self, day: f64) -> String {
        let [year, n, date] = self.date(day);
        let month = &self.months[n as usize];
        let end = match (date % 100, date % 10) {
            (11..=13, _) => "th",
            (_, 1) => "st",
            (_, 2) => "nd",
            (_, 3) => "rd",
            _ => "th",
        };
        format!("{} {date}{end}, {year} A.G.", month.name)
    }
}
