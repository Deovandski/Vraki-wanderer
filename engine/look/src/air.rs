//! What the weather does to a picture: the clouds, how far one sees, and what falls.

use crate::Layer;
use crate::mesh::Mesh;
use crate::palette::rgb;
use atlas::{HUNKS, Sort, Weather};

/// The air of a moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Air {
    /// The colour of the clouds by day.
    pub cloud: [f32; 3],
    /// How much of the sky they cover, 0 to 1.
    pub covers: f32,
    /// How much light comes through them, 0 to 1.
    pub light: f32,
    /// How far one sees, as a part of a clear day's.
    pub far: f32,
    /// How hard it rains, 0 to 1.
    pub rain: f32,
    /// How hard it snows, 0 to 1.
    pub snow: f32,
}

impl Air {
    /// A clear day.
    pub const CLEAR: Air = Air {
        cloud: [1.0; 3],
        covers: 0.0,
        light: 1.0,
        far: 1.0,
        rain: 0.0,
        snow: 0.0,
    };

    /// The air of a weather. The clouds have the colours of the Atlas's own sky (its `src/atlas/sky.ts`). From below they
    /// cover more than on its map, where one has to see the ground through them. That, and how far one sees, is this
    /// engine's own.
    pub fn of(sort: Sort, fog: bool) -> Air {
        let (cloud, covers, light, far, rain, snow) = match sort {
            Sort::Clear => (0xffffff, 0.12, 1.0, 1.0, 0.0, 0.0),
            Sort::Cloudy => (0xffffff, 0.55, 0.94, 1.0, 0.0, 0.0),
            Sort::Rain => (0x9aa3b5, 0.95, 0.78, 0.62, 0.55, 0.0),
            Sort::Storm => (0x5d6577, 1.0, 0.6, 0.46, 1.0, 0.0),
            Sort::Fog => (0xd8dde3, 1.0, 0.9, 0.2, 0.0, 0.0),
            Sort::Snow => (0xe6ecf4, 0.95, 0.9, 0.5, 0.0, 0.7),
        };
        let mut air = Air {
            cloud: rgb(cloud),
            covers,
            light,
            far,
            rain,
            snow,
        };
        if fog && sort != Sort::Fog {
            // Rain in the fog is as pale as the two together, and as thick as the fog.
            let pale = Air::of(Sort::Fog, true);
            air.cloud = [0, 1, 2].map(|i| (air.cloud[i] + pale.cloud[i]) / 2.0);
            air.covers = 1.0;
            air.far = air.far.min(pale.far);
        }
        air
    }

    /// The air at a moment: the weather of its half timehunk, which goes over into the next one's during its last quarter.
    /// `weather` tells the weather of any day.
    pub fn over(day: f64, weather: impl Fn(f64) -> Weather) -> Air {
        const TURNS: f64 = 0.75;
        let of = |w: Weather| Air::of(w.sort, w.fog);
        let now = of(weather(day));
        let hunk = 1.0 / f64::from(HUNKS);
        let gone = (day / hunk).rem_euclid(1.0);
        if gone <= TURNS {
            return now;
        }
        let far = ((gone - TURNS) / (1.0 - TURNS)) as f32;
        now.to(&of(weather(day + hunk)), far * far * (3.0 - 2.0 * far))
    }

    fn to(self, next: &Air, t: f32) -> Air {
        let by = |a: f32, b: f32| a + (b - a) * t;
        Air {
            cloud: [0, 1, 2].map(|i| by(self.cloud[i], next.cloud[i])),
            covers: by(self.covers, next.covers),
            light: by(self.light, next.light),
            far: by(self.far, next.far),
            rain: by(self.rain, next.rain),
            snow: by(self.snow, next.snow),
        }
    }

    /// Whether it is wet enough for what shines in the rain.
    pub fn wet(&self) -> bool {
        self.rain > 0.2
    }
}

impl Mesh {
    /// The rain and the snow around somebody's eyes. Every drop has a name, its square of the ground and its number there,
    /// and falls by the seconds gone by, so nothing is kept from one picture to the next.
    pub fn falling(&mut self, air: &Air, eye: [f32; 3], seconds: f64) {
        /// The side of a square, how many squares one sees each way, and how high it falls from.
        const SIDE: f32 = 1.5;
        const REACH: i32 = 9;
        const HIGH: f32 = 9.0;
        /// Nearer than this a drop would be a bar across the picture.
        const NEAR: f32 = 1.0;
        for (much, most, speed, layer) in [
            (air.rain, 3.0, 11.0, Layer::Rain),
            (air.snow, 4.0, 1.3, Layer::Snow),
        ] {
            let share = much * most;
            if share <= 0.0 {
                continue;
            }
            let here = [eye[0], eye[2]].map(|v| (v / SIDE).floor() as i32);
            for n in 0..most as u32 {
                for dz in -REACH..=REACH {
                    for dx in -REACH..=REACH {
                        let (cx, cz) = (here[0] + dx, here[1] + dz);
                        let dice = name(cx, cz, n);
                        let part = |k: u32| ((dice >> (8 * k)) & 255) as f32 / 255.0;
                        if n as f32 + part(3) >= share {
                            continue;
                        }
                        let fallen = seconds * speed * f64::from(0.85 + 0.3 * part(2))
                            + f64::from(part(1) * HIGH * 7.0);
                        let y = HIGH - fallen.rem_euclid(f64::from(HIGH)) as f32;
                        let mut at = [(cx as f32 + part(0)) * SIDE, (cz as f32 + part(1)) * SIDE];
                        if layer == Layer::Snow {
                            // Flakes sway on their way down.
                            at[0] += (y * 1.7 + part(0) * 6.0).sin() * 0.35;
                        }
                        let far = (at[0] - eye[0]).hypot(at[1] - eye[2]);
                        if !(NEAR..SIDE * REACH as f32).contains(&far) {
                            continue;
                        }
                        // As wide as a pixel, or a drop would come and go between two of them.
                        let pixel = far * 0.0066;
                        let (wide, high) = if layer == Layer::Snow {
                            (pixel.max(0.035) * 1.2, pixel.max(0.035) * 1.2)
                        } else {
                            (pixel, 0.55)
                        };
                        self.hang(at, y, [wide, high], layer);
                    }
                }
            }
        }
    }
}

/// Chance from a square of the ground and a number.
fn name(x: i32, z: i32, n: u32) -> u32 {
    let h = (x.wrapping_mul(374_761_393) as u32)
        .wrapping_add(z.wrapping_mul(668_265_263) as u32)
        .wrapping_add(n.wrapping_mul(2_246_822_519));
    let h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    let h = (h ^ (h >> 16)).wrapping_mul(2_246_822_519);
    h ^ (h >> 14)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn weather(sort: Sort) -> Weather {
        Weather {
            sort,
            degrees: 10.0,
            humidity: 50.0,
            wet: 0.0,
            fog: sort == Sort::Fog,
        }
    }

    #[test]
    fn the_weather_turns_without_a_jump() {
        let turns = |day: f64| {
            weather(if day < 100.5 {
                Sort::Clear
            } else {
                Sort::Storm
            })
        };
        let at = |minute: u32| Air::over(100.4 + f64::from(minute) / 14400.0, turns);
        for m in 0..2000 {
            let (a, b) = (at(m), at(m + 1));
            assert!((a.far - b.far).abs() < 0.02, "a tenth of minute {m}");
            assert!((a.rain - b.rain).abs() < 0.02);
        }
        assert_eq!((at(0).rain, at(2000).rain), (0.0, 1.0));
    }

    #[test]
    fn it_rains_only_when_it_rains() {
        let drops = |sort| {
            let mut mesh = Mesh::default();
            mesh.falling(&Air::of(sort, false), [10.0, 1.7, -4.0], 3.0);
            mesh.triangles()
        };
        assert_eq!(
            drops(Sort::Clear) + drops(Sort::Cloudy) + drops(Sort::Fog),
            0
        );
        assert!(drops(Sort::Rain) > 300 && drops(Sort::Storm) > drops(Sort::Rain));
        assert!(drops(Sort::Snow) > 300 && drops(Sort::Snow) < 3000);
    }
}
