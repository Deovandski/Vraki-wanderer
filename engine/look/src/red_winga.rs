//! Wingarest's Red Winga Statue, after its symbol on Vraki's world map: "that exact statue is what the statue in the city
//! is" (Deovandski, 2026-12-31, issue 118). A pink bird on a round pink stone, with its head turned to the side, and dark
//! red wings that hang open like a cloak.

use crate::Layer;
use crate::mesh::{Mesh, Own};
use atlas::Colour;
use std::f32::consts::{PI, TAU};
use town::Thing;

const PALE: [u8; 3] = [0xf8, 0xdc, 0xf8];
const PINK: [u8; 3] = [0xff, 0x8c, 0xff];
const ROSE: [u8; 3] = [0xcc, 0x6e, 0xcc];
const MAUVE: [u8; 3] = [0x96, 0x42, 0x84];
const DARK: [u8; 3] = [0x78, 0x10, 0x16];
const RED: [u8; 3] = [0xc0, 0x1c, 0x28];
const BLACK: [u8; 3] = [0x18, 0x10, 0x1e];

/// One wing from its tip to the body, in dots as large as the map's: pale, pink, rose, mauve, dark and red.
const WING: [&str; 32] = [
    "...WWWW.........",
    "..WWWWWm........",
    "..WWWWpmvv......",
    ".WWWWWpmvvmvm...",
    ".WWWWppmvmvvmmmm",
    ".WWWpppmvmvvmvmv",
    "WWWWpWpmvvmvvmvv",
    "WWpWpWpmvvmvvvvv",
    "WWpWrppmvdvvvvdv",
    "Wpprrrpmvdvdvdvd",
    "Wrprrrpmddvddvdd",
    "Wrprrrpmdddddddd",
    "prrrrrpmdddddddd",
    "prrrrrpmdddddddd",
    "prrrrrpmdddddddd",
    "prrrrrpmdddddddd",
    "prrrrrpmdddddddd",
    "mrrrrrpmddvddddd",
    "mrrrrrpmdvvddvdd",
    "mprrrrpmvvvdvvdv",
    "mpprrppmvmvvvmvv",
    ".pp.pppmmpmvmpmm",
    ".pp.ppppmppmpppp",
    ".rr.prrpprrppprr",
    ".rr.prrrprrrprrr",
    ".rr..rrr.rrr.rrr",
    ".rr..rrr.rrr.rr.",
    "..r..rrr..rr.r..",
    ".....rrr..r.....",
    "......rr........",
    "......rr........",
    ".......r........",
];

/// Where its parts begin and end, as shares of its height.
const STONE: f32 = 0.09;
const HIPS: f32 = 0.27;
const NECK: f32 = 0.78;
const WINGS: [f32; 2] = [0.095, 0.85];

/// How far apart two directions are, from 0 to half a turn.
fn between(a: f32, b: f32) -> f32 {
    ((a - b + PI).rem_euclid(TAU) - PI).abs()
}

impl Mesh {
    pub(crate) fn red_winga(&mut self, t: &Thing) {
        let own = Own::of(t);
        let high = t.high;
        let front = -PI / 2.0;
        // The stone, and the two red legs on it.
        let stone = [(1.42, 0.0), (1.42, 0.45), (1.3, STONE * high)];
        self.turned(&own, [0.0; 2], &stone, 12, |_, row| [ROSE, PINK][row]);
        self.turned(
            &own,
            [0.0; 2],
            &[(1.3, STONE * high), (0.0, STONE * high)],
            12,
            |_, _| PINK,
        );
        for u in [-0.52, 0.52] {
            let leg = [(0.3, STONE * high), (0.3, HIPS * high + 0.2)];
            self.turned(&own, [u, 0.0], &leg, 6, |_, _| RED);
        }
        // The body, as a barrel with bands across its chest.
        const BANDS: usize = 22;
        let body: Vec<(f32, f32)> = (0..=BANDS)
            .map(|k| {
                let part = k as f32 / BANDS as f32;
                let wide = 0.92 + 0.3 * (part * 2.2).min(1.0) - 0.12 * (part - 0.7).max(0.0) * 3.0;
                (wide, (HIPS + (NECK - HIPS) * part) * high)
            })
            .collect();
        self.turned(&own, [0.0; 2], &[(0.0, body[0].1), body[0]], 16, |_, _| {
            MAUVE
        });
        self.turned(&own, [0.0; 2], &body, 16, |a, row| {
            match (between(a, front) < 0.9, row) {
                (true, 0..6) => MAUVE,
                (true, _) if row % 3 == 1 => ROSE,
                (true, _) => PINK,
                (false, _) if row % 4 == 1 => MAUVE,
                (false, _) => ROSE,
            }
        });
        self.head(&own, front - 0.95, [NECK * high, high]);
        for side in [-1.0, 1.0] {
            self.wing(&own, side, high);
        }
    }

    /// Its head, which looks this way: a pale face with an eye and two black lines on each cheek, a black beak, and
    /// feathers that stand up behind it.
    fn head(&mut self, own: &Own, looks: f32, [low, high]: [f32; 2]) {
        const WIDE: [f32; 11] = [
            1.12, 1.08, 1.05, 1.04, 1.04, 1.04, 1.02, 0.98, 0.86, 0.6, 0.0,
        ];
        let up = |k: f32| low + (high - low) * k / 10.0;
        let rows: Vec<(f32, f32)> = (0..11).map(|k| (WIDE[k], up(k as f32))).collect();
        self.turned(own, [0.0; 2], &rows, 24, |a, row| {
            let aside = between(a, looks);
            // Counted from the crown down, as the map has it.
            let down = (9 - row) as f32;
            // From the beak down and back, as wide as a dot.
            let line = |n: f32| (down - n - aside * 2.4).abs() <= 0.5;
            let eye = (0.62..0.88).contains(&aside) && down == 2.0;
            if eye || aside < 1.35 && (line(3.6) || line(5.6)) {
                BLACK
            } else if aside < 1.35 && (1..9).contains(&row) {
                PALE
            } else if aside > 2.2 {
                ROSE
            } else {
                PINK
            }
        });
        let to = |far: f32, y: f32| own.spot(looks.cos() * far, y, looks.sin() * far);
        for (a, b, thick, colour) in [
            (to(0.85, up(7.2)), to(1.25, up(6.9)), 0.46, PINK),
            (to(1.2, up(6.9)), to(1.55, up(6.4)), 0.34, BLACK),
            (to(1.5, up(6.5)), to(1.62, up(5.6)), 0.2, BLACK),
            (to(-0.8, up(6.0)), to(-1.25, up(10.4)), 0.4, PALE),
            (to(-1.0, up(5.0)), to(-1.6, up(9.4)), 0.36, ROSE),
            (to(-1.1, up(4.2)), to(-1.85, up(8.0)), 0.3, RED),
        ] {
            self.painted(Colour(colour), |m| m.beam(a, b, thick, Layer::Grain));
        }
    }

    /// A wing, folded once: forward from the shoulder, and back again to its tip.
    fn wing(&mut self, own: &Own, side: f32, high: f32) {
        const FOLD: f32 = 7.0;
        let spot = |column: usize, row: usize| {
            let (c, r) = (column as f32, row as f32 / 32.0);
            // Along the wing, from the tip to the fold and from there to the body.
            let (u, v) = if c < FOLD {
                let p = c / FOLD;
                (4.7 - 1.6 * p, 0.25 - 0.95 * p)
            } else {
                let p = (c - FOLD) / (16.0 - FOLD);
                (3.1 - 2.1 * p, -0.7 + 0.75 * p)
            };
            let y = (WINGS[1] + (WINGS[0] - WINGS[1]) * r) * high;
            own.spot(side * u, y, v)
        };
        for (row, dots) in WING.iter().enumerate() {
            let dots = dots.as_bytes();
            let mut from = 0;
            while from < dots.len() {
                // Dots of one colour beside each other are one piece, up to the fold.
                let mut to = from + 1;
                while to < dots.len() && dots[to] == dots[from] && to != FOLD as usize {
                    to += 1;
                }
                let colour = match dots[from] {
                    b'W' => Some(PALE),
                    b'p' => Some(PINK),
                    b'm' => Some(ROSE),
                    b'v' => Some(MAUVE),
                    b'd' => Some(DARK),
                    b'r' => Some(RED),
                    _ => None,
                };
                if let Some(colour) = colour {
                    let q = [
                        (spot(from, row + 1), [0.0, 0.2]),
                        (spot(to, row + 1), [0.2, 0.2]),
                        (spot(to, row), [0.2, 0.0]),
                        (spot(from, row), [0.0, 0.0]),
                    ];
                    let shade = if from < FOLD as usize { 1.0 } else { 0.92 };
                    self.painted(Colour(colour), |m| m.quad(q, Layer::Grain, shade));
                }
                from = to;
            }
        }
    }

    /// Something round, from ring to ring: how wide and how high each is. Every piece of it has a colour of its own, by its
    /// direction and its row.
    fn turned(
        &mut self,
        own: &Own,
        m: [f32; 2],
        rings: &[(f32, f32)],
        sides: usize,
        colour: impl Fn(f32, usize) -> [u8; 3],
    ) {
        let step = TAU / sides as f32;
        for (row, pair) in rings.windows(2).enumerate() {
            for k in 0..sides {
                let a = (k as f32 - 0.5) * step;
                let spot = |a: f32, (r, y): (f32, f32)| {
                    own.spot(m[0] + a.cos() * r, y, m[1] + a.sin() * r)
                };
                let q = [
                    (spot(a, pair[0]), [0.0, 0.3]),
                    (spot(a + step, pair[0]), [0.3, 0.3]),
                    (spot(a + step, pair[1]), [0.3, 0.0]),
                    (spot(a, pair[1]), [0.0, 0.0]),
                ];
                let middle = a + step / 2.0;
                let shade = 0.8 + 0.2 * (middle + 0.9).sin().abs();
                self.painted(Colour(colour(middle, row)), |mesh| {
                    mesh.quad(q, Layer::Grain, shade);
                });
            }
        }
    }
}
