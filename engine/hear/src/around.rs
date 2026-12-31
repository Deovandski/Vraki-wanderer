//! What the ground around somebody sounds like: under their feet, and as far as one hears water and birds.

use town::{Kind, V2};

/// What one treads on, by the end of its cue, like `step/stone`.
pub fn tread(kind: Kind) -> &'static str {
    use Kind::*;
    match kind {
        Cobble | Paving | RedStone | Rock | Mountain | Cliff | BrownQuarter | RedQuarter
        | BlueQuarter | GreenQuarter => "stone",
        Planks => "wood",
        Grass | Green | Forest | Redtree | Field | Savanna => "grass",
        Beach | Shore | Desert | Ash | DeadGround => "sand",
        Snow => "snow",
        Shallows | Spring | Water | HotWater | Reeds | Sewage => "water",
        Street | Verge | Lane | Floor | Muck | Air => "earth",
    }
}

/// Which of [`atlas::GROUNDS`] a kind of ground is, for whoever lives on it. Nobody lives on stone, sand or snow.
fn home(kind: Kind) -> Option<usize> {
    use Kind::*;
    match kind {
        Forest | Redtree => Some(0),
        Grass | Green | Field | Savanna | Verge => Some(1),
        Water | Reeds | Shallows => Some(2),
        Street | Lane | Floor | Cobble | Paving | BrownQuarter | RedQuarter | BlueQuarter
        | GreenQuarter => Some(3),
        _ => None,
    }
}

/// Water in hearing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shore {
    /// The way to it: to the east and to the south, in metres. The more of it there is around, the shorter: a wide water
    /// comes from everywhere.
    pub to: V2,
    /// How far away the nearest of it is.
    pub far: f32,
    /// Does it have no other side in sight?
    pub open: bool,
}

/// What is around a spot.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Around {
    /// The nearest water.
    pub shore: Option<Shore>,
    /// How much of what is near is each of [`atlas::GROUNDS`], from 0 to 1.
    pub homes: [f32; 4],
}

/// How many ways one looks, and how far each step of that is.
const WAYS: usize = 16;
const STEPS: [f32; 11] = [
    2.0, 5.0, 9.0, 14.0, 20.0, 28.0, 37.0, 48.0, 62.0, 78.0, 96.0,
];
/// How near a ground counts for who lives there, and how near water is heard.
const LIVES: f32 = 50.0;
/// How many ways have to be open water up to the last step for a sea.
const SEA: usize = 3;

impl Around {
    /// Looks around a spot. `ground` says what is where.
    pub fn look(at: V2, ground: impl Fn(V2) -> Kind) -> Around {
        let wet = |k: Kind| k.floats() || k == Kind::Sewage;
        let spot = |way: usize, far: f32| {
            let (s, c) = (way as f32 / WAYS as f32 * std::f32::consts::TAU).sin_cos();
            [at[0] + c * far, at[1] + s * far]
        };
        let (mut homes, mut all) = ([0.0; 4], 0.0);
        let (mut sum, mut near, mut open) = ([0.0, 0.0], f32::MAX, 0);
        for way in 0..WAYS {
            let mut first: Option<usize> = None;
            let mut stays = true;
            for (n, far) in STEPS.iter().enumerate() {
                let kind = ground(spot(way, *far));
                if *far < LIVES {
                    all += 1.0;
                    if let Some(h) = home(kind) {
                        homes[h] += 1.0;
                    }
                }
                match first {
                    None if wet(kind) => first = Some(n),
                    Some(_) => stays &= wet(kind),
                    None => {}
                }
            }
            let Some(n) = first else { continue };
            // Where exactly it begins, so that nothing gets louder in steps while one walks up to it.
            let mut between = [if n == 0 { 0.0 } else { STEPS[n - 1] }, STEPS[n]];
            for _ in 0..4 {
                let half = (between[0] + between[1]) / 2.0;
                between[usize::from(wet(ground(spot(way, half))))] = half;
            }
            let far = between[1];
            let [x, z] = spot(way, 1.0);
            let much = 1.0 / (4.0 + far);
            sum = [sum[0] + (x - at[0]) * much, sum[1] + (z - at[1]) * much];
            near = near.min(far);
            open += usize::from(stays && n + 2 < STEPS.len());
        }
        let much: f32 = (4.0 + near) / 3.0;
        Around {
            shore: (near < f32::MAX).then(|| Shore {
                to: sum.map(|v| v * much * near),
                far: near,
                open: open >= SEA,
            }),
            homes: homes.map(|h| h / f32::max(all, 1.0)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_ground_has_a_step() {
        for kind in Kind::ALL {
            assert!(!tread(kind).is_empty());
        }
    }

    #[test]
    fn a_sea_has_no_other_side_and_a_river_has_one() {
        let sea = |[x, _]: V2| if x > 20.0 { Kind::Water } else { Kind::Beach };
        let river = |[x, _]: V2| {
            if (20.0..32.0).contains(&x) {
                Kind::Water
            } else {
                Kind::Grass
            }
        };
        let [sea, river] = [
            Around::look([0.0; 2], sea).shore.unwrap(),
            Around::look([0.0; 2], river).shore.unwrap(),
        ];
        assert!(sea.open && !river.open);
        for shore in [sea, river] {
            assert!((shore.far - 20.0).abs() < 1.0, "{shore:?}");
            assert!(shore.to[0] > 5.0 && shore.to[1].abs() < 1.0, "{shore:?}");
        }
        assert_eq!(Around::look([0.0; 2], |_| Kind::Grass).shore, None);
    }
}
