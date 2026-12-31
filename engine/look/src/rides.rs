//! The Shared Wagon and the Shared Boat.
//!
//! "Fost lamps in the front and back lighting up the road, larger than most carriages", drawn by four Eguas, with many
//! seats inside and more of them on its ceiling, and a name written on its side: so Vol 2 has it. Every Shared Boat has a
//! bunk (World Lore, Economy.md). That Eguas pull that one too, as they do the great boats of Deltacross, is this
//! engine's own, and so are all sizes.

use crate::animals::swing;
use crate::sights::Stuff;
use crate::{Layer, Mesh, mesh::Own};

/// How high the seats on the wagon's roof are, and those on the boat's cabin, in metres, and how far behind the middle.
pub const SEATS: [[f32; 2]; 2] = [[2.75, 1.9], [2.7, 2.2]];

/// Something that one rides on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Coach {
    /// Where its middle is: east, up and south.
    pub at: [f32; 3],
    /// Which way it goes, one metre long.
    pub way: [f32; 2],
    /// Where its Eguas are in their step, from 0 to 1.
    pub step: f32,
    /// Is it the boat?
    pub afloat: bool,
}

impl Mesh {
    /// Adds a wagon or a boat that is on its way.
    pub fn coach(&mut self, c: &Coach) {
        let own = Own::facing([c.at[0], c.at[2]], c.way);
        let mut mesh = Mesh::default();
        if c.afloat {
            mesh.shared_boat(&own, Some(c.step));
        } else {
            mesh.shared_wagon(&own, Some(c.step));
        }
        self.higher(mesh, c.at[1]);
    }

    /// Adds a trader who is on the way: with a wagon and an Egua, or by boat.
    pub fn trader(&mut self, c: &Coach) {
        let own = Own::facing([c.at[0], c.at[2]], c.way);
        let mut mesh = Mesh::default();
        if c.afloat {
            mesh.merchant_boat(&own, Some(c.step));
        } else {
            mesh.wagon(&own, c.step);
            mesh.egua(&own, Some(c.step), true);
        }
        self.higher(mesh, c.at[1]);
    }

    /// Its body is behind the middle, and its team in front of it.
    pub(crate) fn shared_wagon(&mut self, own: &Own, step: Option<f32>) {
        const HALF: f32 = 1.12;
        const FRONT: f32 = 0.7;
        const BACK: f32 = 5.9;
        const FLOOR: f32 = 0.85;
        const ROOF: f32 = SEATS[0][0];
        let (mid, deep) = ((FRONT + BACK) / 2.0, (BACK - FRONT) / 2.0);
        let body = [0.0, mid];
        let wood = Layer::Boards;
        self.oblong(own, body, [HALF, deep], [FLOOR, 1.55], wood, 1.4);
        self.oblong(
            own,
            body,
            [HALF - 0.04, deep - 0.04],
            [1.55, 2.3],
            Layer::Beam,
            1.4,
        );
        self.oblong(own, body, [HALF, deep], [2.3, ROOF], wood, 1.4);
        let top = [(-HALF, FRONT), (HALF, FRONT), (HALF, BACK), (-HALF, BACK)];
        let uv = [[0.0, 0.0], [1.5, 0.0], [1.5, 3.5], [0.0, 3.5]];
        self.quad(
            [0, 1, 2, 3].map(|k| (own.spot(top[k].0, ROOF, top[k].1), uv[k])),
            wood,
            1.0,
        );
        for side in [-1.0, 1.0] {
            // The posts between its windows.
            for k in 0..=5u8 {
                let v = FRONT + 0.08 + (BACK - FRONT - 0.16) * f32::from(k) / 5.0;
                let post = [side * (HALF - 0.03), v];
                self.oblong(own, post, [0.05, 0.08], [1.5, 2.35], wood, 1.0);
            }
            // Its name, on a pale board under those.
            let board = [side * (HALF + 0.02), mid];
            self.oblong(
                own,
                board,
                [0.03, 1.9],
                [0.98, 1.48],
                Layer::Sight(Stuff::Paper),
                1.0,
            );
            let [from, to] = [0.0, side].map(|u| own.at(u, mid));
            let looks = Own::facing(from, [to[0] - from[0], to[1] - from[1]]);
            let name = town::Words::SharedWagon.text();
            self.written(&looks, name, [3.6, HALF + 0.07], [1.0, 1.46], -1.0);
            // A rail and a bench on the roof.
            let (a, b) = (own.at(side * HALF, FRONT + 1.0), own.at(side * HALF, BACK));
            self.wall(a, b, [ROOF, ROOF + 0.55], Layer::Rail, [4.0, 1.0], 0.9);
            let bench = [side * 0.62, mid + 0.6];
            self.oblong(
                own,
                bench,
                [0.24, 1.7],
                [ROOF, ROOF + 0.35],
                Layer::Beam,
                1.2,
            );
            // Lamps in front and at the back.
            for v in [FRONT - 0.12, BACK + 0.12] {
                let lamp = [side * (HALF - 0.12), v];
                self.oblong(own, lamp, [0.13, 0.13], [1.9, 2.3], Layer::FostLamp, 1.0);
            }
        }
        // The bench of the driver, and somebody on it.
        self.oblong(own, [0.0, FRONT - 0.3], [0.9, 0.3], [FLOOR, 1.3], wood, 1.0);
        self.oblong(
            own,
            [0.0, FRONT - 0.3],
            [0.24, 0.17],
            [1.3, 1.95],
            Layer::Cloth,
            1.0,
        );
        self.oblong(
            own,
            [0.0, FRONT - 0.3],
            [0.13, 0.13],
            [1.95, 2.25],
            Layer::Hat,
            1.0,
        );
        let r = 0.62;
        let angle = -step.unwrap_or(0.0) * 1.8 / r;
        for side in [-1.0, 1.0] {
            for v in [FRONT + 0.9, BACK - 0.9] {
                self.wheel(own, [side * (HALF + 0.07), v], r, angle);
            }
        }
        // Two and two.
        for (n, (u, v)) in [(-0.62, 2.3), (0.62, 2.3), (-0.62, -0.9), (0.62, -0.9)]
            .into_iter()
            .enumerate()
        {
            let step = step.map(|s| (s + n as f32 * 0.27).fract());
            self.egua(&own.beside(u, v), step, true);
        }
        let pole = [own.spot(0.0, 0.95, FRONT), own.spot(0.0, 0.95, -4.0)];
        self.beam(pole[0], pole[1], 0.12, Layer::Beam);
    }

    /// A small flat boat with its goods and a bunk under a cloth, and one Egua that walks on the water before it.
    fn merchant_boat(&mut self, own: &Own, step: Option<f32>) {
        const DECK: f32 = 0.45;
        const HALF: f32 = 1.1;
        const FRONT: f32 = -1.9;
        const BACK: f32 = 3.1;
        let (mid, deep) = ((FRONT + BACK) / 2.0, (BACK - FRONT) / 2.0);
        let wood = Layer::Boards;
        self.oblong(own, [0.0, mid], [HALF, deep], [-0.3, DECK], wood, 1.3);
        for side in [-1.0, 1.0] {
            let (bow, corner) = (own.at(0.0, FRONT - 1.0), own.at(side * HALF, FRONT));
            self.wall(corner, bow, [-0.3, DECK], wood, [1.0, 0.5], 0.8);
        }
        let deck = [
            (-HALF, FRONT),
            (0.0, FRONT - 1.0),
            (HALF, FRONT),
            (0.0, FRONT + 0.1),
        ];
        let uv = [[0.0, 0.5], [0.5, 0.0], [1.0, 0.5], [0.5, 0.6]];
        self.quad(
            [0, 1, 2, 3].map(|k| (own.spot(deck[k].0, DECK, deck[k].1), uv[k])),
            wood,
            0.9,
        );
        self.cover(own, [0.1, BACK - 0.15], HALF - 0.1, DECK);
        for (at, half, high) in [([-0.55, -0.7], 0.36, 0.7), ([0.5, -1.1], 0.3, 0.55)] {
            self.oblong(own, at, [half; 2], [DECK, DECK + high], wood, 1.1);
        }
        let team = own.beside(0.0, -3.4);
        self.egua(&team, step, true);
        let rope = [
            team.spot(0.0, 1.2, 1.0),
            own.spot(0.0, DECK + 0.2, FRONT - 0.7),
        ];
        self.beam(rope[0], rope[1], 0.07, Layer::Cloth);
    }

    /// A flat boat with a cabin for its bunks, and two Eguas that walk on the water before it.
    pub(crate) fn shared_boat(&mut self, own: &Own, step: Option<f32>) {
        const DECK: f32 = 0.7;
        const HALF: f32 = 1.9;
        const FRONT: f32 = -3.4;
        const BACK: f32 = 5.6;
        let (mid, deep) = ((FRONT + BACK) / 2.0, (BACK - FRONT) / 2.0);
        let wood = Layer::Boards;
        self.oblong(own, [0.0, mid], [HALF, deep], [-0.3, DECK], wood, 1.6);
        // A bow that narrows.
        for side in [-1.0, 1.0] {
            let bow = own.at(0.0, FRONT - 1.6);
            let corner = own.at(side * HALF, FRONT);
            self.wall(corner, bow, [-0.3, DECK], wood, [1.0, 0.5], 0.85);
        }
        let deck = [
            (-HALF, FRONT),
            (0.0, FRONT - 1.6),
            (HALF, FRONT),
            (0.0, FRONT + 0.1),
        ];
        let uv = [[0.0, 0.5], [0.5, 0.0], [1.0, 0.5], [0.5, 0.6]];
        self.quad(
            [0, 1, 2, 3].map(|k| (own.spot(deck[k].0, DECK, deck[k].1), uv[k])),
            wood,
            0.95,
        );
        let cabin = [0.0, 2.7];
        let roof = SEATS[1][0];
        self.oblong(own, cabin, [HALF - 0.45, 2.2], [DECK, roof], wood, 1.4);
        self.oblong(
            own,
            cabin,
            [HALF - 0.25, 2.4],
            [roof, roof + 0.14],
            Layer::Stripes,
            1.2,
        );
        for side in [-1.0, 1.0] {
            for v in [1.4, 2.7, 4.0] {
                let pane = [side * (HALF - 0.43), v];
                self.oblong(own, pane, [0.03, 0.35], [1.5, 2.1], Layer::Beam, 1.0);
            }
            let (a, b) = (own.at(side * HALF, FRONT), own.at(side * HALF, BACK));
            self.wall(a, b, [DECK, DECK + 0.8], Layer::Rail, [6.0, 1.0], 0.9);
            let lamp = [side * (HALF - 0.2), FRONT + 0.2];
            self.oblong(own, lamp, [0.06, 0.06], [DECK, 1.9], Layer::Beam, 1.0);
            self.oblong(own, lamp, [0.14, 0.14], [1.9, 2.35], Layer::FostLamp, 1.0);
            let team = own.beside(side * 0.75, -4.6);
            let step = step.map(|s| (s + side * 0.13 + 0.13).fract());
            self.egua(&team, step, true);
            let sway = 0.03 * swing(step, 0.0);
            let rope = [
                team.spot(0.0, 1.2, -1.8),
                own.spot(side * 0.3, DECK + 0.3 + sway, FRONT - 1.0),
            ];
            self.beam(rope[0], rope[1], 0.07, Layer::Cloth);
        }
        self.wall(
            own.at(-HALF, BACK),
            own.at(HALF, BACK),
            [DECK, DECK + 0.8],
            Layer::Rail,
            [2.0, 1.0],
            0.8,
        );
    }
}
