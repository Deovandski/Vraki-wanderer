//! The light of a moment, from where the sun and the moon stand.

use crate::palette::rgb;
use crate::{Air, Camera, Quality};
use atlas::{Heavens, Seen, Sky};

type Rgb = [f32; 3];

/// What the sky, the sun and the moon do to every colour.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Light {
    /// The sky overhead.
    pub sky: Rgb,
    /// The sky at the horizon, which is also what far things fade into.
    pub haze: Rgb,
    /// What every colour is multiplied by.
    pub sun: Rgb,
    /// Whether windows and lamps are lit: 1 when they are, and 0 by day.
    pub lamps: f32,
    /// Which way the sun is: east, up and south, one long.
    pub sun_at: [f32; 3],
    /// Which way the moon is.
    pub moon_at: [f32; 3],
    /// The moon's colour.
    pub moon: Rgb,
    /// How much of the night there is, 0 to 1. The moon is pale by day.
    pub night: f32,
    /// How strongly the moon lights the sky around it.
    pub halo: f32,
    /// The colour of the clouds in this light.
    pub cloud: Rgb,
    /// How much of the sky they cover, 0 to 1.
    pub covers: f32,
    /// How far they have drifted.
    pub drift: [f32; 2],
    /// Whether what shines in the rain does so: 1 or 0.
    pub wet: f32,
}

/// The light on both sides of a door. While it stands open, one sees both.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lights {
    /// The light in the street, or in the mountain that a town lies in.
    pub street: Light,
    /// The light in the rooms of its houses.
    pub rooms: Light,
}

/// How large the sun and the moon look, as the sine of half their width. Larger than ours, because the picture has only
/// 200 lines.
pub const MOON_SIZE: f32 = 0.055;
/// The same for the sun.
pub const SUN_SIZE: f32 = 0.05;

impl Light {
    /// The light under these heavens and through this air. `day_of` is the day, which moves the clouds.
    pub fn of(sky: &Sky, h: &Heavens, air: &Air, day_of: f64) -> Light {
        // The two steps of the Atlas's src/atlas/sun.ts: how much night there is, and how much of a sunrise.
        let sun = h.sun.height as f32;
        let night = ease((4.0 - sun) / 14.0);
        let glow = ease(1.0 - (sun + 1.0).abs() / 9.0);
        let moonlight = h.lit as f32 * ((h.moon.height as f32 + 4.0) / 30.0).clamp(0.0, 1.0);
        // The night sky has the moon's own colour (the World Lore, and Deovandski, 2026-12-27). A moonless night is a
        // dark green, and a full moon a brighter one.
        let green = |dark: f32, bright: f32| sky.moon.map(|c| c * by(dark, bright, moonlight));
        let day = |colour: Rgb, much: f32| mix(colour, sky.glow, glow * much);
        // What lies in the moonlight keeps some of its own colour, or one couldn't tell a red roof from a blue one.
        let moonlit = mix([1.0; 3], sky.moon, 0.62).map(|c| c * by(0.3, 0.62, moonlight));
        let above = mix(day(rgb(0x3f9fdc), 0.2), green(0.09, 0.26), night);
        let haze = mix(day(rgb(0xbfe3f2), 0.8), green(0.17, 0.44), night);
        let sun = mix(mix([1.0; 3], [1.0, 0.82, 0.64], glow), moonlit, night);
        // Clouds take the light of the moment. Where they leave no gaps, the sky and the haze are theirs.
        let cloud = [0, 1, 2].map(|i| air.cloud[i] * sun[i] * by(1.0, 0.8, night));
        let shut = ease((air.covers - 0.55) / 0.4);
        // They drift to the north west, as the Atlas's fronts do. The count starts anew every few months.
        let drift = (day_of * 24.0 * 1.2).rem_euclid(4096.0) as f32;
        Light {
            sky: mix(above, cloud, shut),
            haze: mix(haze, cloud, shut),
            sun: sun.map(|c| c * air.light),
            lamps: if night > 0.3 || air.light < 0.7 {
                1.0
            } else {
                0.0
            },
            sun_at: way(h.sun),
            moon_at: way(h.moon),
            moon: sky.moon,
            night,
            halo: 0.35 * moonlight * night,
            cloud,
            covers: air.covers,
            drift: [drift; 2],
            wet: if air.wet() { 1.0 } else { 0.0 },
        }
    }

    /// The light in a room: that of its fost lamps, which is white.
    pub fn indoors() -> Light {
        Light {
            sun: [0.96, 0.98, 1.0],
            ..Light::cave()
        }
    }

    /// The light in this town, and in its rooms.
    pub fn with_rooms(self) -> Lights {
        Lights {
            street: self,
            rooms: Light::indoors(),
        }
    }

    /// The light inside a mountain: torches, and nothing of the sky. It is the same at every hour and in every weather.
    pub fn cave() -> Light {
        let dark = rgb(0x2a1f1c);
        Light {
            sky: dark,
            haze: dark,
            sun: [0.92, 0.8, 0.66],
            lamps: 1.0,
            sun_at: [0.0, -1.0, 0.0],
            moon_at: [0.0, -1.0, 0.0],
            moon: dark,
            night: 0.0,
            halo: 0.0,
            cloud: dark,
            covers: 0.0,
            drift: [0.0; 2],
            wet: 0.0,
        }
    }

    /// The colour of the sky in one direction, `up` half pictures above the horizon. `ground.frag` in the web crate does
    /// the same: change both.
    pub fn sky_at(&self, up: f32, way: [f32; 3]) -> Rgb {
        // In twelve bands, as a sky with few colours was.
        let t = ((up * 1.1).clamp(0.0, 1.0).sqrt() * 12.0).floor() / 12.0;
        let mut c = mix(self.haze, self.sky, t);
        let long = dot(way, way).sqrt();
        let way = way.map(|v| v / long);
        let near = 1.0 - dot(way, self.moon_at);
        if near < 0.12 {
            let ring = ((1.0 - near / 0.12) * 5.0).ceil() / 5.0;
            c = mix(c, self.moon, ring * ring * self.halo);
        }
        if disc(way, self.sun_at, SUN_SIZE).is_some() {
            c = mix(rgb(0xfff6c8), self.haze, self.night);
        }
        if let Some(face) = disc(way, self.moon_at, MOON_SIZE) {
            // The part of the ball that the sun shines on, and a few dark seas.
            let lit = dot(face, self.sun_at) > 0.0;
            let sea = (face[0] * 7.0).sin() + (face[1] * 9.0 + 1.0).sin() + (face[2] * 8.0).sin();
            let bright = if !lit {
                0.12
            } else if sea > 1.1 {
                0.78
            } else {
                1.0
            };
            c = mix(c, self.moon, bright * (0.4 + 0.6 * self.night));
        }
        self.clouds(c, way)
    }

    /// The clouds over a colour of the sky. `ground.frag` does the same: change both.
    fn clouds(&self, c: Rgb, way: [f32; 3]) -> Rgb {
        if self.covers <= 0.0 || way[1] <= 0.0 {
            return c;
        }
        // The spot of a flat roof of clouds that one looks at, in coarse pixels.
        let far = 2.2 / (way[1] + 0.12);
        let p = [way[0] * far + self.drift[0], way[2] * far + self.drift[1]]
            .map(|v| (v * 6.0).floor() / 6.0);
        let thick = 0.65 * lumps(p) + 0.35 * lumps(p.map(|v| v * 2.7));
        let edge = by(0.2, 0.85, self.covers);
        if thick >= edge {
            return c;
        }
        let dark = if thick < edge - 0.12 { 0.93 } else { 1.0 };
        let near = (way[1] * 24.0).ceil().min(4.0) / 4.0;
        mix(c, self.cloud.map(|v| v * dark), 0.92 * near)
    }
}

/// Smooth chance between the corners of a grid, 0 to 1.
fn lumps(p: [f32; 2]) -> f32 {
    let at = p.map(f32::floor);
    let [a, b] = [p[0] - at[0], p[1] - at[1]].map(ease);
    let corner = |i: i32, j: i32| (chance(at[0] as i32 + i, at[1] as i32 + j) & 255) as f32 / 255.0;
    by(
        by(corner(0, 0), corner(1, 0), a),
        by(corner(0, 1), corner(1, 1), a),
        b,
    )
}

/// Chance from a spot of the ground or the sky. The shader has the same one.
pub fn chance(x: i32, y: i32) -> u32 {
    let h = x
        .wrapping_mul(374_761_393)
        .wrapping_add(y.wrapping_mul(668_265_263)) as u32;
    let h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^ (h >> 16)
}

/// Cobblestones: which of a street's three tones a spot has, in eighths of a metre. 0 is a stone, 1 the joint between two
/// and 2 a lighter stone. `ground.frag` in the web crate does the same: change both.
pub fn cobble(x: i32, y: i32) -> usize {
    const WIDE: i32 = 7;
    let at = [x.div_euclid(WIDE), y.div_euclid(WIDE)];
    let (mut first, mut second, mut stone) = (9999, 9999, 0);
    // From the spot to the middles of the two nearest stones.
    let (mut one, mut other) = ([0; 2], [0; 2]);
    for j in -1..=1 {
        for i in -1..=1 {
            let of = [at[0] + i, at[1] + j];
            let h = chance(of[0], of[1]);
            let off = [
                x - of[0] * WIDE - (h % 7) as i32,
                y - of[1] * WIDE - ((h >> 8) % 7) as i32,
            ];
            let far = off[0] * off[0] + off[1] * off[1];
            if far < first {
                (second, first, stone) = (first, far, h);
                (other, one) = (one, off);
            } else if far < second {
                (second, other) = (far, off);
            }
        }
    }
    let between = [one[0] - other[0], one[1] - other[1]];
    if (second - first).pow(2) <= between[0].pow(2) + between[1].pow(2) {
        1
    } else if (stone >> 19) & 3 == 0 {
        2
    } else {
        0
    }
}

/// How a painter takes the mean of the ground's pattern, where one pixel covers many metres of it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spread {
    /// How many spots it looks at, one behind the other.
    pub taps: u8,
    /// How far it is from the nearest edge of the pixel to the farthest, in metres.
    pub long: f32,
    /// How much of every tone's share one sees, and not of the spots.
    pub even: f32,
}

impl Spread {
    /// How much of a meadow or a sandy road has each of its three tones.
    pub const BLADES: [f32; 3] = [215.0 / 256.0, 22.0 / 256.0, 19.0 / 256.0];
    /// How much of a paved street has each of its three tones.
    pub const COBBLES: [f32; 3] = [0.5475, 0.273, 0.1795];

    /// Of a line of the picture that shows the ground so many metres away, `over` metres under one's eyes. `ground.frag`
    /// in the web crate does the same: change both.
    pub fn of(deep: f32, over: f32, quality: &Quality) -> Spread {
        let wide = deep * Camera::HALF * 2.0 / quality.lines as f32;
        Spread::over(wide * deep / over.max(0.1), wide, quality)
    }

    /// Of a pixel that covers so many metres of ground one way, and so many across.
    pub fn over(long: f32, wide: f32, quality: &Quality) -> Spread {
        Spread {
            taps: (long / 0.15).ceil().clamp(1.0, quality.taps.into()) as u8,
            long,
            even: ((long - 1.0) / 1.5)
                .max((wide - 0.25) / 0.5)
                .clamp(0.0, 1.0),
        }
    }
}

/// Where on a ball's near side one looks, if one looks at it: the way its ground faces there.
fn disc(way: [f32; 3], at: [f32; 3], size: f32) -> Option<[f32; 3]> {
    let c = dot(way, at);
    if c <= 0.0 {
        return None;
    }
    let off = [0, 1, 2].map(|i| (way[i] - at[i] * c) / size);
    let far = dot(off, off);
    (far < 1.0).then(|| [0, 1, 2].map(|i| off[i] - at[i] * (1.0 - far).sqrt()))
}

fn way(s: Seen) -> [f32; 3] {
    let (h, a) = (s.height.to_radians(), s.side.to_radians());
    [h.cos() * a.sin(), h.sin(), -h.cos() * a.cos()].map(|v| v as f32)
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn by(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [0, 1, 2].map(|i| by(a[i], b[i], t))
}

fn ease(n: f32) -> f32 {
    let c = n.clamp(0.0, 1.0);
    c * c * (3.0 - 2.0 * c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cobblestones_are_mostly_stone() {
        let mut found = [0; 3];
        for x in -100..100 {
            for y in -100..100 {
                found[cobble(x, y)] += 1;
            }
        }
        // Of 40,000: stones, a third of them for the joints at most, and a few that are lighter.
        assert!((8_000..16_000).contains(&found[1]), "{found:?}");
        assert!((4_000..12_000).contains(&found[2]), "{found:?}");
    }

    fn sky() -> Sky {
        let read = |f: &str| {
            let path = format!("{}/../../atlas/{f}", env!("CARGO_MANIFEST_DIR"));
            std::fs::read_to_string(path).unwrap()
        };
        let world = atlas::WorldMap::read("map", &read("world/world-map.json")).unwrap();
        Sky::read("sky", &read("daylight/daylight.json"), &world).unwrap()
    }
    const SANBI: [f64; 2] = [2440.0, 980.0];

    #[test]
    fn noon_is_bright_and_midnight_has_the_colour_of_the_moon() {
        let sky = sky();
        let noon = Light::of(
            &sky,
            &sky.over(sky.full_moon + 0.5, SANBI),
            &Air::CLEAR,
            0.5,
        );
        assert_eq!((noon.lamps, noon.sun), (0.0, [1.0; 3]));
        for day in [0.0, 15.0] {
            let l = Light::of(
                &sky,
                &sky.over(sky.full_moon + day, SANBI),
                &Air::CLEAR,
                day,
            );
            assert_eq!(l.lamps, 1.0);
            for c in [l.sky, l.haze] {
                assert!(c[1] > 1.9 * c[2] && c[1] > 2.3 * c[0], "a green sky: {c:?}");
            }
        }
    }

    #[test]
    fn no_minute_jumps() {
        let sky = sky();
        let at = |m: u32| {
            let day = sky.full_moon + f64::from(m) / 1440.0;
            Light::of(&sky, &sky.over(day, SANBI), &Air::CLEAR, day)
        };
        for m in 0..1440 {
            let (a, b) = (at(m), at(m + 1));
            assert!((a.haze[0] - b.haze[0]).abs() < 0.03, "minute {m}");
        }
    }

    #[test]
    fn clouds_cover_as_much_of_the_sky_as_the_weather_says() {
        let sky = sky();
        let h = sky.over(sky.full_moon + 0.5, SANBI);
        let share = |sort| {
            let l = Light::of(&sky, &h, &Air::of(sort, false), 12.3);
            let looks = (0..2000).map(|n| {
                let turn = n as f32 * 0.618_034 * std::f32::consts::TAU;
                let up: f32 = 0.2 + 0.7 * (n as f32 / 2000.0);
                let flat = (1.0 - up * up).sqrt();
                [flat * turn.sin(), up, flat * turn.cos()]
            });
            let bare = [0.3, 0.2, 0.1];
            looks.filter(|w| l.clouds(bare, *w) != bare).count() as f32 / 2000.0
        };
        assert!(share(atlas::Sort::Clear) < 0.12);
        assert!((0.35..0.75).contains(&share(atlas::Sort::Cloudy)));
        assert!(share(atlas::Sort::Storm) > 0.95);
    }

    #[test]
    fn a_paved_street_has_these_shares_of_its_tones() {
        let mut n = [0u32; 3];
        for (x, y) in (0..700).flat_map(|x| (0..700).map(move |y| (x, y))) {
            n[cobble(x, y)] += 1;
        }
        for (n, share) in n.into_iter().zip(Spread::COBBLES) {
            let n = n as f32 / 490_000.0;
            assert!((n - share).abs() < 0.01, "{n} and not {share}");
        }
    }
}
