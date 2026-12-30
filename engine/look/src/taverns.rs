//! The signs of the taverns, what stands before their doors, and Ganyrami's Central Hut.

use crate::mesh::{Mesh, Own};
use crate::sights::Stuff;
use crate::textures::{Draw, Layer, Page};
use std::f32::consts::TAU;
use town::{Roof, Thing};

const BLACK: Layer = Layer::Sight(Stuff::Iron);
const STRAW: Layer = Layer::Roof(Roof::Straw);

impl Mesh {
    pub(crate) fn tavern_sign(&mut self, t: &Thing, n: u8) {
        let layer = Layer::Sight(match n {
            0..=3 => Stuff::Taverns,
            4..=7 => Stuff::MoreTaverns,
            8..=11 => Stuff::OtherTaverns,
            _ => Stuff::LastTaverns,
        });
        self.sign_of(t, layer, n % 4);
    }

    /// A tub that is black, on feet, and full of hot water.
    pub(crate) fn black_tub(&mut self, t: &Thing) {
        let own = Own::of(t);
        let (w, d) = (t.w / 2.0, t.d / 2.0);
        for (u, v) in [(-0.7, -0.7), (0.7, -0.7), (0.7, 0.7), (-0.7, 0.7)] {
            let foot = [u * w, v * d];
            self.oblong(&own, foot, [0.12, 0.12], [0.0, 0.2], Layer::Beam, 1.0);
        }
        let up = [0.18, t.high];
        self.oblong(&own, [0.0; 2], [w, d], up, BLACK, 1.0);
        let water = [t.high, t.high + 0.03];
        let spring = Layer::Sight(Stuff::Soap);
        self.oblong(&own, [0.0; 2], [w - 0.16, d - 0.16], water, spring, 1.0);
        for v in [-1.0, 1.0] {
            let rim = [0.0, v * (d - 0.06)];
            let up = [t.high, t.high + 0.12];
            self.oblong(&own, rim, [w, 0.1], up, BLACK, 1.0);
        }
        for u in [-1.0, 1.0] {
            let rim = [u * (w - 0.06), 0.0];
            let up = [t.high, t.high + 0.12];
            self.oblong(&own, rim, [0.1, d], up, BLACK, 1.0);
        }
    }

    /// A round table with a cloth, cups, and a cake in the middle.
    pub(crate) fn tea_table(&mut self, t: &Thing) {
        let (m, r) = ([t.x, t.z], t.w / 2.0);
        let top = t.high * 0.84;
        self.ring(m, [0.3, 0.09], [0.0, 0.12], Layer::Beam, 0.4, 8);
        self.ring(m, [0.09, 0.09], [0.12, top], Layer::Beam, 0.4, 6);
        self.ring(m, [r * 1.04, r], [top * 0.72, top], Layer::Cloth, 0.6, 10);
        self.ring(m, [r, 0.02], [top; 2], Layer::Cloth, 0.6, 10);
        let cake = Layer::Sight(Stuff::PinkSkin);
        self.ring(m, [0.24, 0.24], [top, top + 0.2], cake, 0.4, 8);
        self.ring(m, [0.24, 0.02], [top + 0.2; 2], cake, 0.4, 8);
        for k in 0..4u8 {
            let (s, c) = (TAU * (f32::from(k) + 0.4) / 4.0).sin_cos();
            let p = [m[0] + c * r * 0.68, m[1] + s * r * 0.68];
            self.ring(p, [0.05, 0.09], [top, top + 0.1], Layer::Stone, 0.4, 6);
        }
    }

    /// A fish that is longer than who caught it, head down in no way: it hangs on its side from two ropes.
    pub(crate) fn great_fish(&mut self, t: &Thing) {
        let own = Own::of(t);
        let w = t.w / 2.0;
        for side in [-1.0, 1.0] {
            let post = [side * (w - 0.14), 0.0];
            self.oblong(&own, post, [0.14, 0.14], [0.0, t.high], Layer::Beam, 1.0);
        }
        let bar = [t.high - 0.24, t.high];
        self.oblong(&own, [0.0; 2], [w + 0.2, 0.14], bar, Layer::Beam, 1.0);
        for u in [-0.4, 0.42] {
            let (low, high) = (own.spot(u * w, 2.4, 0.0), own.spot(u * w, t.high, 0.0));
            self.beam(low, high, 0.06, Layer::Cloth);
        }
        // It looks to the way in, seen from the street.
        let (a, b) = (own.at(w * 0.88, 0.0), own.at(-w * 0.88, 0.0));
        let fish = Layer::Sight(Stuff::GreatFish);
        self.wall(a, b, [0.75, 0.75 + w * 0.88], fish, [1.0, 1.0], 1.0);
    }

    /// A stone as large as a wagon.
    pub(crate) fn boulder(&mut self, t: &Thing) {
        let (m, r) = ([t.x, t.z], t.w / 2.0);
        let y = |part: f32| t.high * part;
        self.ring(m, [r * 0.86, r], [0.0, y(0.35)], Layer::Stone, 0.7, 7);
        self.ring(m, [r, r * 0.72], [y(0.35), y(0.8)], Layer::Stone, 0.7, 7);
        self.ring(m, [r * 0.72, 0.1], [y(0.8), y(1.0)], Layer::Stone, 0.7, 7);
    }

    /// A roof of straw as high as a house, open at its top for the smoke, on a ring of posts. Low walls of planks
    /// stand between some of them.
    pub(crate) fn central_hut(&mut self, t: &Thing) {
        const POSTS: u8 = 12;
        const EAVES: f32 = 3.4;
        let own = Own::of(t);
        let r = t.w / 2.0;
        let on = |k: f32, r: f32| {
            let (s, c) = (TAU * k / f32::from(POSTS)).sin_cos();
            [c * r, s * r]
        };
        let posts = r * 0.88;
        for k in 0..POSTS {
            let at = f32::from(k) + 0.5;
            let p = on(at, posts);
            let (foot, head) = (own.spot(p[0], 0.0, p[1]), own.spot(p[0], EAVES + 0.9, p[1]));
            self.beam(foot, head, 0.42, Layer::OldBark);
            // The way in is in front, and another one is at the back.
            if matches!(k, 0..=1 | 3..=4 | 6..=7 | 9..=10) {
                let q = on(at + 1.0, posts);
                let (a, b) = (own.at(p[0], p[1]), own.at(q[0], q[1]));
                self.wall(a, b, [0.0, 1.2], Layer::Boards, [3.0, 1.0], 0.9);
            }
            // The beams of the roof, which one sees from inside.
            let top = on(at, r * 0.16);
            let (low, high) = (
                own.spot(p[0], EAVES + 0.5, p[1]),
                own.spot(top[0], t.high - 0.5, top[1]),
            );
            self.beam(low, high, 0.24, Layer::OldBark);
        }
        let m = [t.x, t.z];
        // Three rounds of straw, each over the one below.
        let steps = [(1.0, 0.0), (0.72, 0.36), (0.44, 0.7), (0.15, 1.0)];
        for (n, pair) in steps.windows(2).enumerate() {
            let [(r0, y0), (r1, y1)] = [pair[0], pair[1]];
            let y = |part: f32| EAVES + (t.high - EAVES) * part;
            let over = if n == 0 { 0.0 } else { 0.5 };
            let up = [y(y0) - over, y(y1)];
            self.ring(m, [r * r0 + over, r * r1], up, STRAW, 0.35, 24);
        }
        // A collar at the top, so that no rain falls in beside the smoke.
        let collar = [t.high - 0.1, t.high + 0.5];
        self.ring(m, [r * 0.17, r * 0.17], collar, Layer::Beam, 0.5, 12);
    }
}

/// One of the four pictures of a texture, with a board of its own colour.
struct Board<'a, 'b> {
    p: &'a mut Page<'b>,
    at: [i32; 2],
}

impl Board<'_, '_> {
    fn new<'a, 'b>(p: &'a mut Page<'b>, n: i32, back: u32) -> Board<'a, 'b> {
        let at = [n % 2 * 16, n / 2 * 16];
        let mut board = Board { p, at };
        board.block([0, 0, 15, 15], 0x733e39);
        board.block([1, 1, 14, 14], back);
        board
    }

    fn block(&mut self, [x0, y0, x1, y1]: [i32; 4], c: u32) {
        let [x, y] = self.at;
        self.p.block(x + x0, y + y0, x + x1, y + y1, c);
    }

    fn dots(&mut self, dots: &[[i32; 2]], c: u32) {
        for [x, y] in dots {
            self.block([*x, *y, *x, *y], c);
        }
    }

    /// Rows of a picture from the third texel on, a letter for each colour. A full stop is the board.
    fn rows(&mut self, rows: &[&str], colours: &[(char, u32)]) {
        for (y, row) in (0..).zip(rows) {
            for (x, letter) in (0..).zip(row.chars()) {
                if let Some((_, c)) = colours.iter().find(|(l, _)| *l == letter) {
                    self.dots(&[[2 + x, 2 + y]], *c);
                }
            }
        }
    }
}

const CREAM: u32 = 0xf6ecd4;
const NIGHT: u32 = 0x3a4466;
const GREEN: u32 = 0x265c42;
const DARK: u32 = 0x181425;
const WHITE: u32 = 0xffffff;
const GOLD: u32 = 0xfeae34;
const RED: u32 = 0xe43b44;
const GREY: u32 = 0x8b9bb4;

pub(crate) fn paint(on: &mut Draw<'_>) {
    on(Layer::Sight(Stuff::Taverns), &|p| {
        // A fist, and what broke.
        Board::new(p, 0, GREEN).rows(
            &[
                "....R..R....",
                ".R...RR...R.",
                "............",
                "..HH.HH.HH..",
                ".HHhHHhHHhH.",
                ".HHhHHhHHhHH",
                ".HHhHHhHHhHH",
                ".HHHHHHHHHHH",
                ".HHHHHHHHHh.",
                "..HHHHHHHh..",
                "..BBBBBBBB..",
                "..BBBBBBBB..",
            ],
            &[
                ('H', 0xe8b796),
                ('h', 0xb86f50),
                ('R', RED),
                ('B', 0x733e39),
            ],
        );
        Board::new(p, 1, CREAM).rows(
            &[
                "...g...g....",
                "....g...g...",
                "...g...g....",
                "............",
                "DDDDDDDDDDDD",
                "DWWWWWWWWWWD",
                ".DDDDDDDDDD.",
                ".DDDDDDDDDD.",
                ".DDDDDDDDDD.",
                "..DDDDDDDD..",
                "..G......G..",
                "............",
            ],
            &[('D', DARK), ('W', 0x4fa4d8), ('g', GREY), ('G', GOLD)],
        );
        // A trunk with a face, and a fork.
        Board::new(p, 2, GOLD).rows(
            &[
                ".LLLLL..F.F.",
                "LLLLLLL.F.F.",
                ".LLLLL..FFF.",
                "..TTT....F..",
                ".TTTTT...F..",
                ".TETET...F..",
                ".TTTTT...F..",
                ".TEEET...F..",
                ".TTTTT...F..",
                ".TTTTT...F..",
                ".TT.TT...F..",
                "............",
            ],
            &[
                ('L', 0x3e8948),
                ('T', 0x733e39),
                ('E', DARK),
                ('F', 0x5a6988),
            ],
        );
        Board::new(p, 3, 0x9ad4f0).rows(
            &[
                "...w..w..w..",
                "...w..w..w..",
                "......w.....",
                "...GGGGGG...",
                "..GGWGGGGG..",
                ".GGWGGGGGGS.",
                ".GGGGGGGGSS.",
                "..GGGGGGSS..",
                "...GGSSSS...",
                "............",
                ".B..B...B..B",
                "BBBBBBBBBBBB",
            ],
            &[
                ('w', WHITE),
                ('G', 0x8b9bb4),
                ('W', 0xc0cbdc),
                ('S', 0x5a6988),
                ('B', 0x733e39),
            ],
        );
    });
    on(Layer::Sight(Stuff::MoreTaverns), &|p| {
        // The World Lore draws a Wozen with red fur, black spots and a white muzzle (Fauna.md).
        Board::new(p, 0, CREAM).rows(
            &[
                "D..........D",
                "DD........DD",
                "DRD......DRD",
                "DRRRRRRRRRRD",
                ".RRRDRRDRRR.",
                ".DRDRRRRDRD.",
                ".RDRRRRRRDR.",
                ".DRDWWWWDRD.",
                "..RWWWWWWR..",
                "...WWDDWW...",
                "....WWWW....",
                ".....PP.....",
            ],
            &[('D', DARK), ('R', 0xc8322e), ('W', WHITE), ('P', 0xf6757a)],
        );
        Board::new(p, 1, 0xf6a8b8).rows(
            &[
                "....w..w....",
                "...w..w.....",
                "....w..w....",
                "............",
                ".WWWWWWWW...",
                ".WWWWWWWWWW.",
                ".WPWWPWWW.W.",
                ".WWWWWWWW.W.",
                "..WWWWWWWW..",
                "...WWWWW....",
                ".GGGGGGGGGG.",
                "............",
            ],
            &[('w', CREAM), ('W', WHITE), ('P', RED), ('G', 0x68b0d8)],
        );
        // A Bagarisa has tusks and a brown pelt. This one has no pelt.
        Board::new(p, 2, NIGHT).rows(
            &[
                "............",
                "..E......E..",
                "..EPPPPPPE..",
                "..PPPPPPPP..",
                "..PDPPPPDP..",
                "..PPPPPPPP..",
                "T.PPSSSSPP.T",
                "T.PPSDSDPP.T",
                "TT.PSSSSP.TT",
                ".TT.PPPP.TT.",
                "............",
                "............",
            ],
            &[
                ('P', 0xf0a8a0),
                ('E', 0xc97a78),
                ('D', DARK),
                ('S', 0xe08a88),
                ('T', WHITE),
            ],
        );
        Board::new(p, 3, 0x124e89).rows(
            &[
                "............",
                "......F.....",
                "....SSSSS..F",
                "..SSSSSSSSFF",
                ".SDSSsSsSSF.",
                "SSSSSSSSSSF.",
                ".SSSSsSsSSF.",
                "..SSSSSSSSFF",
                "....SSSSS..F",
                "......F.....",
                "............",
                ".mm.........",
            ],
            &[
                ('S', 0x8bd8e8),
                ('s', 0x4fa4d8),
                ('F', 0x4fa4d8),
                ('D', DARK),
                ('m', WHITE),
            ],
        );
    });
    on(Layer::Sight(Stuff::OtherTaverns), &|p| {
        // One across the other.
        Board::new(p, 0, CREAM).rows(
            &[
                "BB........gg",
                "BBB......ggg",
                ".BB.....ggg.",
                "..GG...ww...",
                "...GG.ww....",
                "....GGw.....",
                "....wGG.....",
                "...ww.GG....",
                "..ww...GG...",
                "GGw.....GG..",
                "GGG......GG.",
                ".GG.......G.",
            ],
            &[
                ('B', 0xb86f50),
                ('G', 0x5a6988),
                ('g', GREY),
                ('w', 0x733e39),
            ],
        );
        Board::new(p, 1, GREEN).rows(
            &[
                ".....WWWW...",
                "....WWWWWW..",
                "....MMMMMMM.",
                "....MmMmM.M.",
                "....MmMmMMM.",
                "....MMMMM...",
                ".........SSS",
                ".........SSS",
                "......SSSSSS",
                "......SSSSSS",
                "...SSSSSSSSS",
                "SSSSSSSSSSSS",
            ],
            &[('W', WHITE), ('M', GOLD), ('m', 0xc87a20), ('S', GREY)],
        );
        // A mug as old as the bar, and a fork, because it only opens for dinner.
        Board::new(p, 2, 0x733e39).rows(
            &[
                ".WWWWW...F.F",
                "WWWWWWW..F.F",
                "GGGGGGG..FFF",
                "GgGGgGGGG.F.",
                "GgGGgGG.G.F.",
                "GgGGgGG.G.F.",
                "GgGGgGG.G.F.",
                "GgGGgGGGG.F.",
                "GGGGGGG...F.",
                "GGGGGGG...F.",
                "............",
                "............",
            ],
            &[('W', WHITE), ('G', GOLD), ('g', 0xc87a20), ('F', 0xc0cbdc)],
        );
        Board::new(p, 3, NIGHT).rows(
            &[
                "..YY....z...",
                ".YY.........",
                ".YY...z...z.",
                "..YY........",
                "............",
                "B...........",
                "BWW.........",
                "BWWRRRRRRRRB",
                "BRRRRRRRRRRB",
                "BBBBBBBBBBBB",
                "B..........B",
                "............",
            ],
            &[
                ('Y', GOLD),
                ('z', WHITE),
                ('B', 0xb86f50),
                ('W', WHITE),
                ('R', RED),
            ],
        );
    });
    on(Layer::Sight(Stuff::LastTaverns), &|p| {
        // First the coin, then the mug.
        Board::new(p, 0, 0x9e2835).rows(
            &[
                "............",
                "............",
                ".GGG...WWW..",
                "GGGGG..WWW..",
                "GgggG..MMMM.",
                "GgggG..MMM.M",
                "GgggG..MMM.M",
                "GGGGG..MMMM.",
                ".GGG...MMM..",
                "............",
                "....WWW.....",
                ".....W......",
            ],
            &[('G', GOLD), ('g', 0xa5714c), ('W', WHITE), ('M', 0xf0c078)],
        );
        // The World Lore draws the Cruros dark, with a green crest and a pale belly (Races.md).
        Board::new(p, 1, CREAM).rows(
            &[
                ".....gg.g...",
                "...gggggg.g.",
                "..KKKKggggg.",
                ".KKKKKKgggg.",
                ".KWDKKKKggg.",
                "KKKKKKKKKgg.",
                "KDKKKKKKKg..",
                "KKKKKKKKK...",
                ".WWWWKKKK...",
                "....WWKKKK..",
                "....WWKKKK..",
                "...WWWWKKKK.",
            ],
            &[
                ('g', 0x3e9948),
                ('K', 0x4a5040),
                ('W', 0xe0d8c0),
                ('D', DARK),
            ],
        );
    });
    on(Layer::Sight(Stuff::GreatFish), &|p| {
        p.each(|x, y| {
            let (u, v) = ((x as f32 - 13.0) / 13.5, (y as f32 - 15.5) / 11.0);
            let body = u * u + v * v < 1.0 && x < 25;
            let tail = x >= 23 && (y - 16).abs() <= (x - 22) + 2;
            let fin = (10..17).contains(&x) && (1..6).contains(&y) && y > 14 - x;
            if !(body || tail || fin) {
                return None;
            }
            Some(match (x, y) {
                (4..=5, 12..=13) => DARK,
                (0..=3, 18) => 0x2a5a78,
                _ if tail || fin => 0x3a7ca0,
                _ if x == 9 && (9..23).contains(&y) => 0x3a7ca0,
                _ if v > 0.35 => 0xd8eef0,
                _ if (x + y) % 4 == 0 && x > 9 => 0x4f9cc0,
                _ => 0x68b8d8,
            })
        });
    });
}
