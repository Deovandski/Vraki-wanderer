//! The wind over any spot of the map, worked out from the date alone, as the weather is.
//!
//! The steps are the Atlas's (`wind` and `shaped` in its `src/atlas/weather.ts`): what usually blows there in the month,
//! swirls around the fronts, gusts where it is wet, and the mountains, which `weather/ground.json` holds. A test holds this
//! version to the Atlas's own worked examples.

use crate::weather::DAY;
use crate::{HUNKS, Point, Refused, Weathers, refuse};
use serde::{Deserialize, Serialize};

/// Which way the air goes over a spot, in km/h.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Wind {
    /// To the east. A wind from the east has less than 0 here.
    pub east: f64,
    /// To the south.
    pub south: f64,
}

impl Wind {
    /// How fast it is, in km/h.
    pub fn speed(&self) -> f64 {
        (self.east * self.east + self.south * self.south).sqrt()
    }

    /// The side that it comes from, as people name a wind. Nothing when it's calm.
    pub fn from(&self) -> Option<&'static str> {
        const SIDES: [&str; 8] = [
            "north",
            "northeast",
            "east",
            "southeast",
            "south",
            "southwest",
            "west",
            "northwest",
        ];
        if self.speed() < 1.0 {
            return None;
        }
        let round = (-self.east).atan2(self.south).to_degrees() / 45.0;
        Some(SIDES[round.round().rem_euclid(8.0) as usize])
    }
}

/// How the mountains shape the wind, as `weather/ground.json` has it.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Ground {
    /// How far apart its spots are on the map.
    step: f64,
    /// The height of every spot, in tenths of a kilometre.
    height: Vec<Vec<i16>>,
    /// Four numbers for every spot, in hundredths of the wind: what an east wind gains to the east and to the south, then
    /// what a south wind does.
    bend: Vec<Vec<i16>>,
}

impl Ground {
    /// Reads `weather/ground.json`.
    pub fn read(file: &str, text: &str) -> Result<Ground, Refused> {
        let g: Ground = serde_json::from_str(text).map_err(|e| Refused(format!("{file}: {e}")))?;
        let wide = g.height.first().map_or(0, Vec::len);
        let whole = g.step > 0.0
            && wide > 1
            && g.height.len() > 1
            && g.bend.len() == g.height.len()
            && g.height.iter().all(|r| r.len() == wide)
            && g.bend.iter().all(|r| r.len() == wide * 4);
        if whole {
            Ok(g)
        } else {
            refuse(format!("{file}: its rows are not equally long"))
        }
    }

    /// One of the `n` numbers of a spot, straight between the four around it.
    fn at(&self, rows: &[Vec<i16>], n: usize, k: usize, [x, y]: Point) -> f64 {
        let (wide, high) = (self.height[0].len(), self.height.len());
        let a = (x / self.step).clamp(0.0, (wide - 1) as f64);
        let b = (y / self.step).clamp(0.0, (high - 1) as f64);
        let (i, j) = ((a as usize).min(wide - 2), (b as usize).min(high - 2));
        let along = |r: &[i16]| {
            let (p, q) = (f64::from(r[i * n + k]), f64::from(r[(i + 1) * n + k]));
            p + (q - p) * (a - i as f64)
        };
        let (p, q) = (along(&rows[j]), along(&rows[j + 1]));
        p + (q - p) * (b - j as f64)
    }

    /// How high the ground is at a spot of the map, in kilometres.
    pub fn km(&self, at: Point) -> f64 {
        self.at(&self.height, 1, 0, at) / 10.0
    }
}

/// What `weather.json` says about the wind.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub(crate) struct Blows {
    reach: f64,
    swirl: f64,
    day: f64,
    wet: f64,
    usual: Vec<Usual>,
}

/// What usually blows around one spot, in the middle of each month.
#[derive(Debug, Clone, Deserialize, Serialize)]
struct Usual {
    at: Point,
    flow: [Point; 4],
}

/// What `weather.json` says about the mountains.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub(crate) struct Land {
    tall: f64,
    lee: f64,
    top: f64,
}

impl Weathers {
    /// The wind at a moment: the day, on the count of the Bahyum-meter, with its hours as a part of it.
    pub fn wind_over(&self, day: f64, at: Point, ground: &Ground) -> Wind {
        let hunk = (day.rem_euclid(1.0) * f64::from(HUNKS)) as u32;
        self.wind(day.floor(), hunk.min(HUNKS - 1), at, ground)
    }

    /// The wind of a half timehunk. 0 is midnight, and 8 noon.
    pub fn wind(&self, day: f64, hunk: u32, [x, y]: Point, ground: &Ground) -> Wind {
        let r = &self.rules;
        let ([dx, dy], w) = (r.drift, &r.wind);
        let t = day + f64::from(hunk) / 16.0;
        let usual = self.usual_wind(day.rem_euclid(self.year) + f64::from(hunk) / 16.0, [x, y]);
        let big = |a: f64, b: f64| {
            let (u, v) = ((a - dx * t) / 1100.0, (b - dy * t) / 1100.0);
            self.noise(11, u, v, t / (2.0 * r.spell))
        };
        let calm = 1.0 + w.day * DAY[hunk as usize % 16];
        let gust = 1.0 + w.wet * self.fronts(t, x, y).max(0.0);
        let free = [
            (usual[0] * calm + w.swirl * (big(x, y + 60.0) - big(x, y - 60.0))) * gust,
            (usual[1] * calm - w.swirl * (big(x + 60.0, y) - big(x - 60.0, y))) * gust,
        ];
        self.shaped([x, y], free, ground)
    }

    /// What usually blows at a spot: the spots of the file around it, the near ones more than the far ones.
    fn usual_wind(&self, day: f64, [x, y]: Point) -> Point {
        let (a, b, far) = self.season(day);
        let w = &self.rules.wind;
        let (mut out, mut all) = ([0.0; 2], 0.0);
        for p in &w.usual {
            let (u, v) = ((x - p.at[0]) / w.reach, (y - p.at[1]) / w.reach);
            let away = u * u + v * v + 0.1;
            let much = 1.0 / (away * away);
            for (k, o) in out.iter_mut().enumerate() {
                *o += much * (p.flow[a][k] + (p.flow[b][k] - p.flow[a][k]) * far);
            }
            all += much;
        }
        out.map(|v| v / all)
    }

    /// The wind that the mountains leave of a free one: bent around them, weak behind them and strong on their tops.
    fn shaped(&self, at: Point, [east, south]: [f64; 2], ground: &Ground) -> Wind {
        let land = &self.rules.land;
        let free = (east * east + south * south).sqrt();
        if free == 0.0 {
            return Wind::default();
        }
        let here = ground.km(at);
        let mut shade: f64 = 0.0;
        for k in 1..7 {
            let back = ground.step * f64::from(k) / free;
            let there = ground.km([at[0] - east * back, at[1] - south * back]);
            shade = shade.max((there - here) * f64::from(7 - k) / 7.0);
        }
        let up = (here / land.tall).min(1.0);
        let low = (1.0 - up) * (1.0 - land.lee * (shade / 4.0).min(1.0));
        let [ee, es, se, ss] = [0, 1, 2, 3].map(|k| ground.at(&ground.bend, 4, k, at) / 100.0);
        Wind {
            east: low * (east + ee * east + se * south) + up * land.top * east,
            south: low * (south + es * east + ss * south) + up * land.top * south,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Wind;

    #[test]
    fn a_wind_is_named_after_the_side_it_comes_from() {
        let from = |east: f64, south: f64| Wind { east, south }.from();
        assert_eq!(from(-20.0, 0.0), Some("east"));
        assert_eq!(from(0.0, 20.0), Some("north"));
        assert_eq!(from(0.0, -20.0), Some("south"));
        assert_eq!(from(-14.0, -14.0), Some("southeast"));
        assert_eq!(from(14.0, 14.0), Some("northwest"));
        assert_eq!(from(0.3, 0.3), None);
    }
}
