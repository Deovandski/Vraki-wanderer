//! The weather of any spot on any day, worked out from the date alone.
//!
//! The rules are the Atlas's (`weather/weather.json`), and so are the steps: they are the ones of `src/atlas/weather.ts`
//! there, in the same order, explained in its `weather/README.md`. Only whole-number hashing, + - * / and square roots, so
//! every computer gets the same answer, and a test holds this version to the Atlas's own worked examples. Its wind is in
//! `wind.rs`.

use crate::wind::{Blows, Land};
use crate::{Point, Refused, refuse};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Which weather it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Sort {
    /// Hardly a cloud.
    Clear,
    /// Clouds, and the sun between them.
    Cloudy,
    /// Rain.
    Rain,
    /// Heavy rain.
    Storm,
    /// Fog.
    Fog,
    /// Snow.
    Snow,
}

impl Sort {
    /// All of them.
    pub const ALL: [Sort; 6] = [
        Sort::Clear,
        Sort::Cloudy,
        Sort::Rain,
        Sort::Storm,
        Sort::Fog,
        Sort::Snow,
    ];

    /// Its name in the Atlas's files.
    pub const fn name(self) -> &'static str {
        match self {
            Sort::Clear => "clear",
            Sort::Cloudy => "cloudy",
            Sort::Rain => "rain",
            Sort::Storm => "storm",
            Sort::Fog => "fog",
            Sort::Snow => "snow",
        }
    }
}

/// The weather during one half timehunk, which is an hour and a half.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Weather {
    /// Which weather it is.
    pub sort: Sort,
    /// Degrees Celsius.
    pub degrees: f64,
    /// Percent.
    pub humidity: f64,
    /// How wet a spot is before its climate has its say. 0 is the middle.
    pub wet: f64,
    /// There is fog, on its own or with the rain.
    pub fog: bool,
}

/// How many half timehunks a day has.
pub const HUNKS: u32 = 16;

/// One climate, as `weather.json` has it.
#[derive(Debug, Clone, Deserialize)]
struct Raw {
    km: f64,
    water: bool,
    swing: f64,
    odds: [[f64; 5]; 4],
    warm: Option<[f64; 4]>,
    dry: Option<f64>,
    degrees: Option<[f64; 4]>,
    percent: Option<[f64; 4]>,
    steady: Option<f64>,
    lag: Option<u32>,
    #[serde(default)]
    always_fog: bool,
    every_day: Option<EveryDay>,
}

#[derive(Debug, Clone, Deserialize)]
struct EveryDay {
    weather: Sort,
    hunks: Vec<u32>,
}

/// The climate of a place: what [`Weathers::at`] needs to know about it.
#[derive(Debug, Clone)]
pub struct Climate {
    raw: Raw,
    t: [f64; 4],
    h: [f64; 4],
    odds: [[f64; 4]; 5],
}

/// The part of `weather.json` that this engine reads.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub(crate) struct Rules {
    seed: u32,
    days: [u32; 4],
    temperature: [[f64; 5]; 4],
    humidity: [[f64; 5]; 4],
    pub(crate) drift: [f64; 2],
    pub(crate) spell: f64,
    snow_at: f64,
    cold_snap: ColdSnap,
    warm_spell: WarmSpell,
    pub(crate) land: Land,
    pub(crate) wind: Blows,
    climates: HashMap<String, serde_json::Value>,
    zones: HashMap<String, Vec<String>>,
    places: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct ColdSnap {
    months: [f64; 4],
    drop: f64,
    lift: f64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct WarmSpell {
    years: f64,
    degrees: f64,
    span: f64,
    still: [f64; 2],
    ease: f64,
}

/// The weather of the whole world, on every day there is.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(try_from = "Rules", into = "Rules")]
pub struct Weathers {
    pub(crate) rules: Rules,
    /// The middle of each month, and the days of a year.
    mids: [f64; 4],
    pub(crate) year: f64,
    /// How much of each month's average each month's middle makes.
    share: [[f64; 4]; 4],
}

/// Which month, the next one, and how far between their middles.
pub(crate) type Season = (usize, usize, f64);

const ROOT3: f64 = 1.732_050_807_568_877_2;

/// How much of a bell curve lies below a number, every eighth from 0 to 4. A table, because exp() differs between
/// computers.
const BELL: [f64; 33] = [
    0.5, 0.549738, 0.598706, 0.64617, 0.691462, 0.734014, 0.773373, 0.809213, 0.841345, 0.869705,
    0.89435, 0.915434, 0.933193, 0.947919, 0.959941, 0.969604, 0.97725, 0.983207, 0.987776,
    0.991226, 0.99379, 0.995638, 0.996975, 0.997931, 0.99865, 0.999116, 0.999423, 0.99963,
    0.999767, 0.999856, 0.999912, 0.999947, 1.0,
];

/// How the warmth of a day goes, from midnight: coldest before sunrise, warmest after noon.
pub(crate) const DAY: [f64; 16] = [
    -0.65, -0.75, -0.85, -0.9, -0.7, -0.3, 0.15, 0.55, 0.85, 1.0, 0.95, 0.75, 0.4, 0.1, -0.2, -0.4,
];

impl TryFrom<Rules> for Weathers {
    type Error = Refused;

    fn try_from(rules: Rules) -> Result<Weathers, Refused> {
        let mut mids = [0.0; 4];
        let mut year = 0.0;
        for (mid, days) in mids.iter_mut().zip(rules.days) {
            *mid = year + f64::from(days) / 2.0;
            year += f64::from(days);
        }
        let mut out = Weathers {
            rules,
            mids,
            year,
            share: [[0.0; 4]; 4],
        };
        let mut d = 0.0;
        for (m, days) in out.rules.days.into_iter().enumerate() {
            let n = f64::from(days);
            for _ in 0..days {
                let (a, b, far) = out.season(d);
                out.share[m][a] += (1.0 - far) / n;
                out.share[m][b] += far / n;
                d += 1.0;
            }
        }
        // Every climate is made once, so a bad one is found when the file is read.
        for id in out.rules.climates.keys() {
            out.climate(id, None)?;
        }
        for (id, own) in &out.rules.places {
            let of = own["climate"].as_str().unwrap_or_default();
            out.climate(of, Some(own))
                .map_err(|e| Refused(format!("the place {id}: {e}")))?;
        }
        for id in out.rules.zones.keys() {
            if !out.rules.climates.contains_key(id) {
                return refuse(format!("the zones of a climate {id} that isn't there"));
            }
        }
        Ok(out)
    }
}

impl From<Weathers> for Rules {
    fn from(w: Weathers) -> Rules {
        w.rules
    }
}

impl Weathers {
    /// Reads `weather/weather.json`.
    pub fn read(file: &str, text: &str) -> Result<Weathers, Refused> {
        serde_json::from_str(text).map_err(|e| Refused(format!("{file}: {e}")))
    }

    /// The climate of a place on the map: its own if it has one, else its zone's, else the coast's.
    pub fn place(&self, id: &str, zone: &str) -> Result<Climate, Refused> {
        if let Some(own) = self.rules.places.get(id) {
            return self.climate(own["climate"].as_str().unwrap_or_default(), Some(own));
        }
        let of = self
            .rules
            .zones
            .iter()
            .find(|(_, zones)| zones.iter().any(|z| z == zone));
        self.climate(of.map_or("coast", |(c, _)| c), None)
    }

    /// One of the climates, with what a place has of its own.
    pub fn climate(&self, id: &str, own: Option<&serde_json::Value>) -> Result<Climate, Refused> {
        let Some(serde_json::Value::Object(mut all)) = self.rules.climates.get(id).cloned() else {
            return refuse(format!("there is no climate {id:?}"));
        };
        if let Some(serde_json::Value::Object(own)) = own {
            all.extend(own.clone());
        }
        let raw: Raw = serde_json::from_value(all.into())
            .map_err(|e| Refused(format!("the climate {id}: {e}")))?;
        let humid = if raw.water { raw.km } else { raw.km.max(1.0) };
        let degrees = raw.degrees.unwrap_or_else(|| {
            [0, 1, 2, 3].map(|m| {
                height(&self.rules.temperature[m], raw.km) + raw.warm.map_or(0.0, |w| w[m])
            })
        });
        let percent = raw.percent.unwrap_or_else(|| {
            [0, 1, 2, 3].map(|m| height(&self.rules.humidity[m], humid) + raw.dry.unwrap_or(0.0))
        });
        Ok(Climate {
            t: self.solve(degrees),
            h: self.solve(percent),
            odds: [0, 1, 2, 3, 4].map(|k| raw.odds.map(|r| r[k] / 100.0)),
            raw,
        })
    }

    /// The weather at a moment: the day, on the count of the Bahyum-meter, with its hours as a part of it.
    pub fn over(&self, day: f64, at: Point, c: &Climate) -> Weather {
        let hunk = (day.rem_euclid(1.0) * f64::from(HUNKS)) as u32;
        self.at(day.floor(), hunk.min(HUNKS - 1), at, c)
    }

    /// The weather of a half timehunk. 0 is midnight, and 8 noon.
    pub fn at(&self, day: f64, hunk: u32, [x, y]: Point, c: &Climate) -> Weather {
        let r = &self.rules;
        let t = day + f64::from(hunk) / 16.0;
        let s = self.season(day.rem_euclid(self.year) + f64::from(hunk) / 16.0);
        let wet = self.fronts(t, x, y);
        let u = below(wet);
        let [clear, cloudy, rain, _, fog] = c.odds.map(|v| mix(&v, s));
        let dry = clear + cloudy + fog;
        let mut sort = if u >= dry + rain {
            Sort::Storm
        } else if u >= dry {
            Sort::Rain
        } else if c.raw.always_fog
            || below(self.noise(53, x / 700.0, y / 700.0, t / 2.0)) < fog / dry
        {
            Sort::Fog
        } else if u < (dry * clear) / (clear + cloudy) {
            Sort::Clear
        } else {
            Sort::Cloudy
        };
        if let Some(e) = &c.raw.every_day
            && e.hunks.contains(&hunk)
            && sort != Sort::Storm
        {
            sort = e.weather;
        }
        let mood =
            -0.4 * wet + 0.916_515_138_991_168 * self.noise(71, x / 1600.0, y / 1600.0, t / 5.0);
        let cold = smooth(((-0.5 - mood) * 2.0).clamp(0.0, 1.0));
        let steady = c.raw.steady.unwrap_or(1.0);
        let lag = c.raw.lag.unwrap_or(0) % 16;
        let degrees = mix(&c.t, s)
            + steady * 2.6 * mood
            + c.raw.swing * DAY[((hunk + 16 - lag) % 16) as usize]
            + steady * mix(&r.cold_snap.months, s) * (r.cold_snap.lift - r.cold_snap.drop * cold)
            + self.warm_spell(t, x, y);
        if degrees <= r.snow_at && matches!(sort, Sort::Rain | Sort::Storm) {
            sort = Sort::Snow;
        }
        Weather {
            sort,
            degrees,
            humidity: (mix(&c.h, s) + 6.0 * wet).clamp(5.0, 100.0),
            wet,
            fog: sort == Sort::Fog || c.raw.always_fog,
        }
    }

    /// Big fronts, small showers, and wet or dry seasons.
    pub(crate) fn fronts(&self, t: f64, x: f64, y: f64) -> f64 {
        let ([dx, dy], s) = (self.rules.drift, self.rules.spell);
        let (u, v) = (x - dx * t, y - dy * t);
        0.82 * self.noise(11, u / 1100.0, v / 1100.0, t / (2.0 * s))
            + 0.5 * self.noise(23, u / 420.0, v / 420.0, t / s)
            + 0.278_567_765_543_682_4 * self.noise(37, x / 3000.0, y / 3000.0, t / 120.0)
    }

    /// Degrees above or below the lore's tables, over decades, and none in the years of Vols 1 to 3.
    fn warm_spell(&self, t: f64, x: f64, y: f64) -> f64 {
        let w = &self.rules.warm_spell;
        let gap = (w.still[0] * self.year - t).max(t - (w.still[1] + 1.0) * self.year)
            / (w.ease * self.year);
        if gap <= 0.0 {
            return 0.0;
        }
        w.degrees
            * smooth(gap.min(1.0))
            * self.noise(97, x / w.span, y / w.span, t / (w.years * self.year))
    }

    pub(crate) fn season(&self, day: f64) -> Season {
        for m in (0..4).rev() {
            if day >= self.mids[m] {
                let next = if m == 3 {
                    self.mids[0] + self.year
                } else {
                    self.mids[m + 1]
                };
                let far = (day - self.mids[m]) / (next - self.mids[m]);
                return (m, (m + 1) % 4, smooth(far));
            }
        }
        let from = self.mids[3];
        let far = (day + self.year - from) / (self.mids[0] + self.year - from);
        (3, 0, smooth(far))
    }

    /// What the four middles must be, so that each month's average is the lore's number.
    fn solve(&self, v: [f64; 4]) -> [f64; 4] {
        let mut a = v;
        for _ in 0..40 {
            for m in 0..4 {
                let mut rest = v[m];
                for n in 0..4 {
                    if n != m {
                        rest -= self.share[m][n] * a[n];
                    }
                }
                a[m] = rest / self.share[m][m];
            }
        }
        a
    }

    /// Smooth noise between the corners of a grid, with a spread of 1 everywhere.
    pub(crate) fn noise(&self, salt: u32, x: f64, y: f64, t: f64) -> f64 {
        let (i, j, k) = (x.floor(), y.floor(), t.floor());
        let (a, b, c) = (smooth(x - i), smooth(y - j), smooth(t - k));
        let (mut sum, mut len) = (0.0, 0.0);
        let side = |on: bool, v: f64| if on { v } else { 1.0 - v };
        for p in 0..8i64 {
            let on = [p & 1, (p >> 1) & 1, p >> 2];
            let w = side(on[0] == 1, a) * side(on[1] == 1, b) * side(on[2] == 1, c);
            if w > 0.0 {
                let corner = [i as i64 + on[0], j as i64 + on[1], k as i64 + on[2]];
                sum += w * self.die(salt, corner);
                len += w * w;
            }
        }
        sum / len.sqrt()
    }

    /// One die for a corner: the sum of four even dice, close to a bell curve around 0 with a spread of 1.
    fn die(&self, salt: u32, corner: [i64; 3]) -> f64 {
        let mut h = bias(self.rules.seed.wrapping_add(salt));
        for n in corner {
            h = bias(h.wrapping_add(n as u32));
        }
        let g = bias(h.wrapping_add(0x9e37_79b9));
        let four = (h % 65536) + (h >> 16) + (g % 65536) + (g >> 16);
        (f64::from(four) / 65536.0 - 2.0) * ROOT3
    }
}

/// lowbias32, the hash of the Bahyum-meter.
fn bias(x: u32) -> u32 {
    let x = (x ^ (x >> 16)).wrapping_mul(0x7feb_352d);
    let x = (x ^ (x >> 15)).wrapping_mul(0x846c_a68b);
    x ^ (x >> 16)
}

fn smooth(f: f64) -> f64 {
    f * f * (3.0 - 2.0 * f)
}

fn below(z: f64) -> f64 {
    let q = z.abs().min(4.0) * 8.0;
    let i = (q.floor() as usize).min(31);
    let v = BELL[i] + (BELL[i + 1] - BELL[i]) * (q - i as f64);
    if z < 0.0 { 1.0 - v } else { v }
}

fn mix(v: &[f64; 4], (a, b, far): Season) -> f64 {
    v[a] + (v[b] - v[a]) * far
}

/// The lore's column for a height, straight between two columns.
fn height(row: &[f64; 5], km: f64) -> f64 {
    let i = (km / 2.0).floor().clamp(0.0, 3.0) as usize;
    row[i] + ((row[i + 1] - row[i]) * (km - 2.0 * i as f64)) / 2.0
}

/// The zones of the world map: which one a spot is in.
#[derive(Debug, Clone, Deserialize)]
pub struct Zones {
    zones: Vec<Zone>,
}

#[derive(Debug, Clone, Deserialize)]
struct Zone {
    id: String,
    shapes: Vec<Vec<Point>>,
}

impl Zones {
    /// Reads `world/zones.json`.
    pub fn read(file: &str, text: &str) -> Result<Zones, Refused> {
        serde_json::from_str(text).map_err(|e| Refused(format!("{file}: {e}")))
    }

    /// The zone around a spot of the map, or an empty word outside all of them.
    pub fn at(&self, [x, y]: Point) -> &str {
        let covers = |z: &&Zone| {
            let mut inside = false;
            for ring in &z.shapes {
                for (i, a) in ring.iter().enumerate() {
                    let b = ring[(i + ring.len() - 1) % ring.len()];
                    if (a[1] > y) != (b[1] > y)
                        && x < ((b[0] - a[0]) * (y - a[1])) / (b[1] - a[1]) + a[0]
                    {
                        inside = !inside;
                    }
                }
            }
            inside
        };
        self.zones.iter().find(covers).map_or("", |z| &z.id)
    }
}
