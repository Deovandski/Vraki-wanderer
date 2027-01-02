//! What makes the picture finer for whoever asks for it, all of it off until then: shadows, darker corners, moving water,
//! light around lamps and a glow. Only the painter with a graphics card does them, in `extras.rs` of the web crate. This is
//! the part of the work that knows no card.

use crate::{Camera, Light, Patch, Scene, Square, Vista};
use land::{GRID, PIECE};

/// Which extras the picture has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Extras {
    /// Whatever stands in the sun or the moon throws a shadow.
    pub shadows: bool,
    /// Corners and the ground at the foot of a wall get less light.
    pub corners: bool,
    /// Water moves, and the sky is in it.
    pub water: bool,
    /// Lamps light the street around them.
    pub lamps: bool,
    /// What shines has a glow around it.
    pub glow: bool,
    /// Shadows and the light of lamps are finer, and there are some far away too.
    pub farther: bool,
}

impl Extras {
    /// From one bit each, in the order of the fields. The page has the same order in `src/scripts/walk/levels.ts`. The last
    /// of them is nothing without the shadows or the lamps.
    pub fn of(bits: u32) -> Extras {
        let on = |n: u32| bits >> n & 1 == 1;
        Extras {
            shadows: on(0),
            corners: on(1),
            water: on(2),
            lamps: on(3),
            glow: on(4),
            farther: on(5) && (on(0) || on(3)),
        }
    }

    /// Does the picture need more work once all of it is painted?
    pub fn afterwards(&self) -> bool {
        self.corners || self.glow
    }
}

/// Where the light comes from that throws shadows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Casting {
    /// The way to it, one long: east, up and south.
    pub toward: [f32; 3],
    /// To the right for whoever looks from there, level with the ground.
    pub right: [f32; 3],
    /// And up for them.
    pub up: [f32; 3],
    /// How dark the shadows are: 0 for none, 1 for black.
    pub strength: f32,
}

/// How dark a shadow is in the sun, and under a full moon.
const SUN_TAKES: f32 = 0.5;
const MOON_TAKES: f32 = 0.42;
/// Shadows turn with the sun in steps of this, in radians, or their edges would crawl all day.
const TURNS: f32 = 0.004;

impl Light {
    /// What throws shadows now: the sun by day and the moon by night. Nothing under a shut sky, or inside a mountain.
    pub fn casts(&self) -> Option<Casting> {
        // Low light is weak, and its shadows would be longer than the town.
        let high = |way: [f32; 3]| ((way[1] - 0.05) / 0.12).clamp(0.0, 1.0);
        let sun = SUN_TAKES * high(self.sun_at) * (1.0 - self.night);
        let moon = MOON_TAKES * high(self.moon_at) * (self.halo / 0.35);
        let (way, strength) = if sun >= moon {
            (self.sun_at, sun)
        } else {
            (self.moon_at, moon)
        };
        let gaps = 1.0 - ((self.covers - 0.35) / 0.4).clamp(0.0, 1.0);
        let strength = strength * gaps;
        if strength < 0.02 {
            return None;
        }
        let step = |v: f32| (v / TURNS).round() * TURNS;
        let (turn, rise) = (step(way[0].atan2(way[2])), step(way[1].asin()));
        let ((s, c), (up, flat)) = (turn.sin_cos(), rise.sin_cos());
        Some(Casting {
            toward: [s * flat, up, c * flat],
            right: [c, 0.0, -s],
            up: [-s * up, flat, -c * up],
            strength,
        })
    }
}

/// A lamp that lights the street: where it is, seen from the eye, and how much of its light it gives.
pub type Lit = [f32; 4];

/// How far the light of a lamp reaches, in metres.
pub const LAMP_REACHES: f32 = 9.0;
/// The most lamps that light a picture, the nearest ones: usually, and with [`Extras::farther`].
pub const LAMPS: [usize; 2] = [16, 48];
/// From how far away one sees the light around a lamp, in metres.
const LAMPS_FROM: [f32; 2] = [90.0, 260.0];

impl Scene {
    /// The lamps that light what the eye sees. The last ones of them fade out, so that none goes on all of a sudden.
    pub fn lamps(&self, camera: &Camera, farther: bool) -> Vec<Lit> {
        let (most, from) = (
            LAMPS[usize::from(farther)],
            LAMPS_FROM[usize::from(farther)],
        );
        let [x, y, z] = camera.eye;
        let mut near: Vec<(f32, [f32; 3])> = (self.glowing.iter())
            .map(|at| ((at[0] - x).hypot(at[2] - z), *at))
            .filter(|(away, at)| *away < from && camera.sees(at[0], at[2], LAMP_REACHES))
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let end = near.get(most).map_or(from, |n| n.0);
        near.truncate(most);
        near.iter()
            .map(|(away, at)| {
                let gives = ((end - away) / 10.0).clamp(0.0, 1.0);
                [at[0] - x, at[1] - y, at[2] - z, gives]
            })
            .collect()
    }

    /// The squares whose things could throw a shadow on a spot this near `at`, whether the eye sees them or not.
    pub fn casters(&self, at: [f32; 2], reach: f32) -> Vec<Square> {
        self.around_a_spot(at, reach)
    }
}

impl Vista<'_> {
    /// The pieces of the land whose trees could throw a shadow on a spot this near `at`.
    pub fn near(&self, at: [f32; 2], reach: f32) -> Vec<Patch> {
        const HALF: f32 = PIECE as f32 / 2.0;
        (self.around.pieces())
            .map(|p| {
                let own = self.seat.own(p.corner());
                Patch {
                    key: p.key,
                    step: GRID as u8,
                    at: [own[0] as f32, -self.seat.level as f32, own[1] as f32],
                }
            })
            .filter(|p| {
                let away = (p.at[0] + HALF - at[0]).hypot(p.at[2] + HALF - at[1]);
                away < reach + HALF * 1.5
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }

    fn noon() -> Light {
        Light {
            sun_at: [0.0, 0.8, 0.6],
            covers: 0.1,
            ..Light::cave()
        }
    }

    #[test]
    fn every_bit_is_one_extra() {
        assert_eq!(Extras::of(0), Extras::default());
        let all = [1, 2, 4, 8, 16].map(Extras::of);
        assert!(all[0].shadows && all[1].corners && all[2].water && all[3].lamps && all[4].glow);
        assert_eq!(
            all.map(|e| e.afterwards()),
            [false, true, false, false, true]
        );
        assert!(Extras::of(33).farther && Extras::of(40).farther);
        assert_eq!(Extras::of(32), Extras::default());
    }

    #[test]
    fn the_sun_throws_shadows_and_a_cave_has_none() {
        let sun = noon().casts().expect("shadows at noon");
        assert!(dot(sun.toward, [0.0, 0.8, 0.6]) > 0.9999);
        for (a, b) in [
            (sun.toward, sun.right),
            (sun.toward, sun.up),
            (sun.right, sun.up),
        ] {
            assert!(dot(a, b).abs() < 1e-5 && (dot(a, a) - 1.0).abs() < 1e-5);
        }
        assert!(sun.up[1] > 0.0);
        assert_eq!(Light::cave().casts(), None);
        assert_eq!(Light::indoors().casts(), None);
    }

    #[test]
    fn clouds_and_the_evening_take_the_shadows_away() {
        let shut = Light {
            covers: 0.9,
            ..noon()
        };
        assert_eq!(shut.casts(), None);
        let low = Light {
            sun_at: [1.0, 0.04, 0.0],
            ..noon()
        };
        assert_eq!(low.casts(), None);
    }

    #[test]
    fn the_moon_takes_over_at_night() {
        let moon = Light {
            sun_at: [0.0, -0.8, 0.6],
            moon_at: [0.6, 0.8, 0.0],
            night: 1.0,
            halo: 0.35,
            ..noon()
        };
        let moon = moon.casts().expect("shadows in the moonlight");
        assert!(moon.toward[0] > 0.59 && moon.strength <= MOON_TAKES);
    }
}
