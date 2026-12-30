//! The awning and the board of a shop, in the Atlas's colours.

use crate::Layer;
use crate::mesh::{Mesh, Own};
use atlas::{Colour, Front};
use town::Thing;
use town::shops::{ASIDE, AWNING, BOARD, EDGES, FOOT};

/// How wide one stripe is, and how far the cloth hangs down at the outer edge.
const STRIPES: usize = 8;
const HEM: f32 = 0.22;

impl Mesh {
    pub(crate) fn shop(&mut self, t: &Thing, front: &Front) {
        let own = Own::of(t);
        let [wide, out] = AWNING;
        let [low, high] = EDGES;
        let stripe = wide / STRIPES as f32;
        for n in 0..STRIPES {
            let (a, b) = (
                wide / 2.0 - stripe * n as f32,
                wide / 2.0 - stripe * (n + 1) as f32,
            );
            let cloth = [
                (own.spot(a, low, -out), [0.0, 1.0]),
                (own.spot(b, low, -out), [0.5, 1.0]),
                (own.spot(b, high, -0.02), [0.5, 0.0]),
                (own.spot(a, high, -0.02), [0.0, 0.0]),
            ];
            let hem = [
                (own.spot(a, low - HEM, -out), [0.0, 0.2]),
                (own.spot(b, low - HEM, -out), [0.5, 0.2]),
                (own.spot(b, low, -out), [0.5, 0.0]),
                (own.spot(a, low, -out), [0.0, 0.0]),
            ];
            self.painted(front.awning[n % 2], |mesh| {
                mesh.quad(cloth, Layer::Grain, 0.95);
                mesh.quad(hem, Layer::Grain, 0.85);
            });
        }
        // The board hangs flat on the wall, and its picture is painted on it dot by dot.
        let half = BOARD / 2.0;
        let up = [FOOT, FOOT + BOARD];
        self.oblong(
            &own.beside(ASIDE, -0.05),
            [0.0; 2],
            [half, 0.05],
            up,
            Layer::Beam,
            1.0,
        );
        let mut plate = |[x0, x1]: [f32; 2], [y0, y1]: [f32; 2], v: f32, colour: Colour| {
            let at = |x: f32| own.at(ASIDE + half - x, v);
            self.painted(colour, |mesh| {
                mesh.wall(
                    at(x0),
                    at(x1),
                    [up[1] - y1, up[1] - y0],
                    Layer::Grain,
                    [0.3; 2],
                    1.0,
                );
            });
        };
        const RIM: f32 = 0.07;
        let inner = [RIM, BOARD - RIM];
        plate(inner, inner, -0.12, front.board);
        let (dots, [across, down]) = front.dots();
        let size = (BOARD - 4.0 * RIM) / across.max(down).max(1) as f32;
        for ([x, y], colour) in dots {
            let from = |n: usize, of: usize| (BOARD - size * of as f32) / 2.0 + size * n as f32;
            let (x, y) = (from(x, across), from(y, down));
            plate([x, x + size], [y, y + size], -0.14, colour);
        }
    }

    /// Gives everything that is built in here one colour.
    fn painted(&mut self, colour: Colour, build: impl FnOnce(&mut Mesh)) {
        let from = self.corners.len();
        build(self);
        for v in &mut self.corners[from..] {
            v.paint = crate::mesh::paint_of(colour.0);
        }
    }
}
