//! `drafts/scenery.json`: what the ground is, all over the world map.

use crate::{Point, Refused, refuse};
use serde::Deserialize;

/// The Atlas's letters for the kinds of ground (`src/atlas/pixel/scenery.ts` there explains each).
const LETTERS: &[u8] = b"wblftgsdmikceha";

/// True for the letters that are water.
pub const fn is_wet(letter: u8) -> bool {
    matches!(letter, b'w' | b'b' | b'l')
}

#[derive(Deserialize)]
struct File {
    cell: f64,
    rows: Vec<String>,
}

/// The kinds of ground of the whole world, one letter for every 2 x 2 pixels of the map.
#[derive(Debug, Clone)]
pub struct Scenery {
    cell: f64,
    w: usize,
    h: usize,
    on: Vec<u8>,
}

impl Scenery {
    /// Reads the file: rows of `12w3f`, which is 12 cells of water and 3 of forest.
    pub fn read(file: &str, text: &str) -> Result<Scenery, Refused> {
        let raw: File = serde_json::from_str(text).map_err(|e| Refused(format!("{file}: {e}")))?;
        let (mut on, mut w) = (Vec::new(), 0);
        for (n, row) in raw.rows.iter().enumerate() {
            let (start, mut run) = (on.len(), 0usize);
            for b in row.bytes() {
                if b.is_ascii_digit() {
                    run = run * 10 + usize::from(b - b'0');
                } else if LETTERS.contains(&b) && run <= 100_000 {
                    on.resize(on.len() + run.max(1), b);
                    run = 0;
                } else {
                    return refuse(format!(
                        "{file}: row {n} has {:?}, which is no kind of ground this engine knows",
                        b as char
                    ));
                }
            }
            let wide = on.len() - start;
            if n == 0 {
                w = wide;
            }
            if wide != w || w == 0 {
                return refuse(format!("{file}: row {n} is {wide} cells wide, not {w}"));
            }
        }
        if raw.rows.is_empty() || raw.cell <= 0.0 {
            return refuse(format!("{file}: it is empty"));
        }
        Ok(Scenery {
            cell: raw.cell,
            w,
            h: raw.rows.len(),
            on,
        })
    }

    /// How many cells wide and high it is.
    pub fn size(&self) -> (usize, usize) {
        (self.w, self.h)
    }

    /// How wide and high it is, in pixels of the map.
    pub fn reach(&self) -> Point {
        [self.w, self.h].map(|n| n as f64 * self.cell)
    }

    /// The letter of one cell. Past the edge, the edge goes on.
    pub fn cell(&self, x: i64, y: i64) -> u8 {
        let x = x.clamp(0, self.w as i64 - 1) as usize;
        let y = y.clamp(0, self.h as i64 - 1) as usize;
        self.on[y * self.w + x]
    }

    /// The ground at a spot of the world map. The four nearest cells vote, first on wet or dry, then on which kind,
    /// so a shore is a slanted line and not a stair. It is the Atlas's own rule, so the two draw the same coast.
    pub fn at(&self, [x, y]: Point) -> u8 {
        let (fx, fy) = (x / self.cell - 0.5, y / self.cell - 0.5);
        let (x0, y0) = (fx.floor(), fy.floor());
        let (u, v) = (fx - x0, fy - y0);
        let (x0, y0) = (x0 as i64, y0 as i64);
        let four = [
            (self.cell(x0, y0), (1.0 - u) * (1.0 - v)),
            (self.cell(x0 + 1, y0), u * (1.0 - v)),
            (self.cell(x0, y0 + 1), (1.0 - u) * v),
            (self.cell(x0 + 1, y0 + 1), u * v),
        ];
        let share = |want: &dyn Fn(u8) -> bool| -> f64 {
            four.iter().filter(|c| want(c.0)).map(|c| c.1).sum()
        };
        let wet = share(&is_wet) >= 0.5;
        let mut best = (four[0].0, -1.0);
        for (letter, _) in four {
            let votes = share(&|l| l == letter);
            if is_wet(letter) == wet && votes > best.1 {
                best = (letter, votes);
            }
        }
        best.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_unpack_and_shores_slant() {
        let s = Scenery::read("s", r#"{"cell": 2, "rows": ["2wf", "w2f"]}"#).unwrap();
        assert_eq!(s.size(), (3, 2));
        assert_eq!(s.at([1.0, 1.0]), b'w');
        assert_eq!(s.at([5.0, 3.0]), b'f');
        assert_eq!(s.at([-50.0, -50.0]), b'w');
    }

    #[test]
    fn a_strange_letter_or_a_short_row_is_refused() {
        assert!(Scenery::read("s", r#"{"cell": 2, "rows": ["2q"]}"#).is_err());
        let e = Scenery::read("s", r#"{"cell": 2, "rows": ["3w", "2w"]}"#).unwrap_err();
        assert!(e.0.contains("row 1 is 2 cells wide, not 3"), "{e}");
    }
}
