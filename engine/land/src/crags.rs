//! The ridges and gullies of a rugged mountain.
//!
//! Rain runs down a slope in gullies, and between two of them a ridge is left. So the shape goes by which way the ground
//! falls: each size of gully runs down the slope that the larger ones have made, and they branch. Everything comes from
//! the spot alone, as all of the land does.

use crate::Spot;
use std::f64::consts::PI;

/// How far apart the gullies of each size are in metres, and how much of the whole depth each has.
const SIZES: [(f64, f64); 3] = [(250.0, 0.62), (118.0, 0.27), (56.0, 0.11)];
/// How much the ground has to rise in one metre for gullies as deep as they get. On level ground there are none.
const FULL: f64 = 0.22;
/// How much it rises in one metre at most. Anything steeper than 1.3 is bare rock, which nobody climbs, and brown.
const MOST: f64 = 0.95;
/// How much steeper than the mountain itself the sides of its larger gullies count for the smaller ones.
const BRANCH: f64 = 0.8;

/// How blunt the edge of a ridge is: with nothing it would be a blade.
const BLUNT: f64 = 0.04;

/// The sine and the cosine of so many turns, near enough for a hill and in a fraction of the time.
fn wave(turns: f64) -> [f64; 2] {
    let bow = |t: f64| {
        let t = t - t.round();
        let rough = 8.0 * t - 16.0 * t * t.abs();
        rough * (0.775 + 0.225 * rough.abs())
    };
    [bow(turns), bow(turns + 0.25)]
}

/// How high a spot is between the bottoms of the gullies, -1, and the ridges, 1. `rise` is how much the ground rises
/// there to the east and to the south in one metre, `deep` how many metres there are between a bottom and a ridge, and
/// `chance` two numbers from 0 to 1 for the corner of a grid.
pub(crate) fn crags(at: Spot, rise: Spot, deep: f64, chance: impl Fn(i64, i64) -> Spot) -> f64 {
    let mut slope = rise;
    let mut high = 0.0;
    for (n, (size, part)) in SIZES.into_iter().enumerate() {
        let steep = slope[0].hypot(slope[1]);
        if steep < 1e-6 {
            break;
        }
        // Across the slope, so that a gully runs down it.
        let side = [-slope[1] / steep, slope[0] / steep];
        let [x, y] = at.map(|v| v / size);
        let (i, j) = (x.floor(), y.floor());
        let (mut c, mut s, mut all) = (0.0, 0.0, 0.0);
        for (dx, dy) in (-1..=1).flat_map(|a| (-1..=1).map(move |b| (a, b))) {
            let (a, b) = (i as i64 + dx, j as i64 + dy);
            let by = chance(a + (n as i64 + 1) * 7919, b);
            let off = [
                x - a as f64 - 0.15 - 0.7 * by[0],
                y - b as f64 - 0.15 - 0.7 * by[1],
            ];
            let near = 1.0 - (off[0] * off[0] + off[1] * off[1]) / 1.32;
            if near <= 0.0 {
                continue;
            }
            let near = near * near * near;
            let [sin, cos] = wave(off[0] * side[0] + off[1] * side[1]);
            c += cos * near;
            s += sin * near;
            all += near;
        }
        let long = c.hypot(s);
        if long < 1e-6 {
            continue;
        }
        let (c, s) = (c / long, s / long);
        // Where the waves of the corners cancel each other out, a ridge ends.
        let clear = (long / all * 2.5).min(1.0);
        let fade = (steep / FULL).min(1.0);
        let fade = fade * fade * (3.0 - 2.0 * fade) * clear;
        // The sides of a gully come on top of how steep it is already.
        let walls = PI / size * deep * part;
        let room = (MOST * MOST - steep * steep).max(0.0).sqrt();
        let fade = fade * (room / walls.max(1e-9)).min(1.0);
        // A ridge is sharp, and a gully round at its bottom.
        let under = ((1.0 - c + BLUNT) / (2.0 + BLUNT)).sqrt();
        high += (1.0 - 2.0 * under) * part * fade;
        // How steep the side of this gully is.
        let falls = ((1.0 + c) / 2.0).sqrt() * s.signum();
        let by = -falls * walls * fade * BRANCH;
        slope = [0, 1].map(|k| slope[k] + side[k] * by);
    }
    high
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chance(a: i64, b: i64) -> Spot {
        let n = (a * 31 + b * 57).rem_euclid(97) as f64 / 97.0;
        [n, (n * 7.0).fract()]
    }

    #[test]
    fn a_quick_wave_is_nearly_a_sine() {
        for n in -30..30 {
            let t = f64::from(n) * 0.07;
            let [s, c] = wave(t);
            let (sin, cos) = (t * 2.0 * PI).sin_cos();
            assert!((s - sin).abs() < 2e-3 && (c - cos).abs() < 2e-3, "{t}");
        }
    }

    #[test]
    fn level_ground_has_no_gullies_and_a_slope_has() {
        let at = |n: i32| [f64::from(n) * 13.0, f64::from(n % 17) * 29.0];
        let all = |rise: Spot| (0..400).map(move |n| crags(at(n), rise, 90.0, chance));
        assert!(all([0.0; 2]).all(|v| v == 0.0));
        assert!(all([0.3, 0.1]).all(|v| (-1.0..=1.0).contains(&v)));
        assert!(all([0.3, 0.1]).any(|v| v > 0.5) && all([0.3, 0.1]).any(|v| v < -0.5));
    }

    /// Along a slope a gully goes on, and across it the next one is near.
    #[test]
    fn a_gully_runs_down_the_slope() {
        let rough = |by: Spot| -> f64 {
            let high = |x: f64, y: f64| crags([x, y], [0.4, 0.0], 90.0, chance);
            let spots = (0..900).map(|n| [f64::from(n % 30) * 31.0, f64::from(n / 30) * 31.0]);
            spots
                .map(|[x, y]| (high(x + by[0], y + by[1]) - high(x, y)).abs())
                .sum()
        };
        assert!(rough([0.0, 8.0]) > 1.3 * rough([8.0, 0.0]));
    }
}
