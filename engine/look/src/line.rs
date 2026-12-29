//! Flatland's zip line: the rock it begins on, the rope, and who rides it.

use crate::{Layer, Mesh, mesh::Own};
use town::{Line, Rider, Roof, SPUR, Thing};

/// How far below the line somebody's hands are, and how tall they are.
const HANDS: f32 = 0.35;
const TALL: f32 = 1.75;

impl Mesh {
    /// Steep rock with a flat top, and the frame that holds the line. The line goes away to the front.
    pub(crate) fn spur(&mut self, t: &Thing) {
        /// Peaks that grew into one: where each stands, how wide it is at its foot, its part of the height, and how many
        /// sides it has. The line goes away between the two in front.
        const PEAKS: [(f32, f32, f32, f32, usize); 9] = [
            (0.0, 0.0, 0.86, 1.0, 11),
            (0.34, 0.36, 0.5, 0.86, 7),
            (-0.4, 0.3, 0.5, 0.74, 8),
            (0.0, 0.52, 0.46, 0.66, 7),
            (0.56, 0.02, 0.42, 0.6, 8),
            (-0.6, -0.06, 0.38, 0.5, 7),
            (0.44, -0.42, 0.38, 0.4, 8),
            (-0.36, -0.5, 0.36, 0.34, 7),
            (0.06, -0.62, 0.32, 0.22, 8),
        ];
        const RISE: [(f32, f32); 6] = [
            (1.0, 0.0),
            (0.84, 0.16),
            (0.78, 0.36),
            (0.56, 0.58),
            (0.48, 0.8),
            (SPUR[1] / SPUR[0] / 0.86, 1.0),
        ];
        let own = Own::of(t);
        let r = t.w / 2.0;
        for (n, (u, v, wide, part, sides)) in PEAKS.into_iter().enumerate() {
            let m = own.at(u * r, v * r);
            for (k, pair) in RISE.windows(2).enumerate() {
                let ((r0, y0), (r1, y1)) = (pair[0], pair[1]);
                // Only the middle one has a flat top of its exact size.
                let bump = |k: usize| match k {
                    0 | 5 => 1.0,
                    _ => 1.0 + 0.12 * ((n * 3 + k * 2) as f32 * 1.7).sin(),
                };
                let round = [r0 * wide * r * bump(k), r1 * wide * r * bump(k + 1)];
                let up = [y0, y1].map(|y| y * part * t.high);
                self.ring(m, round, up, Layer::Crag, 0.4, sides);
            }
            if n > 0 {
                let edge = RISE[5].0 * wide * r;
                let low = part * t.high;
                self.ring(m, [edge, 0.1], [low, low + edge], Layer::Crag, 0.4, sides);
            }
        }
        let top = SPUR[1] / 2.0;
        self.ring(own.m, [top, 0.05], [t.high; 2], Layer::Boards, 2.0, 11);
        // One holds on to the frame, and to a rail on both sides of it.
        self.frame(&own, -3.4, t.high, 3.8);
        for side in [-1.0, 1.0] {
            let (a, b) = (own.at(side * 1.7, -4.4), own.at(side * 4.6, -1.4));
            self.wall(a, b, [t.high, t.high + 1.0], Layer::Rail, [2.0, 1.0], 0.9);
        }
    }

    /// Two posts, a beam across them, and two that hold them from behind.
    fn frame(&mut self, own: &Own, v: f32, low: f32, high: f32) {
        const HALF: f32 = 1.7;
        for side in [-1.0, 1.0] {
            let u = side * HALF;
            self.oblong(
                own,
                [u, v],
                [0.16, 0.16],
                [low, low + high],
                Layer::Beam,
                1.5,
            );
            let foot = own.spot(u, low, v + high * 0.55);
            self.beam(own.spot(u, low + high * 0.8, v), foot, 0.2, Layer::Beam);
        }
        let up = [low + high - 0.35, low + high];
        self.oblong(own, [0.0, v], [HALF + 0.4, 0.18], up, Layer::Beam, 1.5);
    }

    /// The frame at the other end, and straw for whoever is too fast.
    pub(crate) fn line_end(&mut self, t: &Thing) {
        let own = Own::of(t);
        self.frame(&own, 0.0, 0.0, t.high);
        for side in [-1.0, 1.0] {
            let at = [side * 2.9, -1.2];
            self.oblong(
                &own,
                at,
                [0.55, 0.9],
                [0.0, 0.9],
                Layer::Roof(Roof::Straw),
                1.0,
            );
        }
    }

    /// Adds the rope and its riders, for an eye at one spot: east, up and south.
    pub fn zip_line(&mut self, line: &Line, riders: &[Rider], eye: [f32; 3], far: f32) {
        const PIECES: u8 = 64;
        /// Whoever rides sees nobody in the same place.
        const NEAR: f32 = 5.0;
        let gone = |p: [f32; 3]| {
            let d = [0, 1, 2].map(|i| p[i] - eye[i]);
            (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
        };
        let on = |n: u8| line.on(f32::from(n) / f32::from(PIECES));
        for n in 0..PIECES {
            let (a, b) = (on(n), on(n + 1));
            let near = gone(a).min(gone(b));
            if near < far {
                // As thick as a pixel from far away, or it would come and go.
                self.beam(a, b, (near * 0.008).clamp(0.05, 1.2), Layer::Beam);
            }
        }
        let way = [line.to[0] - line.from[0], line.to[2] - line.from[2]];
        for r in riders {
            let to = gone(r.at);
            if !(NEAR..far).contains(&to) {
                continue;
            }
            let m = [r.at[0], r.at[2]];
            let back = (m[0] - eye[0]) * way[0] + (m[1] - eye[2]) * way[1] > 0.0;
            let low = (r.at[1] - HANDS - TALL).max(0.0);
            self.hang(m, low, [TALL, TALL], Layer::Person(r.look, true, back));
            let wheel = Own::facing(m, way.map(|v| v / line.long()));
            let up = [r.at[1] - HANDS, r.at[1] + 0.12];
            self.oblong(&wheel, [0.0; 2], [0.08, 0.2], up, Layer::Beam, 1.0);
        }
    }
}
