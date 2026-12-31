//! The homes from inside: the shell of a floor with the holes that the stairs go through, the stairs, and their railing.

use crate::Layer;
use crate::mesh::{Mesh, Own, walls};
use town::{Door, Floor, TREADS, Thing};

/// How wide a bay of a house's wall is (`rooms.rs` in the town crate).
const BAY: f32 = 3.0;
/// How far from the ceiling the beams reach down.
const BEAM: f32 = 0.2;

impl Mesh {
    /// The walls, the floor and the ceiling of one floor.
    pub(crate) fn storey(&mut self, t: &Thing, f: &Floor, opens: Option<&Door>) {
        let own = Own::of(t);
        let (w, d) = (t.w / 2.0, t.d / 2.0);
        let p = [(-w, -d), (w, -d), (w, d), (-w, d)].map(|(u, v)| own.at(u, v));
        let [plain, window, shut] = walls(f.finish);
        // What one sees through the windows lies a little behind them.
        let out = |p: [f32; 2]| [t.x + (p[0] - t.x) * 1.012, t.z + (p[1] - t.z) * 1.012];
        let up = [0.0, t.high];
        for side in 0..4 {
            let (m, n) = (p[side], p[(side + 1) % 4]);
            let long = if side % 2 == 0 { t.w } else { t.d };
            let half = long / 2.0;
            let spot = |along: f32| {
                let u = (along + half) / long;
                [m[0] + (n[0] - m[0]) * u, m[1] + (n[1] - m[1]) * u]
            };
            let shade = [0.95, 0.85, 1.0, 0.8][side];
            let windows = |mesh: &mut Mesh, from: f32, to: f32| {
                let bays = ((to - from) / BAY).round().max(1.0) as usize;
                for k in 0..bays {
                    let at = |k: usize| spot(from + (to - from) * k as f32 / bays as f32);
                    let (a, b) = (at(k), at(k + 1));
                    // Beside a door there is often too little wall for one.
                    if f.blind[side] || to - from < BAY / 2.0 {
                        mesh.wall(a, b, up, plain, [1.0; 2], shade);
                    } else {
                        mesh.wall(a, b, up, window, [1.0; 2], shade);
                        mesh.wall(out(a), out(b), up, Layer::Outlook, [1.0; 2], 1.0);
                    }
                }
            };
            let Some([from, to]) = f.door.filter(|_| side == 0) else {
                windows(self, -half, half);
                continue;
            };
            for [a, b] in [[-half, from], [to, half]] {
                if b - a > 0.01 {
                    windows(self, a, b);
                }
            }
            let (a, b) = (spot(from), spot(to));
            match opens {
                Some(d) => self.around_a_door([a, b], t.high, (d, 1), shut, shade),
                None => self.wall(a, b, up, shut, [1.0; 2], shade),
            }
        }
        let [above, below] = f.holes;
        for (y, hole, shade) in [(0.03, below, 0.8), (t.high, above, 0.6)] {
            for [u0, v0, u1, v1] in around([-w, -d, w, d], hole) {
                let corners = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]];
                let corners = corners.map(|[u, v]| (own.spot(u, y, v), [u / 2.0, v / t.d]));
                self.quad(corners, Layer::Boards, shade);
            }
        }
        let beams = (t.w / 2.4).round().max(1.0) as i32;
        for k in 0..beams {
            let u = (k as f32 + 0.5) / beams as f32 * t.w - w;
            let ends = match above {
                Some([u0, v0, u1, v1]) if u > u0 - 0.1 && u < u1 + 0.1 => {
                    vec![[-d, v0], [v1, d]]
                }
                _ => vec![[-d, d]],
            };
            for [a, b] in ends {
                let half = [0.1, (b - a) / 2.0];
                let up = [t.high - BEAM, t.high];
                self.oblong(&own, [u, (a + b) / 2.0], half, up, Layer::Beam, 1.0);
            }
        }
        // The edge of the hole, up to the floor over it.
        if let Some([u0, v0, u1, v1]) = above {
            let rim = [t.high - 0.01, t.high + f.between + 0.03];
            let q = [(u0, v0), (u1, v0), (u1, v1), (u0, v1)].map(|(u, v)| own.at(u, v));
            for k in 0..4 {
                self.wall(q[k], q[(k + 1) % 4], rim, Layer::Beam, [2.0, 0.3], 0.8);
            }
        }
        // Over the free half of the room, and not over the stairs.
        let aside = above.or(below).map_or(0.0, |h| {
            let hand = if h[0] > 0.0 { -1.0 } else { 1.0 };
            hand * (h[2] - h[0]) / 2.0
        });
        self.hanging_lamp(own.at(aside, 0.0), t.high);
    }

    /// The stairs of a home, one board for every step, between two beams.
    pub(crate) fn home_steps(&mut self, t: &Thing, right: bool) {
        let own = Own::of(t);
        let (w, d) = (t.w / 2.0, t.d / 2.0);
        let treads = f32::from(TREADS);
        let (deep, high) = (t.d / treads, t.high / treads);
        for k in 0..TREADS {
            let k = f32::from(k);
            let v = (k + 0.5) * deep - d;
            let top = (k + 1.0) * high;
            let up = [top - 0.05, top];
            self.oblong(
                &own,
                [0.0, v],
                [w - 0.03, deep / 2.0 + 0.02],
                up,
                Layer::Boards,
                1.0,
            );
        }
        for u in [-w + 0.03, w - 0.03] {
            self.beam(
                own.spot(u, 0.05, -d),
                own.spot(u, t.high - 0.05, d),
                0.1,
                Layer::Beam,
            );
        }
        // The railing goes up with them, on their open side.
        let u = if right { -w } else { w };
        let at = |k: f32, over: f32| own.spot(u, k * t.high + over, k * t.d - d);
        self.beam(at(0.0, 0.95), at(1.0, 0.95), 0.07, Layer::Beam);
        for k in 0..=6u8 {
            let k = f32::from(k) / 6.0;
            self.beam(at(k, 0.0), at(k, 0.95), 0.05, Layer::Beam);
        }
    }

    /// The railing around the hole that one comes up through: beside it, and at the front where no stairs go on.
    pub(crate) fn home_railing(&mut self, t: &Thing, right: bool, front: bool) {
        let own = Own::of(t);
        let (w, d) = (t.w / 2.0, t.d / 2.0);
        let open = if right { -w } else { w };
        let mut lines = vec![([open, -d], [open, d])];
        if front {
            lines.push(([-w, -d], [w, -d]));
        }
        for (a, b) in lines {
            let at =
                |k: f32, y: f32| own.spot(a[0] + (b[0] - a[0]) * k, y, a[1] + (b[1] - a[1]) * k);
            self.beam(at(0.0, t.high), at(1.0, t.high), 0.07, Layer::Beam);
            let long = (b[0] - a[0]).hypot(b[1] - a[1]);
            let posts = (long / 0.4).ceil().max(1.0) as u8;
            for k in 0..=posts {
                let k = f32::from(k) / f32::from(posts);
                self.beam(at(k, 0.03), at(k, t.high), 0.05, Layer::Beam);
            }
        }
    }
}

/// An oblong without the hole in it, in pieces.
fn around([u0, v0, u1, v1]: [f32; 4], hole: Option<[f32; 4]>) -> Vec<[f32; 4]> {
    let Some([a0, b0, a1, b1]) = hole else {
        return vec![[u0, v0, u1, v1]];
    };
    let all = [
        [u0, v0, u1, b0],
        [u0, b1, u1, v1],
        [u0, b0, a0, b1],
        [a1, b0, u1, b1],
    ];
    let some = |q: &[f32; 4]| q[2] - q[0] > 0.01 && q[3] - q[1] > 0.01;
    all.into_iter().filter(some).collect()
}
