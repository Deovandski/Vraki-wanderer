//! What one walks on: a raster of kinds of ground.

use crate::geometry::{V2, gap};
use crate::raise::AT_A_TIME;
use crate::steps::pause;

/// A kind of ground. The first fifteen are the country's, one for each letter of the Atlas's scenery; the rest are
/// what a town lays over it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
#[allow(missing_docs)]
pub enum Kind {
    Water,
    HotWater,
    Reeds,
    Forest,
    Redtree,
    Grass,
    Savanna,
    Desert,
    Mountain,
    Snow,
    Rock,
    Cliff,
    Beach,
    DeadGround,
    Ash,
    Shore,
    Street,
    Verge,
    Lane,
    Floor,
    Planks,
    Green,
    Field,
    Paving,
    /// The red stones of Gandew.
    RedStone,
    /// Nothing at all: beyond the edge of a step that is cut into a mountain.
    Air,
    /// The paving of Forway's quarters, clockwise from the north west.
    BrownQuarter,
    RedQuarter,
    BlueQuarter,
    GreenQuarter,
    /// Water that one can wade in.
    Shallows,
    /// What a city pours into a lake to be rid of it.
    Sewage,
    /// The mud around that.
    Muck,
    /// Hot water that one can sit in.
    Spring,
    /// A street of cobblestones.
    Cobble,
}

impl Kind {
    /// The paving of Forway's quarters, clockwise from the north west.
    pub const QUARTERS: [Kind; 4] = [
        Kind::BrownQuarter,
        Kind::RedQuarter,
        Kind::BlueQuarter,
        Kind::GreenQuarter,
    ];

    /// Every kind, in the order of its number.
    pub const ALL: [Kind; 35] = [
        Kind::Water,
        Kind::HotWater,
        Kind::Reeds,
        Kind::Forest,
        Kind::Redtree,
        Kind::Grass,
        Kind::Savanna,
        Kind::Desert,
        Kind::Mountain,
        Kind::Snow,
        Kind::Rock,
        Kind::Cliff,
        Kind::Beach,
        Kind::DeadGround,
        Kind::Ash,
        Kind::Shore,
        Kind::Street,
        Kind::Verge,
        Kind::Lane,
        Kind::Floor,
        Kind::Planks,
        Kind::Green,
        Kind::Field,
        Kind::Paving,
        Kind::RedStone,
        Kind::Air,
        Kind::BrownQuarter,
        Kind::RedQuarter,
        Kind::BlueQuarter,
        Kind::GreenQuarter,
        Kind::Shallows,
        Kind::Sewage,
        Kind::Muck,
        Kind::Spring,
        Kind::Cobble,
    ];

    /// The kind an Atlas scenery letter stands for.
    pub fn of_letter(letter: u8) -> Kind {
        match letter {
            b'w' => Kind::Water,
            b'b' => Kind::HotWater,
            b'l' => Kind::Reeds,
            b'f' => Kind::Forest,
            b't' => Kind::Redtree,
            b's' => Kind::Savanna,
            b'd' => Kind::Desert,
            b'm' => Kind::Mountain,
            b'i' => Kind::Snow,
            b'k' => Kind::Rock,
            b'c' => Kind::Cliff,
            b'e' => Kind::Beach,
            b'h' => Kind::DeadGround,
            b'a' => Kind::Ash,
            _ => Kind::Grass,
        }
    }

    /// Water of any kind, or thin air: nothing can be built on it.
    pub const fn wet(self) -> bool {
        matches!(
            self,
            Kind::Water | Kind::HotWater | Kind::Reeds | Kind::Sewage | Kind::Air
        )
    }

    /// Does a boat swim on it?
    pub const fn floats(self) -> bool {
        self.wet() && !matches!(self, Kind::Air | Kind::Sewage)
    }

    /// Can one stand on it?
    pub const fn walkable(self) -> bool {
        !self.wet() && !matches!(self, Kind::Cliff)
    }

    /// A street, whatever it is made of.
    pub const fn street(self) -> bool {
        matches!(self, Kind::Street | Kind::Cobble)
    }

    /// The country around a town, as against what the town laid.
    pub const fn country(self) -> bool {
        (self as u8) < Kind::Shore as u8 || matches!(self, Kind::RedStone)
    }

    /// Its name on the debug screen.
    pub const fn name(self) -> &'static str {
        match self {
            Kind::Water => "water",
            Kind::HotWater => "boiling water",
            Kind::Reeds => "water with reeds",
            Kind::Forest => "forest",
            Kind::Redtree => "redtree forest",
            Kind::Grass => "grass",
            Kind::Savanna => "savanna",
            Kind::Desert => "desert",
            Kind::Mountain => "brown mountain",
            Kind::Snow => "snow and ice",
            Kind::Rock => "grey rock",
            Kind::Cliff => "cliff",
            Kind::Beach => "beach",
            Kind::DeadGround => "Hifuna's dead ground",
            Kind::Ash => "ash",
            Kind::Shore => "shore",
            Kind::Street => "street",
            Kind::Verge => "edge of a street",
            Kind::Lane => "lane",
            Kind::Floor => "town ground",
            Kind::Planks => "planks",
            Kind::Green => "green",
            Kind::Field => "field",
            Kind::Paving => "paving",
            Kind::RedStone => "red stone",
            Kind::Air => "thin air",
            Kind::BrownQuarter => "the brown quarter",
            Kind::RedQuarter => "the red quarter",
            Kind::BlueQuarter => "the blue quarter",
            Kind::GreenQuarter => "the green quarter",
            Kind::Shallows => "shallow water",
            Kind::Sewage => "sewage",
            Kind::Muck => "mud",
            Kind::Spring => "a hot spring",
            Kind::Cobble => "cobblestones",
        }
    }
}

/// The ground of a town and a strip of country around it. Past its edge, the edge goes on.
#[derive(Debug, Clone)]
pub struct Ground {
    /// Its west edge, in metres.
    pub x0: f32,
    /// Its north edge.
    pub z0: f32,
    /// How wide a cell is.
    pub cell: f32,
    /// Cells from west to east.
    pub w: usize,
    /// Cells from north to south.
    pub h: usize,
    /// One kind a cell, row by row from the north west.
    pub kinds: Vec<Kind>,
}

impl Ground {
    pub(crate) fn new(low: V2, high: V2, cell: f32) -> Ground {
        let w = ((high[0] - low[0]) / cell).ceil().max(1.0) as usize;
        let h = ((high[1] - low[1]) / cell).ceil().max(1.0) as usize;
        Ground {
            x0: low[0],
            z0: low[1],
            cell,
            w,
            h,
            kinds: vec![Kind::Grass; w * h],
        }
    }

    /// Its west, north, east and south edge, for something that begins at a spot.
    pub fn oblong(&self, [x, z]: V2) -> [f32; 4] {
        let (x0, z0) = (self.x0 + x, self.z0 + z);
        [
            x0,
            z0,
            x0 + self.w as f32 * self.cell,
            z0 + self.h as f32 * self.cell,
        ]
    }

    /// What is at a spot.
    pub fn at(&self, x: f32, z: f32) -> Kind {
        let i = (((x - self.x0) / self.cell) as i64).clamp(0, self.w as i64 - 1) as usize;
        let j = (((z - self.z0) / self.cell) as i64).clamp(0, self.h as i64 - 1) as usize;
        self.kinds[j * self.w + i]
    }

    /// The cell a spot is in, or nothing past the edge.
    pub(crate) fn index(&self, x: f32, z: f32) -> Option<usize> {
        let (i, j) = ((x - self.x0) / self.cell, (z - self.z0) / self.cell);
        (i >= 0.0 && j >= 0.0 && (i as usize) < self.w && (j as usize) < self.h)
            .then(|| j as usize * self.w + i as usize)
    }

    /// The middle of a cell.
    pub(crate) fn spot(&self, index: usize) -> V2 {
        [
            self.x0 + ((index % self.w) as f32 + 0.5) * self.cell,
            self.z0 + ((index / self.w) as f32 + 0.5) * self.cell,
        ]
    }

    /// Changes every cell within `r` of a spot that `change` has an answer for.
    pub(crate) fn round(&mut self, m: V2, r: f32, change: &impl Fn(Kind) -> Option<Kind>) {
        self.each_cell([m[0] - r, m[1] - r], [m[0] + r, m[1] + r], |spot, kind| {
            if gap(spot, m) <= r
                && let Some(k) = change(*kind)
            {
                *kind = k;
            }
        });
    }

    /// The same along a line, `r` to each side of it.
    pub(crate) fn line(&mut self, line: &[V2], r: f32, change: &impl Fn(Kind) -> Option<Kind>) {
        for s in line.windows(2) {
            let low = [s[0][0].min(s[1][0]) - r, s[0][1].min(s[1][1]) - r];
            let high = [s[0][0].max(s[1][0]) + r, s[0][1].max(s[1][1]) + r];
            self.each_cell(low, high, |spot, kind| {
                if crate::geometry::nearest_on(s, spot).is_some_and(|n| n.1 <= r)
                    && let Some(k) = change(*kind)
                {
                    *kind = k;
                }
            });
        }
    }

    /// The same inside an area.
    pub(crate) fn area(&mut self, area: &[V2], change: &impl Fn(Kind) -> Option<Kind>) {
        let (w, cell, x0) = (self.w, self.cell, self.x0);
        for j in 0..self.h {
            let z = self.z0 + (j as f32 + 0.5) * cell;
            let mut cuts: Vec<f32> = (0..area.len())
                .filter_map(|i| {
                    let (a, b) = (area[i], area[(i + 1) % area.len()]);
                    ((a[1] > z) != (b[1] > z))
                        .then(|| a[0] + (b[0] - a[0]) * (z - a[1]) / (b[1] - a[1]))
                })
                .collect();
            cuts.sort_by(f32::total_cmp);
            for c in cuts.as_chunks::<2>().0 {
                let cell_of = |x: f32| (((x - x0) / cell - 0.5).ceil().max(0.0) as usize).min(w);
                for kind in &mut self.kinds[j * w + cell_of(c[0])..j * w + cell_of(c[1])] {
                    if let Some(k) = change(*kind) {
                        *kind = k;
                    }
                }
            }
        }
    }

    fn each_cell(&mut self, low: V2, high: V2, mut each: impl FnMut(V2, &mut Kind)) {
        let clamp = |v: f32, most: usize| (v.max(0.0) as usize).min(most);
        let (i0, i1) = (
            clamp((low[0] - self.x0) / self.cell, self.w),
            clamp((high[0] - self.x0) / self.cell + 1.0, self.w),
        );
        let (j0, j1) = (
            clamp((low[1] - self.z0) / self.cell, self.h),
            clamp((high[1] - self.z0) / self.cell + 1.0, self.h),
        );
        for j in j0..j1 {
            for i in i0..i1 {
                let spot = [
                    self.x0 + (i as f32 + 0.5) * self.cell,
                    self.z0 + (j as f32 + 0.5) * self.cell,
                ];
                each(spot, &mut self.kinds[j * self.w + i]);
            }
        }
    }

    /// How far every cell is from the nearest one that `from` picks, in metres (a two-pass chamfer, a few percent off).
    pub(crate) async fn far(&self, from: impl Fn(Kind) -> bool) -> Vec<f32> {
        distances(|i| from(self.kinds[i]), self.w, self.h, self.cell).await
    }
}

/// How far every cell of a mask is from the nearest one that is on.
pub(crate) async fn distances(
    on: impl Fn(usize) -> bool,
    w: usize,
    h: usize,
    cell: f32,
) -> Vec<f32> {
    const SLANT: f32 = std::f32::consts::SQRT_2;
    let mut d: Vec<f32> = Vec::with_capacity(w * h);
    for y in 0..h {
        if y.is_multiple_of(AT_A_TIME) {
            pause().await;
        }
        d.extend((y * w..(y + 1) * w).map(|i| if on(i) { 0.0 } else { 1e6 }));
        for x in 0..w {
            let i = y * w + x;
            let mut v = d[i];
            if x > 0 {
                v = v.min(d[i - 1] + 1.0);
            }
            if y > 0 {
                v = v.min(d[i - w] + 1.0);
                if x > 0 {
                    v = v.min(d[i - w - 1] + SLANT);
                }
                if x + 1 < w {
                    v = v.min(d[i - w + 1] + SLANT);
                }
            }
            d[i] = v;
        }
    }
    for y in (0..h).rev() {
        if y.is_multiple_of(AT_A_TIME) {
            pause().await;
        }
        for x in (0..w).rev() {
            let i = y * w + x;
            let mut v = d[i];
            if x + 1 < w {
                v = v.min(d[i + 1] + 1.0);
            }
            if y + 1 < h {
                v = v.min(d[i + w] + 1.0);
                if x + 1 < w {
                    v = v.min(d[i + w + 1] + SLANT);
                }
                if x > 0 {
                    v = v.min(d[i + w - 1] + SLANT);
                }
            }
            d[i] = v;
        }
    }
    for rows in d.chunks_mut(8 * w * AT_A_TIME) {
        pause().await;
        rows.iter_mut().for_each(|v| *v *= cell);
    }
    d
}

#[cfg(test)]
mod tests {
    use super::*;

    fn field() -> Ground {
        Ground::new([0.0, 0.0], [20.0, 10.0], 0.5)
    }

    #[test]
    fn every_kind_has_its_own_number() {
        for (n, k) in Kind::ALL.into_iter().enumerate() {
            assert_eq!(k as usize, n);
        }
    }

    #[test]
    fn a_line_is_as_wide_as_it_says() {
        let mut g = field();
        g.line(&[[0.0, 5.0], [20.0, 5.0]], 2.0, &|_| Some(Kind::Street));
        assert_eq!(g.at(10.0, 3.3), Kind::Street);
        assert_eq!(g.at(10.0, 2.7), Kind::Grass);
        assert_eq!(g.at(10.0, 6.7), Kind::Street);
    }

    #[test]
    fn an_area_keeps_what_it_is_told_to() {
        let mut g = field();
        g.line(&[[0.0, 5.0], [20.0, 5.0]], 1.0, &|_| Some(Kind::Street));
        let area = [[2.0, 0.0], [12.0, 0.0], [12.0, 10.0], [2.0, 10.0]];
        g.area(&area, &|k| (k != Kind::Street).then_some(Kind::Water));
        assert_eq!(g.at(5.0, 5.0), Kind::Street);
        assert_eq!(g.at(5.0, 8.0), Kind::Water);
        assert_eq!(g.at(15.0, 8.0), Kind::Grass);
    }

    #[test]
    fn past_the_edge_the_edge_goes_on() {
        let mut g = field();
        g.area(
            &[[18.0, 0.0], [20.0, 0.0], [20.0, 10.0], [18.0, 10.0]],
            &|_| Some(Kind::Water),
        );
        assert_eq!(g.at(500.0, 4.0), Kind::Water);
        assert_eq!(g.at(-500.0, 4.0), Kind::Grass);
    }

    #[test]
    fn distances_are_metres() {
        let mut g = field();
        g.area(&[[0.0, 0.0], [5.0, 0.0], [5.0, 10.0], [0.0, 10.0]], &|_| {
            Some(Kind::Water)
        });
        let far = crate::steps::at_once(g.far(Kind::wet));
        let at = |x, z| far[g.index(x, z).unwrap()];
        assert!(at(2.0, 5.0) == 0.0);
        assert!((at(15.0, 5.0) - 10.0).abs() < 0.6);
    }
}
