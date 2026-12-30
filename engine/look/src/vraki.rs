//! The Vraki script: Deovandski's own typeface, painted in texels.
//!
//! The letters come out of the font itself, `look/font/VrakiHusbandOutWorldSeries-Rg.ttf`, as it is. Nothing here draws a
//! letter: a texel is ink where the font's outline covers enough of it. The font has a licence of its own beside it.
//!
//! In this script a word is one line that never lifts the pen, and every letter is a detour of it over a grid of dots,
//! three high. A capital has rings around its dots.

use crate::mesh::{Mesh, Own};
use crate::textures::Layer;
use ttf_parser::{Face, OutlineBuilder};

const FONT: &[u8] = include_bytes!("../font/VrakiHusbandOutWorldSeries-Rg.ttf");

/// How far apart two dots of the grid are in the font's units, and in texels.
const DOTS: f32 = 308.0;
const TEXELS: f32 = 4.0;
/// The middle of the line that goes through all letters, in the font's units.
const LINE: f32 = 261.5;
/// A texel is looked at in this many parts each way, and this many of them make it ink.
const PARTS: usize = 8;
const INK: usize = 9;
/// How many texels high a line of writing is.
pub(crate) const HIGH: usize = 13;

/// A column of texels, from the top: is it ink?
type Column = [bool; HIGH];

/// The outline of a letter, in straight pieces.
#[derive(Default)]
struct Outline {
    pieces: Vec<[f32; 4]>,
    first: [f32; 2],
    at: [f32; 2],
}

impl OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        (self.first, self.at) = ([x, y], [x, y]);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.pieces.push([self.at[0], self.at[1], x, y]);
        self.at = [x, y];
    }

    fn quad_to(&mut self, u: f32, v: f32, x: f32, y: f32) {
        let [a, b] = self.at;
        for k in 1..=4u8 {
            let t = f32::from(k) / 4.0;
            let s = 1.0 - t;
            let on = |from: f32, by: f32, to: f32| s * s * from + 2.0 * s * t * by + t * t * to;
            self.line_to(on(a, u, x), on(b, v, y));
        }
    }

    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        // This font has none. A curve through the middle of its two handles is close enough for another one.
        self.quad_to((a + c) / 2.0, (b + d) / 2.0, x, y);
    }

    fn close(&mut self) {
        let [x, y] = self.first;
        self.line_to(x, y);
    }
}

impl Outline {
    /// From where to where a line at this height is inside of it.
    fn inside(&self, y: f32) -> Vec<[f32; 2]> {
        let mut crossings: Vec<(f32, i8)> = self
            .pieces
            .iter()
            .filter(|p| (p[1] <= y) != (p[3] <= y))
            .map(|p| {
                let x = p[0] + (y - p[1]) / (p[3] - p[1]) * (p[2] - p[0]);
                (x, if p[3] > p[1] { 1 } else { -1 })
            })
            .collect();
        crossings.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut winding = 0;
        let mut found = vec![];
        for pair in crossings.windows(2) {
            winding += pair[0].1;
            if winding != 0 {
                found.push([pair[0].0, pair[1].0]);
            }
        }
        found
    }
}

fn letter(font: &Face<'_>, c: char) -> Vec<Column> {
    let Some(glyph) = font.glyph_index(c) else {
        return vec![];
    };
    let mut outline = Outline::default();
    font.outline_glyph(glyph, &mut outline);
    let texel = DOTS / TEXELS;
    let part = texel / PARTS as f32;
    let far = f32::from(font.glyph_hor_advance(glyph).unwrap_or(0));
    let wide = (far / texel).round() as usize;
    // With half a texel of room at both sides.
    let mut covered = vec![[false; HIGH * PARTS]; (wide + 1) * PARTS];
    for row in 0..HIGH * PARTS {
        let y = LINE + HIGH as f32 / 2.0 * texel - (row as f32 + 0.5) * part;
        for [from, to] in outline.inside(y) {
            for (k, column) in covered.iter_mut().enumerate() {
                let x = (k as f32 + 0.5) * part - texel / 2.0;
                column[row] |= from <= x && x < to;
            }
        }
    }
    let count = |shift: usize| -> Vec<[usize; HIGH]> {
        let texel = |column: usize, row: usize| -> usize {
            let from = shift + column * PARTS;
            let parts = covered[from..from + PARTS].iter();
            let rows = row * PARTS..(row + 1) * PARTS;
            parts
                .map(|c| c[rows.clone()].iter().filter(|v| **v).count())
                .sum()
        };
        (0..wide)
            .map(|column| std::array::from_fn(|row| texel(column, row)))
            .collect()
    };
    // Up to half a texel to the left or to the right, wherever its lines fall into texels and not between them.
    let sharp = |all: &Vec<[usize; HIGH]>| all.iter().flatten().map(|n| n * n).sum::<usize>();
    // But never so far that the pen would lift between two letters.
    let ends = |all: &Vec<[usize; HIGH]>| {
        let ink = |c: Option<&[usize; HIGH]>| c.is_some_and(|c| c[HIGH / 2] >= INK);
        ink(all.first()) && ink(all.last())
    };
    let best = (0..=PARTS)
        .map(count)
        .max_by_key(|all| (ends(all), sharp(all)));
    let best = best.unwrap_or_default();
    best.into_iter().map(|c| c.map(|n| n >= INK)).collect()
}

/// A line of writing, column by column from the left.
pub(crate) fn write(text: &str) -> Vec<Column> {
    let Ok(font) = Face::parse(FONT, 0) else {
        return vec![];
    };
    text.chars().flat_map(|c| letter(&font, c)).collect()
}

impl Mesh {
    /// Writes on a board: from side to side of `wide` metres, in the middle between `low` and `high`. `side` is -1 for
    /// the front of a thing and 1 for its back, `v` how far before the middle of the thing the paint is.
    pub(crate) fn written(
        &mut self,
        own: &Own,
        text: &str,
        [wide, v]: [f32; 2],
        [low, high]: [f32; 2],
        side: f32,
    ) {
        let columns = write(text);
        let texel = (wide / columns.len().max(1) as f32).min((high - low) / HIGH as f32);
        let half = columns.len() as f32 * texel / 2.0;
        let top = (low + high + HIGH as f32 * texel) / 2.0;
        // As few pieces as there can be: runs along a row, and equal runs below each other.
        let mut open: Vec<[usize; 3]> = vec![];
        for row in 0..=HIGH {
            let runs = if row < HIGH {
                runs(&columns, row)
            } else {
                vec![]
            };
            let (stay, done): (Vec<_>, Vec<_>) = open
                .into_iter()
                .partition(|[a, b, _]| runs.contains(&[*a, *b]));
            for [a, b, from] in done {
                // Whoever stands before its front has its +u on the left.
                let u = |k: usize| side * (k as f32 * texel - half);
                let y = |k: usize| top - k as f32 * texel;
                // One texel of a dark beam is enough of a colour.
                let ink = [0.5; 2];
                self.quad(
                    [
                        (own.spot(u(a), y(row), side * v), ink),
                        (own.spot(u(b), y(row), side * v), ink),
                        (own.spot(u(b), y(from), side * v), ink),
                        (own.spot(u(a), y(from), side * v), ink),
                    ],
                    Layer::Beam,
                    0.7,
                );
            }
            open = stay;
            for [a, b] in runs {
                if !open.iter().any(|o| o[0] == a && o[1] == b) {
                    open.push([a, b, row]);
                }
            }
        }
    }
}

/// Where the ink of a row begins and ends.
fn runs(columns: &[Column], row: usize) -> Vec<[usize; 2]> {
    let mut found: Vec<[usize; 2]> = vec![];
    for (n, _) in columns.iter().enumerate().filter(|(_, c)| c[row]) {
        match found.last_mut() {
            Some(last) if last[1] == n => last[1] = n + 1,
            _ => found.push([n, n + 1]),
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drawn(text: &str) -> Vec<String> {
        let columns = write(text);
        let row = |r: usize| {
            columns
                .iter()
                .map(|c| if c[r] { '#' } else { '.' })
                .collect()
        };
        (0..HIGH).map(row).collect()
    }

    #[test]
    fn an_a_is_a_hill_on_the_line() {
        let a = drawn("a");
        assert_eq!(a[2], ".....#.....");
        assert_eq!(a[3], "....#.#....");
        assert_eq!(a[6], "##.......##");
        assert!(a[7..].iter().all(|r| !r.contains('#')));
    }

    /// The pen never lifts, so there is ink in every column of a word, and no letter is only the line.
    #[test]
    fn every_word_on_a_sign_is_one_line() {
        for words in town::Words::all() {
            let words = words.text().split(|c: char| !c.is_alphabetic());
            for word in words.filter(|w| !w.is_empty()) {
                let columns = write(word);
                assert!(columns.len() > word.len() * 9, "{word}");
                assert!(columns.iter().all(|c| c.contains(&true)), "{word}");
            }
        }
    }

    #[test]
    fn a_capital_is_not_its_small_letter() {
        for c in 'a'..='z' {
            let small = write(&c.to_string());
            assert_ne!(small, write(&c.to_ascii_uppercase().to_string()), "{c}");
        }
    }
}
