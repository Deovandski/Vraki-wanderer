//! How the Triangle Hall and the bell of the White Bell are built.

use crate::mesh::{Mesh, Own};
use crate::sights::Stuff;
use crate::textures::{Draw, Layer};
use town::{Roof, Thing};

const GOLD: Layer = Layer::Sight(Stuff::Gold);
const BELL: Layer = Layer::Sight(Stuff::Bell);

impl Mesh {
    /// Three beams of gold, that stand on one of them.
    fn gold_triangle(&mut self, own: &Own, [low, high]: [f32; 2], thick: f32) {
        let half = (high - low) / 3f32.sqrt();
        let spots = [(-half, low), (half, low), (0.0, high)].map(|(u, y)| own.spot(u, y, 0.0));
        for k in 0..3 {
            self.beam(spots[k], spots[(k + 1) % 3], thick, GOLD);
        }
    }

    /// The original triangle, on its stone.
    pub(crate) fn triangle(&mut self, t: &Thing) {
        const FOOT: f32 = 1.0;
        let own = Own::of(t);
        let half = [t.w / 2.0, t.d / 2.0];
        self.oblong(&own, [0.0; 2], half, [0.0, FOOT], Layer::Stone, 1.6);
        self.gold_triangle(&own, [FOOT + 0.12, t.high], 0.26);
    }

    pub(crate) fn pillar(&mut self, t: &Thing) {
        let own = Own::of(t);
        let r = t.w / 2.0;
        self.ring(
            [t.x, t.z],
            [r * 0.84, r * 0.76],
            [0.0, t.high],
            Layer::Stone,
            3.0,
            8,
        );
        for up in [[0.0, 0.5], [t.high - 0.5, t.high]] {
            self.oblong(&own, [0.0; 2], [r, r], up, Layer::Stone, 1.6);
        }
    }

    /// What lies on the pillars: a beam of stone, and a roof of three sides with a triangle on top.
    pub(crate) fn triangle_roof(&mut self, t: &Thing) {
        const OVER: f32 = 1.1;
        let own = Own::of(t);
        let (near, far) = (t.d / 3.0, t.d * 2.0 / 3.0);
        let corners = [(-t.w / 2.0, -near), (t.w / 2.0, -near), (0.0, far)];
        let corner = |k: usize, out: f32| {
            let (u, v) = corners[k % 3];
            own.at(u * out, v * out)
        };
        let (eaves, band, top) = (t.high * 0.36, t.high * 0.44, t.high * 0.86);
        let up = |p: [f32; 2], y: f32| [p[0], y, p[1]];
        // From below one sees the boards of the ceiling. A quad with two corners in one spot is a triangle.
        let [a, b, c] = [0, 1, 2].map(|k| corner(k, OVER));
        let flat = |p: [f32; 2]| (up(p, eaves), [p[0] / 4.0, p[1] / 4.0]);
        self.quad([flat(a), flat(b), flat(c), flat(c)], Layer::Boards, 0.7);
        for k in 0..3 {
            let shade = [1.0, 0.78, 0.88][k];
            let (a, b) = (corner(k, OVER), corner(k + 1, OVER));
            let times = [t.w / 4.0, 1.0];
            self.wall(a, b, [eaves, band], Layer::Stone, times, shade);
            let (a, b) = (corner(k, OVER * 1.06), corner(k + 1, OVER * 1.06));
            let rows = t.high / 5.0;
            self.quad(
                [
                    (up(a, band), [0.0, rows]),
                    (up(b, band), [t.w / 3.0, rows]),
                    (up(corner(k + 1, 0.004), top), [t.w / 6.0 + 0.02, 0.0]),
                    (up(corner(k, 0.004), top), [t.w / 6.0, 0.0]),
                ],
                Layer::Roof(Roof::Violet),
                shade,
            );
            // A triangle on the beam, over the middle of each side.
            let m = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
            let long = (b[0] - a[0]).hypot(b[1] - a[1]);
            let own = Own::facing(m, [(b[1] - a[1]) / long, (a[0] - b[0]) / long]);
            self.gold_triangle(&own, [band + 0.2, band + t.high * 0.13], 0.3);
        }
        self.gold_triangle(&own, [top - 0.3, t.high], 0.3);
    }

    /// A white bell under a frame of stone, that one walks around.
    pub(crate) fn white_bell(&mut self, t: &Thing) {
        let own = Own::of(t);
        let (half, deep) = (t.w / 2.0, t.d / 2.0);
        self.oblong(&own, [0.0; 2], [half, deep], [0.0, 0.5], Layer::Stone, 1.6);
        let beam = t.high - 0.7;
        for side in [-1.0, 1.0] {
            let m = [side * (half - 0.4), 0.0];
            self.oblong(&own, m, [0.36, 0.45], [0.5, beam], Layer::Stone, 1.6);
        }
        self.oblong(
            &own,
            [0.0; 2],
            [half, 0.55],
            [beam, t.high],
            Layer::Beam,
            2.0,
        );
        // From its rim to its crown, each with its height and how wide it is there.
        let shape = [
            (1.35, 1.5),
            (1.6, 1.42),
            (2.1, 1.12),
            (3.3, 0.92),
            (3.9, 0.72),
            (4.2, 0.3),
            (beam, 0.14),
        ];
        for pair in shape.windows(2) {
            let ((y0, r0), (y1, r1)) = (pair[0], pair[1]);
            let layer = if y0 > 4.0 { GOLD } else { BELL };
            self.ring([t.x, t.z], [r0, r1], [y0, y1], layer, 1.0, 12);
        }
        self.ring([t.x, t.z], [1.44, 1.34], [2.0 - 0.36, 1.86], GOLD, 0.3, 12);
        self.ring([t.x, t.z], [0.05, 0.3], [0.85, 1.05], GOLD, 0.3, 6);
        self.ring([t.x, t.z], [0.3, 0.1], [1.05, 1.5], GOLD, 0.3, 6);
    }
}

pub(crate) fn paint(on: &mut Draw<'_>) {
    on(GOLD, &|p| {
        p.each(|x, y| {
            Some(match (x * 5 + y * 3).rem_euclid(23) {
                0..=3 => 0xffe08a,
                4..=6 => 0xb9811f,
                _ => 0xe8b53a,
            })
        });
    });
    on(BELL, &|p| {
        p.each(|x, y| {
            Some(match (x, y) {
                (5..=8, _) => 0xffffff,
                (20..=26, _) => 0xc3cad4,
                _ if (x * 7 + y * 5) % 31 == 0 => 0xd5dae1,
                _ => 0xebeef2,
            })
        });
    });
}
