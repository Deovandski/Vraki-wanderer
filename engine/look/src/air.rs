//! What the weather does to a picture: the clouds, how far one sees, and what falls.

use crate::Layer;
use crate::mesh::Mesh;
use crate::palette::rgb;
use atlas::{HUNKS, Sort, Weather, Wind};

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
    /// Which way the wind goes down in the streets: to the east and to the south, in metres a second.
    pub wind: [f32; 2],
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
        wind: [0.0; 2],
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
            wind: [0.0; 2],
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

    /// The same air in a wind. The Atlas's wind is the one over the land. Between the houses less is left of it, and how
    /// much is this engine's own.
    pub fn blown(self, wind: Wind) -> Air {
        const LEFT: f64 = 0.6;
        const KMH: f64 = 3.6;
        Air {
            wind: [wind.east, wind.south].map(|v| (v / KMH * LEFT) as f32),
            ..self
        }
    }

    /// The air at a moment: the weather of its half timehunk, which goes over into the next one's during its last quarter.
    /// `weather` tells the weather and the wind of any day.
    pub fn over(day: f64, weather: impl Fn(f64) -> (Weather, Wind)) -> Air {
        const TURNS: f64 = 0.75;
        let of = |(w, wind): (Weather, Wind)| Air::of(w.sort, w.fog).blown(wind);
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
            wind: [0, 1].map(|i| by(self.wind[i], next.wind[i])),
        }
    }

    /// Whether it is wet enough for what shines in the rain.
    pub fn wet(&self) -> bool {
        self.rain > 0.2
    }
}

impl Mesh {
    /// The rain and the snow around somebody's eyes. Every drop has a name, its square of a floor around the eyes and its
    /// number there, and falls by the seconds gone by, so nothing is kept from one picture to the next. The wind takes it
    /// along. What leaves the floor on one side comes back on the other, further away than one sees drops.
    pub fn falling(&mut self, air: &Air, eye: [f32; 3], seconds: f64) {
        /// The side of a square, how many squares one sees each way, and how high it falls from.
        const SIDE: f32 = 1.5;
        const REACH: i32 = 9;
        const HIGH: f32 = 9.0;
        const FAR: f32 = SIDE * REACH as f32;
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
            for n in 0..most as u32 {
                for square in 0..(4 * REACH * REACH) {
                    let (cx, cz) = (square % (2 * REACH), square / (2 * REACH));
                    let dice = name(cx, cz, n);
                    let part = |k: u32| ((dice >> (8 * k)) & 255) as f32 / 255.0;
                    if n as f32 + part(3) >= share {
                        continue;
                    }
                    let falls = speed * (0.85 + 0.3 * part(2));
                    let fallen = (seconds * f64::from(falls) + f64::from(part(1) * HIGH * 7.0))
                        .rem_euclid(f64::from(HIGH)) as f32;
                    // Somebody on a tower has it around them too.
                    let y = HIGH - fallen + (eye[1] - 2.5).max(0.0);
                    // How far the wind takes it for every metre that it falls.
                    let slant = air.wind.map(|w| w / falls);
                    let mut from = [(cx as f32 + part(0)) * SIDE, (cz as f32 + part(1)) * SIDE];
                    if layer == Layer::Snow {
                        // Flakes sway on their way down.
                        from[0] += (y * 1.7 + part(0) * 6.0).sin() * 0.35;
                    }
                    let at = [0, 1].map(|i| {
                        let eye = eye[2 * i];
                        eye + (from[i] + slant[i] * fallen - eye + FAR).rem_euclid(2.0 * FAR) - FAR
                    });
                    let far = (at[0] - eye[0]).hypot(at[1] - eye[2]);
                    if !(NEAR..FAR).contains(&far) {
                        continue;
                    }
                    // As wide as a pixel, or a drop would come and go between two of them.
                    let pixel = far * 0.0066;
                    if layer == Layer::Snow {
                        let flake = pixel.max(0.035) * 1.2;
                        self.hang(at, y, [flake, flake], layer);
                    } else {
                        self.streak(at, y, [pixel, 0.55], slant, layer);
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
            let late = day >= 100.5;
            let wind = Wind {
                east: if late { -40.0 } else { 0.0 },
                south: 0.0,
            };
            (weather(if late { Sort::Storm } else { Sort::Clear }), wind)
        };
        let at = |minute: u32| Air::over(100.4 + f64::from(minute) / 14400.0, turns);
        for m in 0..2000 {
            let (a, b) = (at(m), at(m + 1));
            assert!((a.far - b.far).abs() < 0.02, "a tenth of minute {m}");
            assert!((a.rain - b.rain).abs() < 0.02);
            assert!((a.wind[0] - b.wind[0]).abs() < 0.15);
        }
        assert_eq!((at(0).rain, at(2000).rain), (0.0, 1.0));
        assert!(at(0).wind[0] == 0.0 && at(2000).wind[0] < -5.0);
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

    /// The middle of the foot of every drop or flake, and the middle of its head.
    fn drops(air: &Air, seconds: f64) -> Vec<[[f32; 3]; 2]> {
        let mut mesh = Mesh::default();
        mesh.falling(air, [300.0, 1.7, -400.0], seconds);
        mesh.corners.chunks(6).map(|c| [c[0].at, c[2].at]).collect()
    }

    #[test]
    fn the_wind_slants_the_rain_and_carries_the_snow() {
        let wind = Wind {
            east: -30.0,
            south: 12.0,
        };
        let rain = Air::of(Sort::Storm, false).blown(wind);
        for [foot, head] in drops(&rain, 5.0) {
            // Its head is where it came from: to the east and to the north.
            assert!(head[1] > foot[1] && head[0] > foot[0] && head[2] < foot[2]);
        }
        let still = Air::of(Sort::Storm, false);
        assert!(drops(&still, 5.0).iter().all(|[f, h]| f[0] == h[0]));
        // As many fall in a wind as without one, all around the eyes.
        let count = |air: &Air| drops(air, 5.0).len() as f32;
        assert!((count(&rain) / count(&still) - 1.0).abs() < 0.1);
        let snow = Air::of(Sort::Snow, false).blown(wind);
        let west = drops(&snow, 5.0)
            .iter()
            .filter(|[f, _]| f[0] < 300.0)
            .count() as f32;
        assert!((0.4..0.6).contains(&(west / count(&snow))));
        // In a twentieth of a second nearly every flake is a little further west.
        let (a, b) = (drops(&snow, 5.0), drops(&snow, 5.05));
        let gone = |f: &[f32; 3]| {
            b.iter()
                .any(|[g, _]| (-0.4..-0.15).contains(&(g[0] - f[0])))
        };
        let went = a.iter().filter(|[f, _]| gone(f)).count();
        assert!(went as f32 > 0.9 * a.len() as f32);
    }
}
