//! The light of an hour of the day.

use crate::palette::rgb;

/// What the sky and the sun do to every colour.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Light {
    /// The sky overhead.
    pub sky: [f32; 3],
    /// The sky at the horizon, which is also what far things fade into.
    pub haze: [f32; 3],
    /// What every colour is multiplied by.
    pub sun: [f32; 3],
    /// How brightly windows and lamps shine: 0 by day, 1 at night.
    pub lamps: f32,
}

/// The hours that have a light of their own; the ones between are mixed.
const HOURS: [(f32, u32, u32, u32, f32); 9] = [
    (0.0, 0x0b1026, 0x1c2745, 0x4a5a8c, 1.0),
    (5.0, 0x141c3c, 0x3a3f66, 0x5a6696, 1.0),
    (6.5, 0x4a77b8, 0xf2b48a, 0xe8c4a8, 0.4),
    (8.0, 0x3f9fdc, 0xbfe3f2, 0xfff8ee, 0.0),
    (17.0, 0x3f9fdc, 0xbfe3f2, 0xffffff, 0.0),
    (18.5, 0x3a6fb4, 0xf6b478, 0xffd2a0, 0.2),
    (19.5, 0x2a3a78, 0xc87a78, 0xb08a98, 0.8),
    (21.0, 0x0e1530, 0x26315a, 0x54649a, 1.0),
    (24.0, 0x0b1026, 0x1c2745, 0x4a5a8c, 1.0),
];

impl Light {
    /// The light at an hour, 0 to 24.
    pub fn at(hour: f32) -> Light {
        let hour = hour.rem_euclid(24.0);
        let n = HOURS
            .iter()
            .rposition(|h| h.0 <= hour)
            .unwrap_or(0)
            .min(HOURS.len() - 2);
        let (a, b) = (HOURS[n], HOURS[n + 1]);
        let t = (hour - a.0) / (b.0 - a.0);
        let mix = |a: u32, b: u32| {
            let (a, b) = (rgb(a), rgb(b));
            [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
        };
        Light {
            sky: mix(a.1, b.1),
            haze: mix(a.2, b.2),
            sun: mix(a.3, b.3),
            lamps: a.4 + (b.4 - a.4) * t,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noon_is_bright_and_midnight_is_lit_by_lamps() {
        assert_eq!(Light::at(12.0).lamps, 0.0);
        assert!(Light::at(12.0).sun[0] > 0.99);
        assert_eq!(Light::at(0.0).lamps, 1.0);
        assert_eq!(Light::at(24.0), Light::at(0.0));
    }

    #[test]
    fn no_hour_jumps() {
        for m in 0..24 * 60 {
            let (a, b) = (Light::at(m as f32 / 60.0), Light::at((m + 1) as f32 / 60.0));
            assert!((a.haze[0] - b.haze[0]).abs() < 0.02, "minute {m}");
        }
    }
}
