//! Waterfall's cliff, the water that falls down in front of it, and the clouds that it makes.

use crate::{Layer, Mesh, mesh::Own, sights::Stuff};
use town::{CLIFF_PIECE, Cliff, Thing};

/// How many metres of rock or of water one repeat of a texture shows.
const ROCK: f32 = 21.0;
const WATER: f32 = 18.0;
/// Metres a second.
const FALLS: f64 = 24.0;
/// How far the rock stands out, at most.
const ROUGH: f32 = 7.0;

/// Something between 0 and 1 that belongs to a pair of numbers.
fn own(a: i32, b: i32) -> f32 {
    let n = (a as f32 * 12.989 + b as f32 * 78.233).sin() * 43758.547;
    n - n.floor()
}

/// The number of a piece, so that its neighbours know where it begins and ends.
fn number(t: &Thing) -> i32 {
    (t.x / CLIFF_PIECE).floor() as i32
}

/// A spot of a piece: so far along it, from 0 in the west to 1, and so far out from the wall, in metres. Two pieces that
/// stand at an angle still meet in the same spot.
fn joint(t: &Thing, along: f32, out: f32) -> [f32; 2] {
    let x = (number(t) as f32 + along) * CLIFF_PIECE;
    [x, t.z + t.turn.tan() * (x - t.x) + out]
}

impl Mesh {
    /// The rock under the ledge half way up: rough, and narrower the higher it gets.
    pub(crate) fn buttress(&mut self, t: &Thing) {
        const SIDES: i32 = Cliff::SIDES as i32;
        const STEPS: [f32; 5] = [0.0, 0.2, 0.45, 0.75, 1.0];
        let [x0, z0] = [t.x, t.z - t.d / 2.0];
        let spot = |k: i32, j: usize| {
            let up = STEPS[j] * t.high;
            let narrow = 1.0 + (Cliff::NARROWER - 1.0) * STEPS[j];
            let [half, deep] = [t.w / 2.0, t.d].map(|v| v * narrow);
            // Its upper end is the edge of the ledge, and nothing of it lies under that.
            let end = j + 1 == STEPS.len();
            let rough = 1.01
                + if end {
                    0.0
                } else {
                    0.14 * own(k, j as i32 + 31)
                };
            let (s, c) = (std::f32::consts::PI * k as f32 / SIDES as f32).sin_cos();
            // Back into the wall, so that no gap is left beside it.
            let back = if k == 0 || k == SIDES { -8.0 } else { 0.0 };
            let at = [x0 - c * half * rough, up, z0 + s * deep * rough + back];
            (at, [k as f32 * 10.0 / ROCK, -up / ROCK])
        };
        for k in 0..SIDES {
            for j in 0..STEPS.len() - 1 {
                let shade = 0.74 + 0.26 * own(k + 191, j as i32 + 17);
                let q = [(k, j), (k + 1, j), (k + 1, j + 1), (k, j + 1)].map(|(k, j)| spot(k, j));
                self.quad(q, Layer::Crag, shade);
            }
        }
    }

    /// The side of the cliff where the ground of the town ends. In the land it is a slope, so here one would look into it
    /// from both sides.
    pub(crate) fn cliff_end(&mut self, t: &Thing) {
        /// How far the slope goes to both sides, at most.
        const SLOPE: f32 = 36.0;
        // What lies on the high ground is lifted by all of its height.
        let back = -Cliff::BACK - 0.05;
        let sides = [
            [
                [-SLOPE, -t.high],
                [back, -t.high],
                [back, 0.0],
                [-SLOPE, 0.0],
            ],
            [
                [back + 0.1, 0.0],
                [SLOPE, 0.0],
                [SLOPE, 0.0],
                [back + 0.1, t.high],
            ],
        ];
        for side in sides {
            let q = side.map(|[v, y]| ([t.x, y, t.z + v], [v / ROCK, -y / ROCK]));
            self.quad(q, Layer::Crag, 0.8);
        }
    }

    /// A piece of a cable.
    pub(crate) fn cable(&mut self, t: &Thing, up: i16) {
        let own = Own::of(t);
        let [a, b] = [-t.w / 2.0, t.w / 2.0].map(|u| own.at(u, 0.0));
        let ends = [t.high, t.high + f32::from(up) / 100.0];
        self.beam(
            [a[0], ends[0], a[1]],
            [b[0], ends[1], b[1]],
            t.d,
            Layer::Bark,
        );
    }

    /// A piece of the wall, in columns and steps that go on in the next piece.
    pub(crate) fn cliff_face(&mut self, t: &Thing, light: f32) {
        const COLUMNS: i32 = 2;
        const STEPS: [f32; 6] = [0.0, 0.1, 0.27, 0.47, 0.72, 1.0];
        let first = number(t) * COLUMNS;
        let spot = |i: i32, j: usize| {
            // It leans back a little, and has its ledges.
            let out = ROUGH * own(first + i, j as i32) - 4.0 * STEPS[j];
            let y = STEPS[j] * t.high;
            let at = joint(t, i as f32 / COLUMNS as f32, out - 2.0);
            (
                [at[0], y, at[1]],
                [(first + i) as f32 * t.w / COLUMNS as f32 / ROCK, -y / ROCK],
            )
        };
        for i in 0..COLUMNS {
            for j in 0..STEPS.len() - 1 {
                let shade = 0.74 + 0.26 * own(first + i + 91, j as i32 + 17);
                // Every step has its own layers, so that no line runs from the foot to the top.
                let shift = own(j as i32, 53);
                let q = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)].map(|(i, j)| {
                    let (at, uv) = spot(i, j);
                    (at, [uv[0] + shift, uv[1]])
                });
                self.quad(q, Layer::Crag, shade * light);
            }
        }
    }

    /// The water in front of it, at one moment.
    pub(crate) fn falling_water(&mut self, t: &Thing, seconds: f64) {
        const COLUMNS: i32 = 3;
        let first = number(t) * COLUMNS;
        for i in 0..COLUMNS {
            let spot = |i: i32, y: f32, out: f32| {
                let at = joint(t, i as f32 / COLUMNS as f32, out);
                [at[0], y, at[1]]
            };
            let out = |i: i32| 4.5 + 2.0 * own(first + i, 3);
            let faster = 0.85 + 0.3 * f64::from(own(first + i, 5));
            let gone = (seconds * FALLS * faster / f64::from(WATER)).rem_euclid(1.0) as f32;
            let shift = own(first + i, 7) - gone;
            let (low, high) = (t.high / WATER + shift, shift);
            let times = t.w / COLUMNS as f32 / 8.0;
            // At its foot it is farther out than where it comes from.
            let q = [
                (spot(i, 0.0, out(i) + 3.0), [0.0, low]),
                (spot(i + 1, 0.0, out(i + 1) + 3.0), [times, low]),
                (spot(i + 1, t.high, out(i + 1)), [times, high]),
                (spot(i, t.high, out(i)), [0.0, high]),
            ];
            let shade = 0.9 + 0.1 * own(first + i, 9);
            self.quad(q, Layer::Sight(Stuff::Falling), shade);
        }
    }

    /// The wall as one sees it from so far away that nothing else shows any more: pale, but there. A cliff of two
    /// kilometres doesn't end where the haze hides a house.
    pub(crate) fn far_face(&mut self, t: &Thing, falls: bool, [x, up, z]: [f32; 3], far: f32) {
        let eye = [x, z];
        let me = Own::of(t);
        let (from, away) = (me.at(0.0, 0.0), me.at(0.0, 1.0));
        let front =
            (eye[0] - from[0]) * (away[0] - from[0]) + (eye[1] - from[1]) * (away[1] - from[1]);
        let d = (from[0] - eye[0]).hypot(from[1] - eye[1]);
        // The land behind it is the upper one, and from up there one sees none of it.
        if front < 0.0 || eye[1] < t.z || d < far * 0.96 {
            return;
        }
        // Drawn where one still sees something, as much smaller as it is nearer. What is behind stays behind.
        let near = far * (0.88 + 0.06 * (d / 5000.0).min(1.0)) / d;
        let spot = |u: f32, high: f32| {
            let p = me.at(u, 0.0);
            let [x, z] = [0, 1].map(|i| eye[i] + (p[i] - eye[i]) * near);
            [x, up + (high - up) * near, z]
        };
        // Wide enough that nobody looks through between two that stand at an angle.
        let w = t.w / 2.0 + 5.0;
        let times = if falls { WATER } else { ROCK };
        let n = number(t) as f32 * CLIFF_PIECE / times;
        let (along, up) = (n + CLIFF_PIECE / times, t.high / times);
        let layer = if falls {
            Layer::Sight(Stuff::Falling)
        } else {
            Layer::Crag
        };
        let q = [
            (spot(-w, 0.0), [n, up]),
            (spot(w, 0.0), [along, up]),
            (spot(w, t.high), [along, 0.0]),
            (spot(-w, t.high), [n, 0.0]),
        ];
        self.quad(q, layer, 0.8 + 0.2 * own(number(t), 61));
        let n = number(t);
        let y = t.high * (0.78 + 0.1 * own(n, 65));
        let [x, _, z] = spot(20.0 * own(n, 63) - 10.0, y);
        let wide = (70.0 + 50.0 * own(n, 67)) * near;
        let y = up + (y - up) * near;
        // Just before the wall.
        let m = [(x, eye[0]), (z, eye[1])].map(|(v, e)| e + (v - e) * 0.985);
        self.hang(m, y, [wide, wide * 0.55], Layer::Sight(Stuff::Steam));
    }

    /// The clouds that hide the top of the wall.
    pub(crate) fn high_clouds(&mut self, t: &Thing, seconds: f64) {
        let me = Own::of(t);
        let n = number(t);
        for k in 0..2 {
            let turn = seconds * 0.05 + f64::from(own(n, k)) * std::f64::consts::TAU;
            let u = 14.0 * turn.rem_euclid(std::f64::consts::TAU).sin() as f32;
            let low = t.high * (0.66 + 0.16 * k as f32) + 16.0 * own(n, k + 11);
            let wide = 62.0 + 30.0 * own(n, k + 21);
            let m = me.at(u, 10.0 + 6.0 * k as f32);
            self.hang(m, low, [wide, wide * 0.55], Layer::Sight(Stuff::Steam));
        }
    }

    /// A cloud that drifts by beyond the edge of the upper city, from which one sees only the upper side.
    pub(crate) fn low_cloud(&mut self, t: &Thing, seconds: f64) {
        let n = number(t);
        for k in 0..3 {
            let turn = seconds * 0.03 + f64::from(own(n, k)) * std::f64::consts::TAU;
            let east = 30.0 * turn.rem_euclid(std::f64::consts::TAU).sin() as f32;
            let m = [
                t.x + east,
                t.z + 30.0 + 60.0 * k as f32 + 20.0 * own(n, k + 5),
            ];
            let wide = 44.0 + 40.0 * own(n, k + 31);
            let high = wide * (0.1 + 0.08 * own(n, k + 41));
            self.hang(m, t.high, [wide, high], Layer::Sight(Stuff::Steam));
        }
    }
}
