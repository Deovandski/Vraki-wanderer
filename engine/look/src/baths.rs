//! How Flatland's bathhouses are built, around their hot springs.

use crate::mesh::{Mesh, Own};
use crate::sights::Stuff;
use crate::textures::{Draw, Layer};
use town::Thing;

const BAMBOO: Layer = Layer::Sight(Stuff::Bamboo);
const SOAP: Layer = Layer::Sight(Stuff::Soap);

impl Mesh {
    /// Low stones around the water, that one can step over.
    pub(crate) fn spring(&mut self, t: &Thing) {
        const SIDES: usize = 20;
        let (m, r) = ([t.x, t.z], t.w / 2.0);
        let up = [0.0, t.high];
        self.ring(m, [r - 0.1; 2], up, Layer::Stone, 0.4, SIDES);
        self.ring(m, [r + 0.7; 2], up, Layer::Stone, 0.4, SIDES);
        self.ring(m, [r - 0.1, r + 0.7], [t.high; 2], Layer::Stone, 0.6, SIDES);
    }

    pub(crate) fn screen(&mut self, t: &Thing) {
        let own = Own::of(t);
        let half = [t.w / 2.0, t.d / 2.0];
        self.oblong(&own, [0.0; 2], half, [0.0, t.high], BAMBOO, 2.7);
        // Two rails hold it together.
        for part in [0.3, 0.82] {
            let y = t.high * part;
            let rail = [half[0], half[1] + 0.06];
            self.oblong(&own, [0.0; 2], rail, [y, y + 0.14], Layer::Beam, 2.0);
        }
    }

    /// Two posts, a beam with a little roof, and the banner that hangs from it.
    pub(crate) fn bath_gate(&mut self, t: &Thing, inner: bool) {
        let own = Own::of(t);
        let half = t.w / 2.0;
        for side in [-1.0, 1.0] {
            let m = [side * half, 0.0];
            self.oblong(&own, m, [0.2, 0.2], [0.0, t.high], Layer::Beam, 2.0);
        }
        let beam = [t.high * 0.9, t.high * 0.96];
        self.oblong(&own, [0.0; 2], [half + 0.8, 0.22], beam, Layer::Beam, 2.0);
        let roof = [t.high * 0.96, t.high];
        self.oblong(&own, [0.0; 2], [half + 1.1, 0.55], roof, Layer::Boards, 3.0);
        // From both sides it reads the right way round.
        let banner = Layer::Sight(if inner {
            Stuff::InBanner
        } else {
            Stuff::OutBanner
        });
        let up = [t.high * 0.52, t.high * 0.9];
        for v in [-0.05, 0.05f32] {
            let (a, b) = (own.at(-1.35, v), own.at(1.35, v));
            let (a, b) = if v < 0.0 { (a, b) } else { (b, a) };
            self.wall(
                a,
                b,
                up,
                banner,
                [1.0, 1.0],
                if v < 0.0 { 1.0 } else { 0.85 },
            );
        }
    }

    /// A table, and balls of soap in a heap on it.
    pub(crate) fn soap(&mut self, t: &Thing) {
        let own = Own::of(t);
        let (w, d, top) = (t.w / 2.0, t.d / 2.0, t.high * 0.6);
        self.oblong(&own, [0.0; 2], [w, d], [top - 0.1, top], Layer::Boards, 2.0);
        for (u, v) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let m = [u * (w - 0.08), v * (d - 0.08)];
            self.oblong(&own, m, [0.06, 0.06], [0.0, top - 0.1], Layer::Beam, 2.0);
        }
        const R: f32 = 0.15;
        for (n, (u, y)) in [
            (-0.45, 0.0),
            (-0.15, 0.0),
            (0.15, 0.0),
            (0.45, 0.0),
            (-0.3, 0.26),
            (0.0, 0.26),
            (0.3, 0.26),
            (-0.15, 0.52),
            (0.15, 0.52),
        ]
        .into_iter()
        .enumerate()
        {
            let m = own.at(u, if n % 2 == 0 { -0.03 } else { 0.05 });
            let low = top + y;
            self.ring(m, [R * 0.4, R], [low, low + R], SOAP, 1.0, 8);
            self.ring(m, [R, R * 0.4], [low + R, low + 2.0 * R], SOAP, 1.0, 8);
            self.ring(m, [R * 0.4, 0.01], [low + 2.0 * R; 2], SOAP, 1.0, 8);
        }
    }
}

pub(crate) fn paint(on: &mut Draw<'_>) {
    on(BAMBOO, &|p| {
        p.each(|x, y| {
            let joint = (y + x / 4 * 11).rem_euclid(16) == 0;
            Some(match x % 4 {
                0 => 0x7a6a34,
                _ if joint => 0x9a8640,
                1 => 0xe6d38c,
                2 => 0xd2bb68,
                _ => 0xb79f50,
            })
        });
    });
    on(SOAP, &|p| {
        p.each(|x, y| {
            Some(if (x * 3 + y * 5) % 13 < 2 {
                0xf6b6c4
            } else {
                0xfff2ea
            })
        });
    });
    // A tub, with two balls outside or inside it.
    for (stuff, balls, edge) in [
        (Stuff::OutBanner, [(5, 20), (26, 20)], 0x124e89),
        (Stuff::InBanner, [(13, 18), (18, 18)], 0xb55088),
    ] {
        on(Layer::Sight(stuff), &|p| {
            p.each(|x, y| {
                let rim = ![x, y].iter().all(|v| (2..30).contains(v));
                let ball = |(u, v): (i32, i32)| (x - u).pow(2) + (y - v).pow(2) <= 7;
                let tub = (9..=22).contains(&x) && (14..=25).contains(&y);
                let side = tub && (x <= 10 || x >= 21 || y >= 24);
                let steam = (4..=11).contains(&y) && (x + (y / 2) % 2) % 5 == 1;
                Some(if rim || side {
                    edge
                } else if balls.into_iter().any(ball) {
                    0xf77622
                } else if tub {
                    0x5cc8c8
                } else if steam && (10..=21).contains(&x) {
                    0x8b9bb4
                } else {
                    0xf6ecd4
                })
            });
        });
    }
}
