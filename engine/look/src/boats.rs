//! How Deltacross's big boats are built, the halls they leave from, and the bar in the water.

use crate::{Layer, Mesh, Watching, mesh::Own, sights::Stuff};
use town::{BOAT, Boat, Person, Roof, Thing};

/// How high the deck is, in metres.
const DECK: f32 = 0.9;
/// Farther than this, a boat is seen without what is small on it.
const FINE: f32 = 150.0;

impl Mesh {
    /// Adds the big boats, for an eye at one spot.
    pub fn boats(&mut self, boats: &[Boat], eye: [f32; 2]) {
        for b in boats {
            let far = (b.at[0] - eye[0]).hypot(b.at[1] - eye[1]);
            self.big_boat(&Own::facing(b.at, b.way), b, far < FINE);
        }
    }

    /// "6 Eguas pulling the boat dressed up", with "15 full wagons" on it (the World Lore, City.md).
    fn big_boat(&mut self, own: &Own, b: &Boat, fine: bool) {
        const ROWS: u8 = 3;
        let [w, d] = BOAT;
        self.oblong(own, [0.0; 2], [w, d], [0.0, DECK], Layer::Boards, 2.0);
        for side in [-1.0, 1.0] {
            let up = [DECK, DECK + 1.0];
            let (a, b) = (own.at(side * w, -d + 1.0), own.at(side * w, d - 1.0));
            self.wall(a, b, up, Layer::Rail, [d, 1.0], 0.9);
            // A gate at either end, as on the boat in the World Lore's picture.
            let v = side * (d - 0.6);
            for u in [-w + 0.3, w - 0.3] {
                self.oblong(own, [u, v], [0.25, 0.25], [DECK, 5.4], Layer::Beam, 1.5);
            }
            let bar = [w + 0.3, 0.3];
            self.oblong(own, [0.0, v], bar, [5.0, 5.9], Layer::Stripes, 1.0);
        }
        for n in 0..b.wagons {
            let (row, place) = (n % ROWS, n / ROWS);
            let u = (f32::from(row) - 1.0) * 3.3;
            let v = -d + 1.6 + f32::from(place) * 5.4;
            let first = self.corners.len();
            if fine {
                self.wagon(&own.beside(u, v), 0.0);
            } else {
                let cloth = Layer::Sight(Stuff::Cover);
                self.oblong(own, [u, v + 1.6], [0.85, 1.4], [0.6, 2.5], cloth, 1.4);
            }
            for c in &mut self.corners[first..] {
                c.at[1] += DECK;
            }
        }
        // They walk on the water, three on each side, and lean into their ropes.
        for side in [-1.0, 1.0] {
            for k in 0..3u8 {
                let v = -d + 2.0 + f32::from(k) * 5.0;
                let u = side * (w + 2.2);
                let team = own.beside(u, v);
                let step = b.step.map(|s| (s + f32::from(k) * 0.3).fract());
                self.egua(&team, step, fine);
                let blanket = [0.45, 0.62];
                let up = [0.95, 1.54];
                self.oblong(&team, [0.0, -2.35], blanket, up, Layer::Stripes, 0.6);
                let rope = own.spot(side * w, DECK + 0.6, v + 2.4);
                self.beam(team.spot(0.0, 1.3, -2.9), rope, 0.08, Layer::Cloth);
            }
        }
    }

    /// The roof of a crossing building: high over the road, with a striped front.
    pub(crate) fn hall_roof(&mut self, t: &Thing) {
        const EAVES: f32 = 5.0;
        let own = Own::of(t);
        let (w, d) = (t.w / 2.0, t.d / 2.0);
        let times = t.d / 4.0;
        for (side, shade) in [(-1.0, 0.86), (1.0, 1.0)] {
            self.quad(
                [
                    (
                        own.spot(side * (w + 0.9), EAVES - 0.4, -d - 0.8),
                        [0.0, 3.0],
                    ),
                    (
                        own.spot(side * (w + 0.9), EAVES - 0.4, d + 0.8),
                        [times, 3.0],
                    ),
                    (own.spot(0.0, t.high, d + 0.8), [times, 0.0]),
                    (own.spot(0.0, t.high, -d - 0.8), [0.0, 0.0]),
                ],
                Layer::Roof(Roof::Teal),
                shade,
            );
            let v = side * d;
            self.quad(
                [
                    (own.spot(-w, EAVES, v), [0.0, 1.5]),
                    (own.spot(w, EAVES, v), [t.w / 2.6, 1.5]),
                    (own.spot(0.02, t.high - 0.1, v), [t.w / 5.2, 0.0]),
                    (own.spot(-0.02, t.high - 0.1, v), [t.w / 5.2, 0.0]),
                ],
                Layer::Boards,
                0.9,
            );
            let sign = [w, 0.2];
            self.oblong(
                &own,
                [0.0, v],
                sign,
                [EAVES - 0.6, EAVES + 0.2],
                Layer::Stripes,
                1.0,
            );
        }
        // What holds it, across the road.
        for k in 0..=3u8 {
            let v = -d + t.d * f32::from(k) / 3.0;
            let up = [EAVES - 0.3, EAVES];
            self.oblong(&own, [0.0, v], [w, 0.15], up, Layer::Beam, 2.0);
        }
    }

    /// Boards as high as a person, and posts up to the roof.
    pub(crate) fn hall_side(&mut self, t: &Thing) {
        const POSTS: u8 = 6;
        let own = Own::of(t);
        let (w, d) = (t.w / 2.0, t.d / 2.0);
        self.oblong(&own, [0.0; 2], [w * 0.6, d], [0.0, 1.9], Layer::Boards, 1.9);
        for k in 0..=POSTS {
            let v = -d + t.d * f32::from(k) / f32::from(POSTS);
            self.oblong(&own, [0.0, v], [w, 0.25], [0.0, t.high], Layer::Beam, 1.5);
        }
    }

    /// A counter all around, under a white cloth.
    pub(crate) fn bar_stand(&mut self, t: &Thing) {
        const SIDES: usize = 10;
        let (m, r) = ([t.x, t.z], t.w / 2.0);
        self.ring(m, [r, r], [0.0, 1.05], Layer::Boards, 1.0, SIDES);
        self.ring(m, [r * 1.08, r * 0.6], [1.1, 1.1], Layer::Beam, 1.0, SIDES);
        self.ring(m, [0.07, 0.07], [0.0, t.high], Layer::Beam, 2.0, 5);
        let cover = Layer::Sight(Stuff::Cover);
        let eaves = t.high * 0.78;
        self.ring(m, [r * 1.9, 0.05], [eaves, t.high], cover, 1.0, SIDES);
        self.ring(
            m,
            [r * 1.9, r * 1.86],
            [eaves - 0.25, eaves],
            cover,
            0.3,
            SIDES,
        );
        // Jugs and bowls.
        let own = Own::of(t);
        for k in 0..6u8 {
            let (s, c) = (f32::from(k) * 1.05 + 0.3).sin_cos();
            let at = [c * r * 0.85, s * r * 0.85];
            let layer = [Layer::Clay, Layer::Sandstone, Layer::Quarter(1)][usize::from(k % 3)];
            let high = 1.3 + 0.1 * f32::from(k % 2);
            self.oblong(&own, at, [0.09, 0.09], [1.1, high], layer, 1.0);
        }
    }

    /// A striped cloth on a pole, and a lounger on either side of it.
    pub(crate) fn sunshade(&mut self, t: &Thing) {
        const SIDES: usize = 8;
        let (m, r) = ([t.x, t.z], t.w / 2.0);
        let own = Own::of(t);
        self.ring(m, [0.05, 0.05], [0.0, t.high], Layer::Beam, 2.0, 5);
        let eaves = t.high * 0.8;
        self.ring(m, [r, 0.04], [eaves, t.high], Layer::Stripes, 4.0, SIDES);
        for side in [-1.0, 1.0] {
            let u = side * 0.62;
            let cloth = Layer::Sight(Stuff::Cover);
            self.oblong(&own, [u, 0.0], [0.33, 0.95], [0.0, 0.32], cloth, 1.0);
            // Its back.
            self.beam(
                own.spot(u, 0.4, 0.5),
                own.spot(u, 0.8, 1.05),
                0.3,
                Layer::Quarter(2),
            );
        }
    }

    /// People who stand in the water: one sees them from the hips up.
    pub fn bathing(&mut self, people: &[Person], see: &Watching<'_>) {
        const NEAR: f32 = 0.9;
        /// How much of them is above the water.
        const OUT: f32 = 0.64;
        for p in people {
            let high = p.build.high;
            if self.somebody(p, -(1.0 - OUT) * high, see) {
                continue;
            }
            let eye = see.camera.eye;
            let to = [p.at[0] - eye[0], p.at[1] - eye[2]];
            if to[0].hypot(to[1]) < NEAR {
                continue;
            }
            let back = to[0] * p.way[0] + to[1] * p.way[1] > 0.0;
            let first = self.corners.len();
            let layer = Layer::Person(p.look, false, back);
            self.hang(p.at, 0.0, [high, high * OUT], layer);
            for c in &mut self.corners[first..] {
                c.uv[1] *= OUT;
            }
        }
    }
}
