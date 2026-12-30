//! The signs of Forway's nine schools, and what one learns with in their yards.

use crate::mesh::{Mesh, Own};
use crate::sights::Stuff;
use crate::textures::{Draw, Layer, Page};
use town::Thing;

const IRON: Layer = Layer::Sight(Stuff::Iron);
const STRAW: Layer = Layer::Sight(Stuff::Straw);

/// The colours of the cloth on every line, along it.
const CLOTHS: [[Layer; 3]; 3] = [
    [
        Layer::Sight(Stuff::Cover),
        Layer::Sight(Stuff::RedWing),
        Layer::Sight(Stuff::Canvas),
    ],
    [
        Layer::Sight(Stuff::BlueWing),
        Layer::Sight(Stuff::Cover),
        Layer::Sight(Stuff::PinkWing),
    ],
    [
        Layer::Sight(Stuff::Canvas),
        Layer::Sight(Stuff::PinkWing),
        Layer::Sight(Stuff::Cover),
    ],
];

impl Mesh {
    /// A board between two posts. Its emblem is a quarter of a layer.
    pub(crate) fn school_sign(&mut self, t: &Thing, n: u8) {
        let layer = Layer::Sight(match n {
            0..=3 => Stuff::Signs,
            4..=7 => Stuff::MoreSigns,
            _ => Stuff::LastSign,
        });
        self.sign_of(t, layer, n % 4);
    }

    /// A board on two posts, with one of the four pictures of a texture.
    pub(crate) fn sign_of(&mut self, t: &Thing, layer: Layer, n: u8) {
        let own = Own::of(t);
        let half = t.w / 2.0;
        for side in [-1.0, 1.0] {
            let m = [side * (half + 0.1), 0.0];
            self.oblong(&own, m, [0.1, 0.1], [0.0, t.high], Layer::Beam, 2.0);
        }
        let up = [(t.high - 0.2 - t.w).max(0.0), t.high - 0.2];
        self.oblong(&own, [0.0; 2], [half, 0.06], up, Layer::Beam, 2.0);
        let (u, v) = (f32::from(n % 2) * 0.5, f32::from(n / 2) * 0.5);
        // The same on both sides, and never the wrong way round.
        for side in [-1.0, 1.0] {
            let at = |u: f32, y: f32| own.spot(-side * u * half, y, side * 0.08);
            self.quad(
                [
                    (at(1.0, up[0]), [u, v + 0.5]),
                    (at(-1.0, up[0]), [u + 0.5, v + 0.5]),
                    (at(-1.0, up[1]), [u + 0.5, v]),
                    (at(1.0, up[1]), [u, v]),
                ],
                layer,
                if side < 0.0 { 1.0 } else { 0.85 },
            );
        }
    }

    /// A pot on three legs. The fire under it moves: see `Mesh::rising`.
    pub(crate) fn cauldron(&mut self, t: &Thing) {
        const SIDES: usize = 10;
        let (m, r, top) = ([t.x, t.z], t.w / 2.0, t.high);
        let y = |part: f32| top * part;
        self.ring(m, [r, r * 0.9], [0.0, 0.2], Layer::Stone, 0.3, 9);
        self.ring(m, [r * 0.9, 0.05], [0.1; 2], Layer::Beam, 0.3, 9);
        self.ring(m, [r * 0.35, r * 0.7], [y(0.4), y(0.55)], IRON, 1.0, SIDES);
        self.ring(m, [r * 0.7, r * 0.7], [y(0.55), y(0.85)], IRON, 1.0, SIDES);
        self.ring(m, [r * 0.7, r * 0.8], [y(0.85), y(0.92)], IRON, 1.0, SIDES);
        let soup = Layer::Sight(Stuff::Slurry);
        self.ring(m, [r * 0.72, 0.02], [y(0.84); 2], soup, 1.0, SIDES);
        let own = Own::of(t);
        for a in [0.3_f32, 2.4, 4.5] {
            let (s, c) = a.sin_cos();
            let (foot, head) = (
                own.spot(c * r * 0.75, 0.0, s * r * 0.75),
                own.spot(c * r * 0.55, y(0.6), s * r * 0.55),
            );
            self.beam(foot, head, 0.08, IRON);
        }
    }

    pub(crate) fn cloths(&mut self, t: &Thing, n: u8) {
        let own = Own::of(t);
        let half = t.w / 2.0;
        for side in [-1.0, 1.0] {
            let m = [side * half, 0.0];
            self.oblong(&own, m, [0.07, 0.07], [0.0, t.high], Layer::Beam, 2.0);
        }
        let line = t.high - 0.12;
        self.beam(
            own.spot(-half, line, 0.0),
            own.spot(half, line, 0.0),
            0.04,
            Layer::Beam,
        );
        let part = t.w / 3.0;
        for (k, layer) in CLOTHS[usize::from(n % 3)].into_iter().enumerate() {
            let from = k as f32 * part - half + 0.2;
            // None of them hangs as low as the one beside it.
            let low = t.high * [0.22, 0.38, 0.28][(k + usize::from(n)) % 3];
            let (a, b) = (own.at(from, 0.0), own.at(from + part - 0.4, 0.0));
            self.wall(a, b, [low, line], layer, [1.0, 1.0], 0.96);
        }
    }

    pub(crate) fn anvil(&mut self, t: &Thing) {
        let own = Own::of(t);
        let (w, d, top) = (t.w / 2.0, t.d / 2.0, t.high);
        let block = [w * 0.6, d];
        self.oblong(
            &own,
            [0.0; 2],
            block,
            [0.0, top * 0.55],
            Layer::OldBark,
            1.0,
        );
        let neck = [top * 0.55, top * 0.78];
        self.oblong(&own, [0.0; 2], [w * 0.35, d * 0.5], neck, IRON, 1.0);
        let head = [top * 0.78, top];
        self.oblong(&own, [0.12 * w, 0.0], [w * 0.7, d * 0.7], head, IRON, 1.0);
        // Its horn.
        let horn = [top * 0.86, top];
        self.oblong(
            &own,
            [-0.78 * w, 0.0],
            [w * 0.22, d * 0.35],
            horn,
            IRON,
            1.0,
        );
    }

    /// A pedestal, and a stone with six sides that stands on its tip over it.
    pub(crate) fn fost_stone(&mut self, t: &Thing) {
        let (m, r) = ([t.x, t.z], t.w / 2.0);
        let y = |part: f32| t.high * part;
        self.ring(m, [r, r * 0.8], [0.0, y(0.08)], Layer::Stone, 1.0, 8);
        self.ring(m, [r * 0.8, r * 0.55], [y(0.08); 2], Layer::Stone, 1.0, 8);
        self.ring(m, [r * 0.55; 2], [y(0.08), y(0.4)], Layer::Stone, 1.0, 8);
        self.ring(m, [r * 0.8; 2], [y(0.4), y(0.46)], Layer::Stone, 1.0, 8);
        self.ring(m, [r * 0.8, 0.02], [y(0.46); 2], Layer::Stone, 1.0, 8);
        let stone = Layer::Sight(Stuff::Fost);
        self.ring(m, [0.02, r * 0.6], [y(0.47), y(0.66)], stone, 1.0, 6);
        self.ring(m, [r * 0.6; 2], [y(0.66), y(0.8)], stone, 1.0, 6);
        self.ring(m, [r * 0.6, 0.02], [y(0.8), t.high], stone, 1.0, 6);
    }

    /// A post with arms, and straw around it.
    pub(crate) fn dummy(&mut self, t: &Thing) {
        const SIDES: usize = 8;
        let own = Own::of(t);
        let (m, r) = ([t.x, t.z], t.w * 0.28);
        let y = |part: f32| t.high * part;
        self.oblong(
            &own,
            [0.0; 2],
            [0.06, 0.06],
            [0.0, y(0.4)],
            Layer::Beam,
            2.0,
        );
        self.ring(m, [r * 0.7, r], [y(0.35), y(0.5)], STRAW, 1.0, SIDES);
        self.ring(m, [r, r * 0.8], [y(0.5), y(0.76)], STRAW, 1.0, SIDES);
        self.ring(m, [r * 0.8, 0.05], [y(0.76), y(0.79)], STRAW, 1.0, SIDES);
        self.ring(
            m,
            [r * 0.5, r * 0.62],
            [y(0.79), y(0.88)],
            STRAW,
            1.0,
            SIDES,
        );
        self.ring(m, [r * 0.62, 0.03], [y(0.88), y(1.0)], STRAW, 1.0, SIDES);
        self.beam(
            own.spot(-t.w * 0.6, y(0.68), 0.0),
            own.spot(t.w * 0.6, y(0.68), 0.0),
            0.13,
            STRAW,
        );
    }
}

/// The nine emblems, twelve texels wide and high. A dot is the board, and every letter a colour of [`INKS`].
const EMBLEMS: [[&str; 12]; 9] = [
    // E1, cooking: a pot, and what rises from it.
    [
        "...w...w....",
        "....w...w...",
        "...w...w....",
        "............",
        ".kkkkkkkkkk.",
        "kkbbbbbbbbkk",
        "k.kkkkkkkk.k",
        "..kkkkkkkk..",
        "..kkkkkkkk..",
        "...kkkkkk...",
        "..r.oror.o..",
        "...ooroor...",
    ],
    // E2, tailoring: a needle and its thread.
    [
        "..........gg",
        ".........g.g",
        "........ggg.",
        ".......gg...",
        "rr....gg....",
        "r.rr.gg.....",
        "r...gg......",
        "r..ggrr.....",
        ".rgg...r....",
        ".gg....r....",
        ".g....r.....",
        "g..rrr......",
    ],
    // E3, construction: a wall with a trowel over it.
    [
        "bb..........",
        ".bb...ggg...",
        "..bbgggggg..",
        "...ggggggggg",
        "....gggggg..",
        "............",
        "rrr.rrrr.rrr",
        "rrr.rrrr.rrr",
        "............",
        "r.rrrr.rrrr.",
        "r.rrrr.rrrr.",
        "............",
    ],
    // E4, accounting: scales.
    [
        ".....oo.....",
        "oooooooooooo",
        ".o...oo...o.",
        "ooo..oo..ooo",
        "o.o..oo..o.o",
        "ooooo.oooooo",
        "ooo..oo..ooo",
        ".....oo.....",
        ".....oo.....",
        ".....oo.....",
        "...oooooo...",
        "..oooooooo..",
    ],
    // E5, history: an open book.
    [
        "............",
        ".bbbb..bbbb.",
        "bwwwwbbwwwwb",
        "bwkkwwwwkkwb",
        "bwwwwbbwwwwb",
        "bwkkwbbwkkwb",
        "bwwwwbbwwwwb",
        "bwkkwbbwkkwb",
        "bwwwwbbwwwwb",
        "bbbbwbbwbbbb",
        "....bbbb....",
        "............",
    ],
    // E6, blacksmithing: an anvil under a spark.
    [
        "......o.....",
        "...o.oro.o..",
        "....orwro...",
        "......o.....",
        "kkkkkkkkkkk.",
        ".kkkkkkkkkkk",
        "...kkkkkkk..",
        "....kkkkk...",
        ".....kkk....",
        "....kkkkk...",
        "..kkkkkkkkk.",
        "..kkkkkkkkk.",
    ],
    // E7, combat: two swords, crossed.
    [
        "g..........g",
        "gg........gg",
        ".gg......gg.",
        "..gg....gg..",
        "...gg..gg...",
        "....gggg....",
        ".....gg.....",
        "b...gggg...b",
        ".bbgg..ggbb.",
        "..bb....bb..",
        ".bb.b..b.bb.",
        "bb........bb",
    ],
    // E8, adventuring: a compass.
    [
        "....kkkk....",
        "..kkwwwwkk..",
        ".kwwwrrwwwk.",
        ".kwwwrrwwwk.",
        "kwwwwrrwwwwk",
        "kwwwrrrrwwwk",
        "kwwwggggwwwk",
        "kwwwwggwwwwk",
        ".kwwwggwwwk.",
        ".kwwwggwwwk.",
        "..kkwwwwkk..",
        "....kkkk....",
    ],
    // E9, Soul Energy: a stone that shines.
    [
        ".....t......",
        "t....t....t.",
        ".t..ttt..t..",
        "...ttwtt....",
        "..ttwwttt...",
        ".ttwwtttuu..",
        "tttttttuuut.",
        "..tttttuu...",
        "...tttuu....",
        ".t..tuu..t..",
        "t....u....t.",
        ".....t......",
    ],
];

fn ink(letter: char) -> Option<u32> {
    Some(match letter {
        'k' => 0x262b44,
        'w' => 0xffffff,
        'r' => 0xe43b44,
        'o' => 0xf77622,
        'b' => 0x733e39,
        'g' => 0x5a6988,
        't' => 0x2ce8f5,
        'u' => 0x0099db,
        _ => return None,
    })
}

fn emblem(p: &mut Page<'_>, n: usize) {
    let (left, top) = ((n % 2) as i32 * 16, (n % 4 / 2) as i32 * 16);
    // "Black with red corners" (the World Lore on Forway's style).
    p.block(left, top, left + 15, top + 15, 0x181425);
    for (x, y) in [(0, 0), (14, 0), (0, 14), (14, 14)] {
        p.block(left + x, top + y, left + x + 1, top + y + 1, 0xa22633);
    }
    p.block(left + 1, top + 1, left + 14, top + 14, 0xf6ecd4);
    for (y, row) in (0..).zip(EMBLEMS[n]) {
        for (x, letter) in (0..).zip(row.chars()) {
            if let Some(rgb) = ink(letter) {
                let (x, y) = (left + 2 + x, top + 2 + y);
                p.block(x, y, x, y, rgb);
            }
        }
    }
}

pub(crate) fn paint(on: &mut Draw<'_>) {
    for (k, stuff) in [Stuff::Signs, Stuff::MoreSigns, Stuff::LastSign]
        .into_iter()
        .enumerate()
    {
        on(Layer::Sight(stuff), &|p| {
            p.block(0, 0, 31, 31, 0xf6ecd4);
            for n in (k * 4)..(k * 4 + 4).min(EMBLEMS.len()) {
                emblem(p, n);
            }
        });
    }
    on(STRAW, &|p| {
        p.each(|x, y| {
            Some(match (x * 5 + y * 3) % 11 {
                _ if (y % 16) < 2 => 0x733e39,
                0 | 1 => 0xb8862f,
                2..=4 => 0xfee08a,
                _ => 0xe0b04c,
            })
        });
    });
}
