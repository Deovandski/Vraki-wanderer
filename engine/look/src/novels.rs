//! What the pictures of volumes 1 to 3, by Mitsukiven and Feiourm, show in Sanbi Castle: cabinets, chairs, paintings.
//!
//! Where each of them stands, how large it is and which colour it mostly has is the Atlas's (`models/places/`). The rest is
//! read from those pictures, in large dots, until the Atlas has words or models for it.

use crate::pieces::{Bench, DARK, EMBERS, FOST, METAL, WHITE, WOOD, by};
use town::{Look, Thing};

const GOLD: [u8; 3] = [0xd9, 0xa4, 0x41];
const RED: [u8; 3] = [0xb0, 0x2c, 0x3a];
const BLUE: [u8; 3] = [0x2f, 0x4f, 0xc4];
const PAPER: [u8; 3] = [0xe6, 0xdf, 0xcc];

/// Rows of dots from the top down, and what each letter is.
struct Art<'a> {
    rows: &'a [&'a str],
    ground: [u8; 3],
    paints: &'a [(char, [u8; 3])],
}

const COEMA: &[&str] = &[
    "................",
    ".....yyyyyy.....",
    "....yyyyyyyy....",
    "...bbyyyyyyyw...",
    "...bbyyyyyyyy...",
    "...bbsssssyyy...",
    "...bssssssyyy...",
    "...ysgssgsyyy...",
    "...yssssssyyy...",
    "...yyssrrsyyyy..",
    "...yy.ssss.yyy..",
    "....y..ss..yyy..",
    "......bbbb..yy..",
    "....ssssssss.y..",
    "...ssssssssss...",
    "..bbssssssssbb..",
    "..bbbbssssbbbb..",
    "..sbbbbbbbbbbs..",
    "..s.bbbbbbbb.s..",
    "..s..YYbbYY..s..",
];
const CAPPED: &[&str] = &[
    "................",
    ".....bbbbbb.....",
    "....bbwbbwbb....",
    "...bbbbbbbbbb...",
    "...yyyyyyyyyy...",
    "..yyyyyyyyyyyy..",
    "..yyysssssyyyy..",
    "..yysssssssyyy..",
    "..yysddsddsyyy..",
    "..yyysssssyyyy..",
    "...yyssrrsyyy...",
    "....y.ssss.y....",
    ".......ss.......",
    "......bbbb......",
    "....bbssssbb....",
    "...bbbssssbbb...",
    "..bbbbbbbbbbbb..",
    "..bb.bbbbbb.bb..",
    "..ss.YYbbYY.ss..",
    "..ss.YYbbYY.ss..",
];
const OLDEST: &[&str] = &[
    "................",
    "................",
    ".....hhhhhh.....",
    "....hhhhhhhh....",
    "...hhhhhhhhhh...",
    "...hhhsssshhh...",
    "...hhsssssshh...",
    "...hhsdssdshh...",
    "...hhsssssshh...",
    "..hhhssddsshhh..",
    "..hh.ssssss.hh..",
    "..hhh.ssss.hhh..",
    ".......ss.......",
    ".....kkdkkk.....",
    "....kkwwwwkk....",
    "...kkkwkwkkkk...",
    "..kkkkwwwwkkkk..",
    "..kkkkwkwkkkkk..",
    "..kkkkwwwwkkkk..",
    "..kkkkwwwwkkkk..",
];
/// The two boys, Neferteri, Eori and the one with the long tail of hair. The picture shows no more of it.
const FAMILY: &[&str] = &[
    "..............................",
    "..................r...........",
    ".................kkk..........",
    ".........kkkk....kkkkk........",
    "........kkkkkk..kkkkkkk.......",
    "........kttttk..kksssskk......",
    "........kttttk..kksssskk......",
    "........kttttk...kssssk.......",
    "........kkttkk....ssss........",
    "..kkkk..kkYYkk..bbbssbbb......",
    ".kkkkkk.YYYYYY.bbnbbbbnbb.....",
    ".kssssk.YYYYYYpppnnbbnnbb.....",
    ".kssssk.bYYYYpppppnnnnnbb.....",
    "..ssss.kkkkbbpssssnnnnnbb.....",
    "..bbbbkkkkkkbpsssspnnnnbb.....",
    ".bbbbbkssssbbppsspnnnnnbb.....",
    ".bbbbbkssssbbpbbbbpnnnnbb.....",
    ".bbbbb.ssssbbbbbbbbnnnnbb.....",
    ".bbbbbYYYYYYbbbbbbbnnnnss.....",
    ".bbbbbYYYYYYbbbbbbbnnnnbb.....",
];
/// The middle of the Interactive World Map, from the Blood Lakes down to Triangle: every dot is the most there is under it.
const WORLD: &[&str] = &[
    "mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmr",
    "mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmgg",
    "m.......mmmmmmmppppppmmmmmmmmmmmmmgg",
    "m......mmmpppppppppppppppppppprrrrgg",
    "mm....pppppp.pppppppppppppppppprrrgg",
    "mm....ppppp...pppgggppppppppppprrggg",
    "mm...ppppp..g.gmg.ggpppppppppppggggg",
    "m....pppp..ggggmg..ppppppppppppggggg",
    ".....pppp..ggggmppppppppmmpprpgggggg",
    ".....pppp.gggggppppppppmmmgggggggggg",
    "mm...mmp..ggpppppppppmmmmmgggggggggg",
    "mm...mmppppppppppppmmmmmmgg.gggggggg",
    "mmmmmmmppppppppprrmmmmmmggg...gggggg",
    "mmmmmmmmppppppmmrmmmmmmggggg..gggggg",
    "mmmmmmmmmpppmmmmmmggmmgggggggggggggg",
    "gmmmmmmmmmmmmmmmmgggggggggggggggggg.",
    "gmmmmmmmmmmmmmmmmgggggggggggggggg...",
    "ggmmmmmmmmmmmmmmgggggggggggg..gg....",
    "gggmmmmmmmmmmmmgggggggggggg.........",
    "gggggggggggmmmmgggggggggggg.........",
    "gggggggggg......gggggggggg..........",
    "gggggggg........ggggggggg...........",
    "gggg.g...............gg.............",
    "gggg..................gg............",
    "ggg..................ggg............",
    "g..................mgggg..mm....mmmm",
    "...................gggg...mmmm.mmmmm",
    "..................ggg......mmmmmmmmm",
    "..................ggg......mmmmmmmmm",
    "..................ggg......mmmmmmmmm",
    "................gggg.......mmmmmmmrr",
    "r...............ggg.........mmmmmmrr",
    "...............gggg.........mmmmmmmm",
    "...............ggg...........mmmmmmm",
    "...............gg..............mmmmm",
    "...............g.................mmm",
    "....................................",
    "....................................",
    "....................................",
    "....................................",
];
const PLAN: &[&str] = &[
    "......................",
    "..k...................",
    "..kcccc...............",
    "..kkccccccc...........",
    "..k.kkcccccccc........",
    "..k..kkkccccccck......",
    "..k..k..kkkccccck.....",
    "..kk.k..k..kkkcckk....",
    "...k.k..k..k..kkkkk...",
    "kkkkkkkkkkkkkkk..k....",
    "...k..k.k..k...kk.....",
    "...k..k.kbbk...k......",
    "...kk..kbbbbk..k......",
    "....k..kbbbbk.k.......",
    "....k...bbbb..k.......",
    "kk..kk..kbb..k........",
    ".kkkkkkkkkkkkk........",
    "...k...kk....kk.......",
    "..kk....kk....kkk.....",
    ".kk......kk.....kk....",
    "kk........kkk.....k...",
    "............kkk...kk..",
    "......................",
    "..kkk.kk.....k.kkk....",
    "......................",
    "..kk.kkkk....kk.k.....",
    "......................",
    "......................",
];

const HAIR: [u8; 3] = [0xe8, 0xcf, 0x7a];
const SKIN: [u8; 3] = [0xf0, 0xc8, 0xa4];
const PORTRAIT: &[(char, [u8; 3])] = &[
    ('y', HAIR),
    ('b', BLUE),
    ('s', SKIN),
    ('Y', [0xe0, 0xb4, 0x48]),
    ('g', [0x3f, 0x8a, 0x4c]),
    ('r', [0xc0, 0x4a, 0x4a]),
    ('d', DARK),
    ('w', WHITE),
];

/// The dots of a painting, its frame, and how wide that is.
fn art(look: Look) -> Option<(Art<'static>, [u8; 3], f32)> {
    let grey = [0x9a, 0x9a, 0xa0];
    let (rows, ground, paints, frame, rim): (_, _, &[_], _, f32) = match look {
        Look::Coema => (COEMA, grey, PORTRAIT, GOLD, 0.06),
        Look::CappedKingMaid => (CAPPED, grey, PORTRAIT, GOLD, 0.06),
        Look::OldKingMaid => {
            let paints = &[
                ('h', [0xd2, 0xd2, 0xd4]),
                ('s', [0xec, 0xec, 0xec]),
                ('d', [0x44, 0x44, 0x48]),
                ('k', [0x56, 0x56, 0x5a]),
                ('w', [0xf8, 0xf8, 0xf8]),
            ];
            (OLDEST, grey, paints, GOLD, 0.06)
        }
        Look::Family => {
            let paints = &[
                ('k', [0x34, 0x32, 0x52]),
                ('s', SKIN),
                ('t', [0xa8, 0x74, 0x4c]),
                ('Y', [0xdc, 0xc0, 0x4c]),
                ('b', [0x34, 0x44, 0x90]),
                ('n', [0x80, 0x5a, 0x40]),
                ('p', [0x84, 0x3c, 0x9c]),
                ('r', RED),
            ];
            (FAMILY, [0xe4, 0xe4, 0xee], paints, [0x38, 0x52, 0xb4], 0.13)
        }
        Look::WorldMap => {
            let paints = &[
                ('g', [0x4c, 0x74, 0x3c]),
                ('m', [0x7a, 0x9a, 0x58]),
                ('p', [0xb8, 0x4c, 0x84]),
                ('r', [0x7c, 0x70, 0x5c]),
            ];
            (WORLD, [0x2c, 0x40, 0x60], paints, DARK, 0.03)
        }
        Look::CityPlan => {
            let paints = &[
                ('k', DARK),
                ('c', [0x30, 0xa8, 0xdc]),
                ('b', [0x38, 0x78, 0xc8]),
            ];
            (PLAN, [0xf4, 0xf4, 0xf4], paints, [0xe0, 0xe2, 0xe6], 0.03)
        }
        _ => return None,
    };
    let art = Art {
        rows,
        ground,
        paints,
    };
    Some((art, frame, rim))
}

/// Draws it, if it has a look of its own.
pub(crate) fn drawn(b: &mut Bench<'_>, t: &Thing, look: Look, c: [u8; 3]) -> bool {
    let (w, d, high) = (t.w / 2.0, t.d / 2.0, t.high);
    let (dark, pale) = (by(c, 0.72), by(c, 1.2));
    if let Some((art, frame, rim)) = art(look) {
        b.block([0.0; 2], [w, d], [0.0, high], frame);
        let inner = [w - rim, rim, high - rim];
        b.dots(inner, -d - 0.01, [1, 1], |_, _| Some(art.ground));
        let size = [art.rows[0].len(), art.rows.len()];
        b.dots(inner, -d - 0.02, size, |x, y| {
            let dot = art.rows[y].as_bytes()[x] as char;
            art.paints.iter().find(|p| p.0 == dot).map(|p| p.1)
        });
        return true;
    }
    match look {
        Look::Drawers => {
            b.block([0.0; 2], [w, d], [0.0, high], c);
            let across = (t.w / 0.3).round().max(1.0) as usize;
            let up = (high / 0.26).round().max(1.0) as usize;
            let (wide, tall) = ((t.w - 0.16) / across as f32, (high - 0.2) / up as f32);
            for (x, y) in (0..up).flat_map(|y| (0..across).map(move |x| (x, y))) {
                let u = (x as f32 + 0.5) * wide - w + 0.08;
                let y = 0.1 + y as f32 * tall;
                let front = [u, wide / 2.0 - 0.03];
                b.front(
                    front,
                    [y + 0.025, y + tall - 0.025],
                    -d - 0.01,
                    [0xcc, 0xa6, 0x7e],
                );
                let m = y + tall / 2.0;
                b.front(
                    [u, 0.018],
                    [m - 0.018, m + 0.018],
                    -d - 0.025,
                    [0x6a, 0x34, 0x30],
                );
            }
        }
        Look::Bottles => {
            // Closed below the top of the bar, and open arches over it.
            let sill = high * 0.36;
            b.block([0.0; 2], [w, d], [0.0, sill], c);
            b.block([0.0, d - 0.03], [w, 0.03], [sill, high], by(c, 0.6));
            let arches = (t.w / 1.15).round().max(1.0) as usize;
            let wide = t.w / arches as f32;
            let top = high - 0.14;
            b.block([0.0; 2], [w, d], [top, high], c);
            let middle = (sill + top) / 2.0;
            b.block(
                [0.0, 0.03],
                [w - 0.02, d - 0.03],
                [middle, middle + 0.05],
                dark,
            );
            for n in 0..=arches {
                let u = (n as f32 * wide - w).clamp(0.06 - w, w - 0.06);
                b.block([u, 0.0], [0.06, d], [sill, top], c);
            }
            for n in 0..arches {
                let u = (n as f32 + 0.5) * wide - w;
                // The corners of the arch, in three steps.
                for (step, part) in [0.36, 0.2, 0.09].into_iter().enumerate() {
                    let y = top - 0.07 * (step + 1) as f32;
                    for side in [-1.0, 1.0] {
                        let half = wide * part / 2.0;
                        let m = u + side * (wide / 2.0 - half);
                        b.front([m, half], [y, y + 0.07], 0.004 - d, c);
                    }
                }
                let glass = [
                    [0xd8, 0x8c, 0xc0],
                    [0x8a, 0x62, 0xb4],
                    [0xf0, 0xe4, 0xd4],
                    [0x4c, 0x90, 0x60],
                    [0xe0, 0xa4, 0xc8],
                    [0x4a, 0x5a, 0xa0],
                    [0xb4, 0x74, 0xa8],
                ];
                let count = ((wide - 0.2) / 0.13).floor() as usize;
                for (row, y) in [sill, middle + 0.05].into_iter().enumerate() {
                    for k in 0..count {
                        let pick = (k * 5 + row * 3 + n * 4) % glass.len();
                        let u = u + (k as f32 + 0.5 - count as f32 / 2.0) * 0.13;
                        let tall = 0.2 + 0.03 * (pick % 4) as f32;
                        b.block([u, -0.03], [0.045, 0.045], [y, y + tall], glass[pick]);
                        let neck = [y + tall, y + tall + 0.1];
                        b.block([u, -0.03], [0.016, 0.016], neck, by(glass[pick], 0.85));
                    }
                }
            }
        }
        Look::RedSeat => {
            let seat = (high * 0.45).min(0.5);
            b.block([0.0; 2], [w, d], [seat - 0.09, seat - 0.04], c);
            b.block(
                [0.0, -0.01],
                [w - 0.02, d - 0.02],
                [seat - 0.04, seat + 0.02],
                RED,
            );
            b.legs([w, d], seat - 0.09, 0.03, c);
            b.block([0.0, d - 0.03], [w, 0.03], [seat, high], c);
            b.front([0.0, w - 0.05], [seat + 0.05, high - 0.06], d - 0.065, RED);
        }
        Look::Tufted => {
            let seat = (high * 0.36).min(0.55);
            b.block([0.0, -0.02], [w, d - 0.02], [seat - 0.14, seat], pale);
            b.legs([w, d], seat - 0.14, 0.04, WOOD);
            b.block([0.0, d - 0.06], [w, 0.06], [seat - 0.1, high], c);
            for (x, y) in (0..5).flat_map(|y| (0..3).map(move |x| (x, y))) {
                // Buttons, in every other row between those of the last.
                let u = (x as f32 - 1.0 + 0.25 * (y % 2 * 2) as f32 - 0.25) * w * 0.6;
                let up = seat + (y as f32 + 0.7) / 5.2 * (high - seat);
                b.front([u, 0.022], [up - 0.022, up + 0.022], d - 0.13, by(c, 0.55));
            }
            for u in [-1.0, 1.0] {
                b.block([u * (w - 0.05), 0.0], [0.05, d], [seat, seat + 0.2], c);
            }
        }
        Look::GoldRim => {
            let seat = high * 0.42;
            b.block([0.0, -0.02], [w, d - 0.02], [seat - 0.1, seat - 0.04], GOLD);
            b.legs([w, d], seat - 0.1, 0.05, GOLD);
            b.block(
                [0.0, -0.03],
                [w - 0.06, d - 0.05],
                [seat - 0.04, seat + 0.06],
                pale,
            );
            b.block([0.0, d - 0.07], [w - 0.08, 0.05], [seat, high - 0.08], c);
            // Waves of gold along the top and down the sides, highest in the middle.
            let waves = (t.w / 0.16).round() as i32;
            for n in 0..waves {
                let u = (n as f32 + 0.5) / waves as f32 * 2.0 - 1.0;
                let rise = 0.1 * (1.0 - u * u) + if n % 2 == 0 { 0.03 } else { 0.0 };
                let up = [high - 0.2 + rise * 0.9, high - 0.1 + rise];
                b.block([u * (w - 0.08), d - 0.07], [0.09, 0.07], up, GOLD);
            }
            for u in [-1.0, 1.0] {
                b.block(
                    [u * (w - 0.05), d - 0.07],
                    [0.05, 0.07],
                    [seat, high - 0.12],
                    GOLD,
                );
                b.block(
                    [u * (w - 0.05), 0.0],
                    [0.05, d],
                    [seat + 0.18, seat + 0.25],
                    GOLD,
                );
                b.block(
                    [u * (w - 0.05), 0.03 - d],
                    [0.04, 0.03],
                    [seat, seat + 0.2],
                    GOLD,
                );
            }
            for n in -3..=3 {
                let m = (seat + high) / 2.0;
                let up = m + if n % 2 == 0 { 0.1 } else { -0.05 };
                let at = [n as f32 * w * 0.24, 0.02];
                b.front(at, [up - 0.02, up + 0.02], d - 0.13, by(c, 0.55));
            }
        }
        Look::Binders => {
            b.block([0.0; 2], [w, 0.01], [0.0, high], dark);
            for u in [-1.0, 1.0] {
                b.block([u * (w - 0.025), 0.0], [0.025, d], [0.0, high], c);
            }
            let boards = (high / 0.44).round().max(2.0) as usize;
            let step = high / boards as f32;
            let covers = [
                [0xa0, 0xa0, 0x34],
                RED,
                [0x34, 0x34, 0x3c],
                BLUE,
                [0x2c, 0x3c, 0x9c],
            ];
            for n in 0..=boards {
                let y = (n as f32 * step - 0.03).max(0.0);
                b.block([0.0; 2], [w - 0.04, d], [y, y + 0.03], c);
            }
            for n in 0..boards {
                let y = n as f32 * step;
                let count = ((t.w - 0.12) / 0.1).floor() as usize;
                for k in (0..count).filter(|k| (k * 5 + n * 3) % 17 != 0) {
                    let u = (k as f32 + 0.5 - count as f32 / 2.0) * 0.1;
                    let up = [y, y + step * 0.8];
                    b.block(
                        [u, 0.02 - d / 2.0],
                        [0.042, d / 2.0 - 0.03],
                        up,
                        covers[n % 5],
                    );
                    let label = [y + step * 0.42, y + step * 0.68];
                    b.front([u, 0.026], label, -d + 0.045, PAPER);
                }
                let boxes = (t.w / 0.48).floor() as usize;
                for k in 0..boxes {
                    let u = (k as f32 + 0.5 - boxes as f32 / 2.0) * 0.48;
                    let back = d / 2.0 - 0.02;
                    let papers = [y, y + step * (0.5 + 0.08 * ((k + n) % 4) as f32)];
                    b.block([u, back], [0.18, d / 2.0 - 0.05], papers, PAPER);
                    let case = [y, y + step * 0.36];
                    b.block([u, back], [0.21, d / 2.0 - 0.03], case, [0x8a, 0x68, 0x3c]);
                }
            }
        }
        Look::DartBags => {
            for (x, y) in [(-1.0, 0.0), (1.0, 0.0), (-1.0, 0.5), (1.0, 0.5)] {
                let (u, low) = (x * w * 0.5, y * high);
                let tall = high * 0.26;
                let out = -d - 0.04;
                b.block(
                    [u, out],
                    [w * 0.32, 0.05],
                    [low, low + tall],
                    [0x9c, 0x9c, 0xa4],
                );
                let tails = [
                    [0x7a, 0x5a, 0xc0],
                    [0xc8, 0xc0, 0x50],
                    [0x4c, 0x90, 0x60],
                    [0xd0, 0x74, 0x3c],
                ];
                for k in 0..4 {
                    let m = u + (k as f32 - 1.5) * w * 0.15;
                    let up = [low + tall, low + tall + 0.07 + 0.02 * (k % 2) as f32];
                    let tail = tails[(k + (y * 2.0) as usize) % 4];
                    b.block([m, out], [0.014, 0.014], up, tail);
                }
            }
        }
        Look::Hood => {
            hood(b, [w, d], high, c);
        }
        _ => return false,
    }
    true
}

/// A brick stove as wide as it is long, with a hood over it that gets narrower towards the ceiling.
fn hood(b: &mut Bench<'_>, [w, d]: [f32; 2], high: f32, c: [u8; 3]) {
    let (dark, pale) = (by(c, 0.8), by(c, 1.12));
    let (mouth, sill, arch, eaves) = (
        w * 0.76,
        0.5,
        1.4_f32.min(high * 0.6),
        1.55_f32.min(high * 0.7),
    );
    b.block([0.0; 2], [w, d], [0.0, sill], c);
    for u in [-1.0, 1.0] {
        let side = (w - mouth) / 2.0;
        b.block([u * (w - side), 0.0], [side, d], [sill, eaves], c);
    }
    b.block([0.0; 2], [mouth, d], [arch, eaves], c);
    b.block(
        [0.0, d - 0.04],
        [mouth, 0.04],
        [sill, arch],
        [0x7c, 0x2c, 0x30],
    );
    // The arch, in steps at its corners.
    for (part, low) in [(0.16, 0.07), (0.07, 0.15)] {
        for u in [-1.0, 1.0] {
            let half = mouth * part / 2.0;
            b.front([u * (mouth - half), half], [arch - low, arch], 0.004 - d, c);
        }
    }
    let ash = [0x4a, 0x3a, 0x3c];
    b.block(
        [0.0, 0.05],
        [mouth * 0.95, d * 0.7],
        [sill, sill + 0.05],
        ash,
    );
    b.light(
        [0.0, 0.1],
        [mouth * 0.7, d * 0.4],
        [sill + 0.05, sill + 0.17],
        EMBERS,
    );
    for (n, y) in [sill + 0.36, sill + 0.62].into_iter().enumerate() {
        b.block([0.0, 0.05], [mouth, d - 0.09], [y, y + 0.025], METAL);
        for k in 0..5 {
            if (k + n) % 5 == 2 {
                continue;
            }
            let u = (k as f32 - 2.0) * mouth * 0.38;
            let (half, tall) = if n == 0 { (0.07, 0.07) } else { (0.11, 0.13) };
            let food = if (k + n) % 2 == 0 {
                [0xa4, 0x5c, 0x3c]
            } else {
                [0x8c, 0x3c, 0x34]
            };
            b.block(
                [u, -0.05],
                [half, half],
                [y + 0.025, y + 0.025 + tall],
                food,
            );
        }
    }
    // The hood: wide over the mouth, and as wide as a chimney at its top.
    const STEPS: usize = 7;
    let tall = (high - eaves) / STEPS as f32;
    for n in 0..STEPS {
        let part = n as f32 / (STEPS - 1) as f32;
        let half = [w * (1.04 - 0.5 * part), d * (1.06 - 0.3 * part)];
        let up = [eaves + n as f32 * tall, eaves + (n + 1) as f32 * tall];
        let back = d - half[1];
        b.block([0.0, back], half, up, if n == 0 { dark } else { c });
        // Some of its bricks are lighter or darker.
        for k in 0..5 {
            let u = ((k * 7 + n * 5) % 11) as f32 / 11.0 * 2.0 - 0.9;
            if n > 0 && u.abs() < 0.85 {
                let brick = if (k + n) % 2 == 0 { dark } else { pale };
                let low = up[0] + tall * 0.2;
                let face = back - half[1] - 0.006;
                b.front([u * half[0], 0.075], [low, low + tall * 0.6], face, brick);
            }
        }
    }
}

/// A round fost lamp: a ring of pale blue glass on a rod, with the light in its middle (Vol1/4_2.png).
pub(crate) fn round_lamp(b: &mut Bench<'_>, w: f32, high: f32) {
    let glass = [0x9c, 0xdc, 0xe6];
    b.block(
        [0.0; 2],
        [0.025, 0.025],
        [high, high + 0.6],
        [0x8a, 0x8c, 0x98],
    );
    b.disc(w, [0.0, high], glass);
    // One sees it from below: the rim, the glass and the stones that shine in it.
    b.plate(w, 0.0, by(glass, 0.8), false);
    b.plate(w * 0.86, -0.006, by(glass, 1.12), false);
    b.plate(w * 0.5, -0.012, FOST, true);
}

/// The square cloth of the parlor's dart game: blue around it, orange, purple, and a wheel (Vol2/1_4.png).
pub(crate) fn dart_cloth(b: &mut Bench<'_>, [w, d]: [f32; 2], high: f32) {
    const DOTS: usize = 26;
    let (green, yellow, red) = ([0x2c, 0x94, 0x54], [0xe0, 0xc0, 0x38], [0xcc, 0x34, 0x34]);
    b.block([0.0; 2], [w, d], [0.0, high], [0x24, 0x5c, 0xb4]);
    b.dots([w, 0.0, high], -d - 0.01, [DOTS, DOTS], |x, y| {
        let m = (DOTS - 1) as f32 / 2.0;
        let (u, v) = (x as f32 - m, y as f32 - m);
        let far = u.hypot(v);
        let edge = x.min(y).min(DOTS - 1 - x).min(DOTS - 1 - y);
        let corner = (u.abs() - 9.0).hypot(v.abs() - 9.0) < 1.3;
        Some(if far < 5.6 {
            let turn = (v.atan2(u) / std::f32::consts::TAU + 0.5) * 8.0;
            [red, green, [0x2c, 0x8c, 0xb4], yellow][turn as usize % 4]
        } else if corner {
            if u * v > 0.0 { red } else { green }
        } else if edge < 2 {
            [0x24, 0x5c, 0xb4]
        } else if edge < 6 {
            // Orange above and below, and light blue at the sides.
            if v.abs() >= u.abs() {
                [0xe8, 0x84, 0x2c]
            } else {
                [0x38, 0x90, 0xd4]
            }
        } else {
            [0x94, 0x3c, 0xa4]
        })
    });
}

/// An old uniform on a dark figure without a face (Vol2/1_6.png). The oldest is dark, with a white apron.
pub(crate) fn uniform(b: &mut Bench<'_>, [w, d]: [f32; 2], high: f32, c: [u8; 3]) {
    let old = c.iter().map(|v| u32::from(*v)).sum::<u32>() < 240;
    let trim = if old { WHITE } else { [0xe4, 0xbc, 0x54] };
    let body = [0x5a, 0x58, 0x60];
    let y = |part: f32| part * high;
    b.block([0.0; 2], [w * 0.7, d * 0.7], [0.0, 0.03], DARK);
    for u in [-1.0, 1.0] {
        b.block(
            [u * w * 0.26, 0.0],
            [w * 0.16, d * 0.28],
            [0.03, y(0.36)],
            body,
        );
        // Puffed sleeves, and gloves.
        b.block(
            [u * w * 0.8, 0.0],
            [w * 0.2, d * 0.42],
            [y(0.72), y(0.81)],
            c,
        );
        b.block(
            [u * w * 0.84, 0.0],
            [w * 0.11, d * 0.26],
            [y(0.46), y(0.72)],
            trim,
        );
    }
    // The skirt gets wider towards its hem.
    b.block([0.0; 2], [w, d], [y(0.33), y(0.37)], trim);
    b.block([0.0; 2], [w * 0.95, d * 0.95], [y(0.37), y(0.45)], c);
    b.block([0.0; 2], [w * 0.74, d * 0.75], [y(0.45), y(0.53)], c);
    b.block(
        [0.0; 2],
        [w * 0.5, d * 0.55],
        [y(0.53), y(0.66)],
        if old { c } else { trim },
    );
    b.front([0.0, 0.025], [y(0.53), y(0.66)], -d * 0.55 - 0.008, DARK);
    b.block([0.0; 2], [w * 0.6, d * 0.65], [y(0.66), y(0.77)], c);
    if old {
        b.front([0.0, w * 0.4], [y(0.53), y(0.76)], -d * 0.65 - 0.006, trim);
        b.front([0.0, w * 0.55], [y(0.38), y(0.52)], -d * 0.95 - 0.006, trim);
    }
    b.block([0.0; 2], [w * 0.52, d * 0.5], [y(0.77), y(0.83)], body);
    b.block([0.0; 2], [0.05, 0.05], [y(0.83), y(0.88)], c);
    b.block([0.0; 2], [0.085, 0.1], [y(0.88), high], body);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_picture_is_whole() {
        for look in [
            Look::Coema,
            Look::CappedKingMaid,
            Look::OldKingMaid,
            Look::Family,
            Look::WorldMap,
            Look::CityPlan,
        ] {
            let (art, ..) = art(look).expect("it is a picture");
            for row in art.rows {
                assert_eq!(row.len(), art.rows[0].len(), "{look:?}: {row}");
                for dot in row.chars().filter(|c| *c != '.') {
                    assert!(art.paints.iter().any(|p| p.0 == dot), "{look:?}: {dot}");
                }
            }
        }
    }
}
