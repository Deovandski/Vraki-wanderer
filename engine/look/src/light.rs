//! The light of a moment, from where the sun and the moon stand.

use crate::palette::rgb;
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
}

/// How large the sun and the moon look, as the sine of half their width. Larger than ours, because the picture has only
/// 200 lines.
pub const MOON_SIZE: f32 = 0.055;
/// The same for the sun.
pub const SUN_SIZE: f32 = 0.05;

impl Light {
    /// The light under these heavens.
    pub fn of(sky: &Sky, h: &Heavens) -> Light {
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
        Light {
            sky: mix(day(rgb(0x3f9fdc), 0.2), green(0.09, 0.26), night),
            haze: mix(day(rgb(0xbfe3f2), 0.8), green(0.17, 0.44), night),
            sun: mix(mix([1.0; 3], [1.0, 0.82, 0.64], glow), moonlit, night),
            lamps: if night > 0.3 { 1.0 } else { 0.0 },
            sun_at: way(h.sun),
            moon_at: way(h.moon),
            moon: sky.moon,
            night,
            halo: 0.35 * moonlight * night,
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
        c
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
        let noon = Light::of(&sky, &sky.over(sky.full_moon + 0.5, SANBI));
        assert_eq!((noon.lamps, noon.sun), (0.0, [1.0; 3]));
        for day in [0.0, 15.0] {
            let l = Light::of(&sky, &sky.over(sky.full_moon + day, SANBI));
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
            Light::of(&sky, &sky.over(day, SANBI))
        };
        for m in 0..1440 {
            let (a, b) = (at(m), at(m + 1));
            assert!((a.haze[0] - b.haze[0]).abs() < 0.03, "minute {m}");
        }
    }
}
