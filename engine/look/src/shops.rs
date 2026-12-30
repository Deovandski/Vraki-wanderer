//! The awning and the board of a shop, in the Atlas's colours.

use crate::Layer;
use crate::mesh::{Mesh, Own};
use atlas::{Colour, Front};
use town::Thing;
use town::shops::{ASIDE, AWNING, BOARD, CLOTH, EDGES, FOOT, STALL_BOARD};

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
        // The board hangs flat on the wall.
        self.sign(&own, front, [ASIDE, -0.05], FOOT, BOARD);
    }

    /// A stall at a market: striped cloth over four posts, a counter with something on it, and the board over the cloth.
    pub(crate) fn stall(&mut self, t: &Thing, front: &Front) {
        let own = Own::of(t);
        let (w, d) = (t.w / 2.0, t.d / 2.0);
        let [low, high] = CLOTH;
        for (u, v) in [(-w, -d), (w, -d), (w, d), (-w, d)] {
            let up = if v < 0.0 { low } else { high };
            let m = [u * 0.94, v * 0.92];
            self.oblong(&own, m, [0.06; 2], [0.0, up], Layer::Beam, up);
        }
        self.oblong(
            &own,
            [0.0, 0.3 - d],
            [w * 0.94, 0.3],
            [0.0, 0.95],
            Layer::Boards,
            0.95,
        );
        const STRIPES: usize = 6;
        let stripe = t.w / STRIPES as f32;
        for n in 0..STRIPES {
            let (a, b) = (w - stripe * n as f32, w - stripe * (n + 1) as f32);
            let cloth = [
                (own.spot(a, low, -d - 0.2), [0.0, 1.0]),
                (own.spot(b, low, -d - 0.2), [0.5, 1.0]),
                (own.spot(b, high, d), [0.5, 0.0]),
                (own.spot(a, high, d), [0.0, 0.0]),
            ];
            let hem = [
                (own.spot(a, low - HEM, -d - 0.2), [0.0, 0.2]),
                (own.spot(b, low - HEM, -d - 0.2), [0.5, 0.2]),
                (own.spot(b, low, -d - 0.2), [0.5, 0.0]),
                (own.spot(a, low, -d - 0.2), [0.0, 0.0]),
            ];
            self.painted(front.awning[n % 2], |mesh| {
                mesh.quad(cloth, Layer::Grain, 0.95);
                mesh.quad(hem, Layer::Grain, 0.85);
            });
        }
        // What is sold there has the colours of its picture.
        let (dots, _) = front.dots();
        for n in 0..5usize {
            let Some((_, colour)) = dots.get(n * dots.len() / 5) else {
                continue;
            };
            let u = (n as f32 - 2.0) * 0.5;
            let tall = [0.24, 0.16, 0.3, 0.2, 0.26][n];
            self.painted(*colour, |mesh| {
                mesh.oblong(
                    &own,
                    [u, 0.3 - d],
                    [0.16, 0.13],
                    [0.95, 0.95 + tall],
                    Layer::Grain,
                    tall,
                );
            });
        }
        self.sign(&own, front, [0.0, -d - 0.14], low, STALL_BOARD);
    }

    /// A board with a shop's picture on it, painted dot by dot.
    fn sign(&mut self, own: &Own, front: &Front, [aside, v]: [f32; 2], foot: f32, size: f32) {
        let half = size / 2.0;
        let up = [foot, foot + size];
        self.oblong(
            &own.beside(aside, v),
            [0.0; 2],
            [half, 0.05],
            up,
            Layer::Beam,
            1.0,
        );
        let mut plate = |[x0, x1]: [f32; 2], [y0, y1]: [f32; 2], out: f32, colour: Colour| {
            let at = |x: f32| own.at(aside + half - x, v - out);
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
        let inner = [RIM, size - RIM];
        plate(inner, inner, 0.07, front.board);
        let (dots, [across, down]) = front.dots();
        let dot = (size - 4.0 * RIM) / across.max(down).max(1) as f32;
        for ([x, y], colour) in dots {
            let from = |n: usize, of: usize| (size - dot * of as f32) / 2.0 + dot * n as f32;
            let (x, y) = (from(x, across), from(y, down));
            plate([x, x + dot], [y, y + dot], 0.09, colour);
        }
    }

    /// Gives everything that is built in here one colour.
    pub(crate) fn painted(&mut self, colour: Colour, build: impl FnOnce(&mut Mesh)) {
        let from = self.corners.len();
        build(self);
        for v in &mut self.corners[from..] {
            v.paint = crate::mesh::paint_of(colour.0);
        }
    }
}
