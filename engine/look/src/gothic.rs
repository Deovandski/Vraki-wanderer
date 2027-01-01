//! The buildings of Forway's own, such as its nine schools: "black with red corners" (the World Lore, City.md), and built
//! like an embassy: two steps of stone with flat roofs, a band at each floor, and battlements (`styles` in the Atlas's
//! `models/houses.json`).

use crate::Layer;
use crate::mesh::{Mesh, Own, shade_of};
use atlas::Colour;
use town::{Building, Door, Gothic, Thing, Wall};

/// How high a floor is, and about how wide the piece of a wall is that has one window.
const FLOOR: f32 = 3.0;
/// The window in the texture of a house's wall, without the wall around it: left, top, right and bottom.
const WINDOW: [f32; 4] = [9.0 / 32.0, 9.0 / 32.0, 23.0 / 32.0, 22.0 / 32.0];
/// The door in such a texture.
const DOOR: [f32; 4] = [9.0 / 32.0, 7.0 / 32.0, 23.0 / 32.0, 1.0];
/// How much of the building the upper step takes away at its ends, and at its front and its back.
const BACK: [f32; 2] = [0.16, 0.2];
/// How far the bands, and then the corners, come out of the wall.
const BAND: f32 = 0.08;
const CORNER: f32 = 0.14;

fn colour(c: u32) -> Colour {
    let [_, r, g, b] = c.to_be_bytes();
    Colour([r, g, b])
}

impl Mesh {
    pub(crate) fn gothic(&mut self, t: &Thing, b: Building, g: Gothic, opens: Option<&Door>) {
        let own = Own::of(t);
        let half = [t.w / 2.0, t.d / 2.0];
        self.gothic_front(&own, half, b, g, opens);
        for f in 1..b.floors {
            let y = f32::from(f) * FLOOR;
            let out = half.map(|v| v + BAND);
            self.painted(colour(g.bands), |m| {
                m.oblong(&own, [0.0; 2], out, [y - 0.12, y + 0.12], Layer::Grain, 4.0);
            });
        }
        self.crown(&own, half, [0.0, t.high], g);
        let upper = [half[0] * (1.0 - BACK[0]), half[1] * (1.0 - BACK[1])];
        let up = [t.high, t.high + Gothic::TOP];
        self.painted(colour(g.walls), |m| {
            m.oblong(&own, [0.0; 2], upper, up, Layer::Stone, 2.0);
        });
        for side in 0..4 {
            self.gothic_windows(&own, upper, side, up[0] - 0.1, None);
        }
        self.crown(&own, upper, up, g);
    }

    /// The walls of its lower step, with the windows and the door.
    fn gothic_front(
        &mut self,
        own: &Own,
        half: [f32; 2],
        b: Building,
        g: Gothic,
        opens: Option<&Door>,
    ) {
        let (top, front) = (f32::from(b.floors) * FLOOR, usize::from(b.door));
        for side in 0..4 {
            let (from, to, bays) = bays_of(own, half, side);
            let spot = |n: usize| {
                let on = n as f32 / bays as f32;
                [0, 1].map(|i| from[i] + (to[i] - from[i]) * on)
            };
            let shade = shade_of([(to[0] - from[0]), 0.0].map(|v| v / gap(from, to)));
            let mut stone = |n: [usize; 2], up: [f32; 2]| {
                let [a, b] = n.map(spot);
                let times = [gap(a, b) / 2.0, (up[1] - up[0]) / 2.0];
                self.painted(colour(g.walls), |m| {
                    m.wall(a, b, up, Layer::Stone, times, shade);
                });
            };
            let door = bays / 2;
            if side == front {
                stone([0, door], [0.0, FLOOR]);
                stone([door + 1, bays], [0.0, FLOOR]);
                stone([0, bays], [FLOOR, top]);
                let bay = [spot(door), spot(door + 1)];
                if let Some(d) = opens {
                    self.painted(colour(g.walls), |m| {
                        m.around_a_door(bay, FLOOR, (d, 0), Layer::Stone, shade);
                    });
                    self.door_frame(d);
                } else {
                    stone([door, door + 1], [0.0, FLOOR]);
                    self.cut_out(bay, 0.0, DOOR, Layer::Door(Wall::Dark), shade);
                }
            } else {
                stone([0, bays], [0.0, top]);
            }
            for f in 0..b.floors {
                let but = (side == front && f == 0).then_some(door);
                self.gothic_windows(own, half, side, f32::from(f) * FLOOR, but);
            }
        }
    }

    /// The windows of one side on one floor, without the one of the bay `but`.
    fn gothic_windows(
        &mut self,
        own: &Own,
        half: [f32; 2],
        side: usize,
        foot: f32,
        but: Option<usize>,
    ) {
        let (from, to, bays) = bays_of(own, half, side);
        let shade = shade_of([(to[0] - from[0]), 0.0].map(|v| v / gap(from, to)));
        let spot = |n: usize| {
            let on = n as f32 / bays as f32;
            [0, 1].map(|i| from[i] + (to[i] - from[i]) * on)
        };
        for n in (0..bays).filter(|n| Some(*n) != but) {
            let bay = [spot(n), spot(n + 1)];
            self.cut_out(bay, foot, WINDOW, Layer::Window(Wall::Dark), shade);
        }
    }

    /// A part of a texture, right before the bay of a wall that it would fill.
    fn cut_out(
        &mut self,
        [a, b]: [[f32; 2]; 2],
        foot: f32,
        [u0, v0, u1, v1]: [f32; 4],
        layer: Layer,
        shade: f32,
    ) {
        const OUT: f32 = 0.03;
        let long = gap(a, b);
        let along = [0, 1].map(|i| (b[i] - a[i]) / long);
        let out = [along[1], -along[0]];
        // As wide as in a bay of its own size, however wide this one is.
        let spot = |u: f32, v: f32| {
            let on = long / 2.0 + (u - 0.5) * FLOOR;
            let [x, z] = [0, 1].map(|i| a[i] + along[i] * on + out[i] * OUT);
            ([x, foot + (1.0 - v) * FLOOR, z], [u, v])
        };
        self.quad(
            [spot(u0, v1), spot(u1, v1), spot(u1, v0), spot(u0, v0)],
            layer,
            shade,
        );
    }

    /// What is around one of its steps: the band along its flat roof, the battlements on that, and the four corners.
    fn crown(&mut self, own: &Own, half: [f32; 2], [low, high]: [f32; 2], g: Gothic) {
        const THICK: f32 = 0.2;
        let roof = high + 0.3;
        let tip = high + Gothic::BATTLEMENTS;
        let out = half.map(|v| v + BAND);
        self.painted(colour(g.bands), |m| {
            m.oblong(own, [0.0; 2], out, [high - 0.2, roof], Layer::Grain, 4.0);
        });
        self.painted(colour(g.walls), |m| {
            for (along, across) in [(0, 1), (1, 0)] {
                // One every two metres, and as much room between them.
                let count = (half[along] * 2.0 / 2.0).round().max(2.0) as usize;
                let step = half[along] * 2.0 / count as f32;
                for n in 1..count {
                    for side in [-1.0, 1.0] {
                        let mut at = [0.0; 2];
                        at[along] = n as f32 * step - half[along];
                        at[across] = side * (half[across] - THICK + BAND);
                        let mut size = [THICK; 2];
                        size[along] = step * 0.27;
                        m.oblong(own, at, size, [roof, tip], Layer::Stone, 2.0);
                    }
                }
            }
        });
        const WIDE: f32 = 0.3;
        self.painted(colour(g.corners), |m| {
            for (u, v) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let at = [u * (half[0] + CORNER - WIDE), v * (half[1] + CORNER - WIDE)];
                m.oblong(own, at, [WIDE; 2], [low, tip + 0.1], Layer::Grain, 2.0);
            }
        });
    }
}

/// Where one side of a building begins and ends, and how many bays it has.
fn bays_of(own: &Own, [w, d]: [f32; 2], side: usize) -> ([f32; 2], [f32; 2], usize) {
    let p = [(-w, -d), (w, -d), (w, d), (-w, d)].map(|(u, v)| own.at(u, v));
    let (from, to) = (p[side], p[(side + 1) % 4]);
    (from, to, (gap(from, to) / FLOOR).round().max(1.0) as usize)
}

fn gap(a: [f32; 2], b: [f32; 2]) -> f32 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}
