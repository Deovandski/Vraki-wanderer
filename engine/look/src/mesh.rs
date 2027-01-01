//! Things as triangles.

use crate::chance;
use crate::{Layer, Watching};
use std::f32::consts::TAU;
use town::{
    Bay, Building, CAVE_RISE, Door, Finish, Furniture, GALLERY, LAMP, LIGHTHOUSE_SIDES, Person,
    Roof, Sprite, Stand, Sting, TREE_FOOT, Thing, Wall, cave_roof,
};

/// A corner of a triangle.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vertex {
    /// Where it is, in the town's metres.
    pub at: [f32; 3],
    /// Where on its texture it is; past 1 the texture repeats.
    pub uv: [f32; 2],
    /// How far a flat picture's corner lies to the right of `at`, seen by whoever looks. 0 for everything solid.
    pub side: f32,
    /// The place of its texture in [`crate::textures`].
    pub layer: u8,
    /// How much light its side of the thing gets, from 0 to 1.
    pub shade: f32,
    /// A colour over that of its texture, five bits of red, six of green and five of blue: [`colour_of`]. 0 for none.
    pub paint: u16,
}

/// A colour in the 16 bits of [`Vertex::paint`]. Black becomes the darkest blue, because 0 means none.
pub(crate) fn paint_of([r, g, b]: [u8; 3]) -> u16 {
    let part = |v: u8, most: u32| (u32::from(v) * most + 127) / 255;
    (part(r, 31) << 11 | part(g, 63) << 5 | part(b, 31)).max(1) as u16
}

/// What a [`Vertex::paint`] does to the colours under it. `things.vert` does the same: change both.
pub fn colour_of(paint: u16) -> [f32; 3] {
    if paint == 0 {
        return [1.0; 3];
    }
    let part = |shift: u16, most: u16| f32::from(paint >> shift & most) / f32::from(most);
    [part(11, 31), part(5, 63), part(0, 31)]
}

/// How much a corner of a model looks to the south, once the model is turned.
fn way_south(way: [f32; 3], s: f32, c: f32) -> f32 {
    -way[0] * s - way[2] * c
}

/// Triangles, three corners each.
#[derive(Debug, Clone, Default)]
pub struct Mesh {
    /// The corners.
    pub corners: Vec<Vertex>,
}

/// How high a floor is.
const FLOOR: f32 = 3.0;

/// The three bays of a wall: with nothing in it, with a window, and with a door.
pub(crate) fn walls(finish: Finish) -> [Layer; 3] {
    match finish {
        Finish::Cream => [Layer::RoomWall, Layer::RoomWindow, Layer::RoomDoor],
        Finish::White => [Layer::WhiteWall, Layer::WhiteWindow, Layer::WhiteDoor],
        Finish::Black => [Layer::ForwayWall, Layer::ForwayWindow, Layer::ForwayDoor],
        Finish::Brick => [Layer::PaperWall, Layer::PaperWindow, Layer::PaperDoor],
    }
}

/// The middle of whatever glows in a model, if something does.
pub(crate) fn middle_of_its_light(model: &atlas::Model) -> Option<[f32; 3]> {
    let lit = || model.corners.iter().filter(|c| c.glows);
    let count = lit().count() as f32;
    (count > 0.0).then(|| [0, 1, 2].map(|k| lit().map(|c| c.at[k]).sum::<f32>() / count))
}

/// Half the width of the lamp beside a door, how tall it is, and how high over the foot of the wall it hangs, in metres.
const LAMP_HALF: f32 = 0.19;
const LAMP_TALL: f32 = 0.62;
const LAMP_UP: f32 = 1.75;

/// How far along its wall the lamp beside a door hangs, and the spot that far along it and this far out of it.
fn beside_the_door(p: [[f32; 2]; 4], side: usize) -> (f32, impl Fn(f32, f32) -> [f32; 2]) {
    let (m, n) = (p[side], p[(side + 1) % 4]);
    let long = (n[0] - m[0]).hypot(n[1] - m[1]);
    let along = [(n[0] - m[0]) / long, (n[1] - m[1]) / long];
    // Its walls go clockwise, so this is the way out of the house.
    let out = [along[1], -along[0]];
    let bays = (long / FLOOR).round().max(1.0);
    let bay = long / bays;
    // Where the bay of the door begins, on the beam there.
    let u = ((bays / 2.0).floor() * bay).max(LAMP_HALF + 0.1);
    (u, move |u, far| {
        [0, 1].map(|k| m[k] + along[k] * u + out[k] * far)
    })
}

/// Where the light of the lamp beside the door of a house comes from: east, over the ground, and south.
pub(crate) fn light_of_a_door(t: &Thing, b: Building) -> [f32; 3] {
    let (own, w, d) = (Own::of(t), t.w / 2.0, t.d / 2.0);
    let p = [own.at(-w, -d), own.at(w, -d), own.at(w, d), own.at(-w, d)];
    let (u, spot) = beside_the_door(p, usize::from(b.door));
    let foot = if b.stilts && b.gothic.is_none() {
        1.6
    } else {
        0.0
    };
    let [east, south] = spot(u, 0.6);
    [east, foot + LAMP_UP + LAMP_TALL / 2.0, south]
}

/// The light on a wall, by which way it runs.
pub(crate) fn shade_of(way: [f32; 2]) -> f32 {
    0.72 + 0.28 * way[0].abs()
}

impl Mesh {
    /// How many triangles there are.
    pub fn triangles(&self) -> usize {
        self.corners.len() / 3
    }

    /// A model of the Atlas where its thing stands. Its colours are its own, with a grain of as many dots to the metre
    /// as a wall has.
    pub(crate) fn model(&mut self, t: &Thing, model: &atlas::Model) {
        const TIMES: f32 = 1.0 / 3.0;
        let (s, c) = t.turn.sin_cos();
        for corners in model.corners.as_chunks::<3>().0 {
            // The way that the whole triangle looks says from which side its grain is painted on.
            let sum = [0, 1, 2].map(|k| corners.iter().map(|c| c.way[k]).sum::<f32>().abs());
            for v in corners {
                let [x, y, z] = v.at;
                let uv = if sum[1] >= sum[0].max(sum[2]) {
                    [x, z]
                } else if sum[0] > sum[2] {
                    [z, y]
                } else {
                    [x, y]
                };
                let [east, south] = town::turned(t, [x, z]);
                // As the walls have it: most light from above and from the south.
                let shade = 0.78 + 0.16 * v.way[1] + 0.06 * way_south(v.way, s, c);
                self.corners.push(Vertex {
                    at: [east, y, south],
                    uv: uv.map(|v| v * TIMES),
                    side: 0.0,
                    layer: if v.glows { Layer::Glow } else { Layer::Grain }.index() as u8,
                    shade: if v.glows { 1.0 } else { shade.clamp(0.5, 1.0) },
                    paint: paint_of(v.colour),
                });
            }
        }
    }

    /// The light around whatever glows in a model. One only sees it while lamps are lit. For somebody near it, it has four
    /// times as many dots.
    pub(crate) fn shine(&mut self, t: &Thing, model: &atlas::Model, near: bool) {
        const LIT: f32 = 1.1;
        let Some([x, y, z]) = middle_of_its_light(model) else {
            return;
        };
        let [east, south] = town::turned(t, [x, z]);
        let mut piece = |layer: Layer, [s0, s1]: [f32; 2], [u0, u1]: [f32; 2]| {
            let q = [
                (s0, u0, [0.0, 0.0]),
                (s1, u0, [1.0, 0.0]),
                (s1, u1, [1.0, 1.0]),
            ];
            let q = [q[0], q[1], q[2], q[0], q[2], (s0, u1, [0.0, 1.0])];
            self.corners.extend(q.map(|(side, up, uv)| Vertex {
                at: [east, y + LIT * up, south],
                uv,
                side: side * LIT,
                layer: layer.index() as u8,
                shade: 1.0,
                paint: 0,
            }));
        };
        if near {
            // One quarter, and the same in three mirrors.
            for (side, up) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
                piece(Layer::HaloQuarter, [0.0, side], [0.0, up]);
            }
        } else {
            piece(Layer::Halo, [-1.0, 1.0], [-1.0, 1.0]);
        }
    }

    pub(crate) fn quad(&mut self, q: [([f32; 3], [f32; 2]); 4], layer: Layer, shade: f32) {
        let layer = layer.index() as u8;
        for k in [0, 1, 2, 0, 2, 3] {
            let (at, uv) = q[k];
            self.corners.push(Vertex {
                at,
                uv,
                side: 0.0,
                layer,
                shade,
                paint: 0,
            });
        }
    }

    /// An upright piece of wall from one spot to another, with its texture `n` times along and `m` times up.
    pub(crate) fn wall(
        &mut self,
        a: [f32; 2],
        b: [f32; 2],
        [low, high]: [f32; 2],
        layer: Layer,
        [n, m]: [f32; 2],
        shade: f32,
    ) {
        self.quad(
            [
                ([a[0], low, a[1]], [0.0, m]),
                ([b[0], low, b[1]], [n, m]),
                ([b[0], high, b[1]], [n, 0.0]),
                ([a[0], high, a[1]], [0.0, 0.0]),
            ],
            layer,
            shade,
        );
    }

    /// Everybody in the street, seen from one spot. They move, so they are made anew for every picture.
    pub fn of_people(people: &[Person], see: &Watching<'_>) -> Mesh {
        let eye = [see.camera.eye[0], see.camera.eye[2]];
        /// Nearer than this, somebody's coat would fill the picture.
        const NEAR: f32 = 1.2;
        /// An innkeeper stands still, and one talks to them.
        const NEAR_KEEPER: f32 = 0.7;
        let mut mesh = Mesh::default();
        for p in people {
            if mesh.somebody(p, 0.0, see) {
                continue;
            }
            let to = [p.at[0] - eye[0], p.at[1] - eye[1]];
            if to[0].hypot(to[1]) < if p.stays { NEAR_KEEPER } else { NEAR } {
                continue;
            }
            let back = to[0] * p.way[0] + to[1] * p.way[1] > 0.0;
            let high = p.build.high;
            mesh.picture(p.at, high, high, Layer::Person(p.look, p.step, back));
        }
        mesh
    }

    /// Adds what is this much higher than where it was made.
    pub fn higher(&mut self, other: Mesh, up: f32) {
        let raised = other.corners.into_iter().map(|mut v| {
            v.at[1] += up;
            v
        });
        self.corners.extend(raised);
    }

    /// Adds the Sweet Stings in the air, seen from one spot.
    pub fn swarming(&mut self, stings: &[Sting], eye: [f32; 2]) {
        /// How long a sting is, in metres.
        const LONG: f32 = 2.0;
        /// Nearer than this, one would fill the picture.
        const NEAR: f32 = 3.0;
        for s in stings {
            let to = [s.at[0] - eye[0], s.at[1] - eye[1]];
            if to[0].hypot(to[1]) < NEAR {
                continue;
            }
            // Does it cross the picture to the left?
            let left = to[0] * s.way[1] - to[1] * s.way[0] < 0.0;
            self.hang(s.at, s.high, [LONG, LONG], Layer::Sting(left, s.up));
        }
    }

    /// Adds a thing's triangles.
    pub fn stand(&mut self, t: &Thing) {
        match t.stand {
            Stand::Building(b) => self.building(t, b, None),
            Stand::Lighthouse => self.lighthouse(t),
            Stand::Tower(roof) => self.tower(t, roof),
            Stand::Ruin => self.ruin(t),
            Stand::Rampart => self.rampart(t),
            Stand::Gatehouse => self.gatehouse(t),
            Stand::GateTower => self.gate_tower(t),
            Stand::Embassy => self.embassy(t),
            Stand::Palace => self.palace(t),
            Stand::BrickCastle => self.brick_castle(t),
            Stand::BrickTower => self.brick_tower(t),
            Stand::TastyleafTree => {
                self.great_tree(t, [Layer::Bark, Layer::Leaves, Layer::LeavesBelow]);
            }
            Stand::GreatTree => {
                self.great_tree(t, [Layer::OldBark, Layer::GreenLeaves, Layer::GreenBelow])
            }
            Stand::Castle(roof) => self.castle(t, roof),
            Stand::GrandHall => self.grand_hall(t),
            Stand::Crag { cold } => self.crag(t, cold),
            Stand::MountainDoor => self.way_in(t, Layer::BlackDoor),
            Stand::GreatDoor => self.great_door(t),
            Stand::CaveWall => self.cave_wall(t),
            Stand::CaveRoof => self.cave_roof(t),
            Stand::CaveSpike => self.cave_spike(t),
            Stand::Seats => self.seats(t),
            Stand::Atrium => self.atrium(t),
            Stand::HallWall => self.hall_wall(t),
            Stand::LiftShaft => self.lift_shaft(t),
            Stand::Room { finish, door } => self.room(t, finish, door, None),
            Stand::Storey(f) => self.storey(t, &f, None),
            Stand::Steps { right } => self.home_steps(t, right),
            Stand::Railing { right, front } => self.home_railing(t, right, front),
            Stand::Panel(finish, bay) => self.panel(t, finish, bay),
            Stand::Slab {
                finish,
                round,
                lamps,
            } => self.slab(t, finish, round, lamps),
            Stand::Flight { up, finish } => self.flight(t, up, finish),
            Stand::Furniture(f) => self.furniture(t, f),
            Stand::Piece(p) => self.piece(t, p),
            Stand::Ferry => self.ferry(t),
            Stand::Lift => self.way_in(t, Layer::LiftDoor),
            Stand::Stairs { up: true } => self.way_in(t, Layer::StairsUp),
            Stand::Stairs { up: false } => self.way_in(t, Layer::StairsDown),
            Stand::Hive | Stand::Nest => self.hive(t),
            Stand::Pyramid => self.pyramid(t),
            Stand::SmartLadies => self.smart_ladies(t),
            Stand::Arch => self.arch(t),
            Stand::MillWheel => self.mill_wheel(t),
            Stand::CastleHouse => self.castle_house(t),
            Stand::CastleTower => self.castle_tower(t),
            Stand::Chimney => self.chimney(t),
            Stand::Fountain => self.fountain(t),
            // `Scene::mesh` has the models.
            // They are more than a thing knows: `Scene` has them.
            Stand::Model(_) | Stand::Shop(_) | Stand::Stall(_) => {}
            Stand::Wall(_) | Stand::Face(_) | Stand::Fitting { .. } => {}
            Stand::Sight(s) => self.sight(t, s),
            Stand::Sprite(s) => self.sprite(t, s),
        }
    }

    /// A house. When it has a door that opens, there is a hole in its wall for that.
    pub(crate) fn building(&mut self, t: &Thing, b: Building, opens: Option<&Door>) {
        if let Some(g) = b.gothic {
            self.gothic(t, b, g, opens);
            if b.lamp {
                let (own, w, d) = (Own::of(t), t.w / 2.0, t.d / 2.0);
                let p = [own.at(-w, -d), own.at(w, -d), own.at(w, d), own.at(-w, d)];
                self.door_lamp(p, usize::from(b.door), 0.0, t.high);
            }
            return;
        }
        let own = Own::of(t);
        let (w, d) = (t.w / 2.0, t.d / 2.0);
        let foot = if b.stilts { 1.6 } else { 0.0 };
        let p = [own.at(-w, -d), own.at(w, -d), own.at(w, d), own.at(-w, d)];
        for side in 0..4 {
            let (m, n) = (p[side], p[(side + 1) % 4]);
            let long = if side % 2 == 0 { t.w } else { t.d };
            let shade = shade_of([(n[0] - m[0]) / long, 0.0]);
            let bays = (long / FLOOR).round().max(1.0) as usize;
            let spot = |k: usize| {
                let u = k as f32 / bays as f32;
                [m[0] + (n[0] - m[0]) * u, m[1] + (n[1] - m[1]) * u]
            };
            // Every bay has the same window, so a wall is one piece with its texture repeated, but for the one with the
            // door.
            let mut piece = |from: usize, to: usize, floors: [u8; 2], layer: Layer| {
                if from < to && floors[0] < floors[1] {
                    let up = floors.map(|f| foot + f32::from(f) * FLOOR);
                    let times = [(to - from) as f32, f32::from(floors[1] - floors[0])];
                    self.wall(spot(from), spot(to), up, layer, times, shade);
                }
            };
            let window = Layer::Window(b.wall);
            if side == usize::from(b.door) {
                let door = bays / 2;
                piece(0, door, [0, 1], window);
                if opens.is_none() {
                    piece(door, door + 1, [0, 1], Layer::Door(b.wall));
                }
                piece(door + 1, bays, [0, 1], window);
                piece(0, bays, [1, b.floors], window);
                if let Some(d) = opens {
                    let bay = [spot(door), spot(door + 1)];
                    self.around_a_door(bay, FLOOR, (d, 0), Layer::Door(b.wall), shade);
                    self.door_frame(d);
                }
            } else {
                piece(0, bays, [0, b.floors], window);
            }
        }
        if b.stilts {
            for q in p {
                for (dx, dz) in [(0.12, 0.0), (0.0, 0.12)] {
                    let (a, b) = ([q[0] - dx, q[1] - dz], [q[0] + dx, q[1] + dz]);
                    self.wall(a, b, [-0.5, foot], Layer::Boards, [0.2, 1.0], 0.7);
                }
            }
        }
        self.gable_roof(&own, [w, d], foot + t.high, b.roof, b.wall);
        if b.lamp {
            self.door_lamp(p, usize::from(b.door), foot, t.high);
        }
        // A castle has its towers, and none of them in front of its door.
        if t.w > 40.0 && b.floors >= 5 {
            for u in [-w, 0.0, w] {
                let m = own.at(u, if u == 0.0 { d } else { 0.0 });
                let r = if u == 0.0 { 6.5 } else { 5.0 };
                let high = t.high + if u == 0.0 { 22.0 } else { 13.0 };
                self.ring(m, [r, r], [0.0, high], Layer::Stone, high / 6.0, 10);
                self.ring(
                    m,
                    [r + 1.0, 0.05],
                    [high, high + 9.0],
                    Layer::Roof(b.roof),
                    2.0,
                    10,
                );
            }
        }
    }

    /// The fost lamp on the wall beside a door, with its light on the wall behind it.
    fn door_lamp(&mut self, p: [[f32; 2]; 4], side: usize, foot: f32, high: f32) {
        const HALF: f32 = LAMP_HALF;
        const TALL: f32 = LAMP_TALL;
        const LIT: f32 = 1.5;
        let (u, spot) = beside_the_door(p, side);
        // Beside the door, for the name of a place hangs over it.
        let y = foot + LAMP_UP;
        let up = [y, y + TALL];
        let deep = 2.0 * HALF;
        self.wall(
            spot(u - HALF, deep),
            spot(u + HALF, deep),
            up,
            Layer::FostLamp,
            [1.0; 2],
            1.0,
        );
        for u in [u - HALF, u + HALF] {
            self.wall(
                spot(u, 0.0),
                spot(u, deep),
                up,
                Layer::FostLamp,
                [1.0; 2],
                0.85,
            );
        }
        let middle = y + TALL / 2.0;
        // Not over the eaves, where there is no wall.
        let lit = LIT.min(foot + high - middle);
        let (a, b) = (spot(u - lit, 0.03), spot(u + lit, 0.03));
        self.wall(
            a,
            b,
            [middle - lit, middle + lit],
            Layer::Halo,
            [1.0; 2],
            1.0,
        );
    }

    /// A fost lamp that hangs from the ceiling of a room.
    pub(crate) fn hanging_lamp(&mut self, m: [f32; 2], high: f32) {
        const HALF: f32 = 0.2;
        let up = [high - 1.0, high - 0.4];
        let p = [[-HALF, -HALF], [HALF, -HALF], [HALF, HALF], [-HALF, HALF]];
        let p = p.map(|q| [m[0] + q[0], m[1] + q[1]]);
        for k in 0..4 {
            self.wall(p[k], p[(k + 1) % 4], up, Layer::FostLamp, [1.0; 2], 1.0);
        }
        self.hang(m, high - 0.4, [0.06, 0.4], Layer::DarkStone);
    }

    /// Two slopes along the longer side, and the gables under their ends.
    fn gable_roof(&mut self, own: &Own, half: [f32; 2], top: f32, roof: Roof, wall: Wall) {
        const OVER: f32 = 0.4;
        let along = half[0] >= half[1];
        let (long, short) = if along {
            (half[0], half[1])
        } else {
            (half[1], half[0])
        };
        let at = |u: f32, v: f32| if along { own.at(u, v) } else { own.at(-v, u) };
        let rise = (short * 0.84).min(6.0);
        let (eaves, ridge) = (top - 0.12, top + rise);
        let drop = OVER * rise / short;
        let (a, b) = (long + OVER, short + OVER);
        let tiles = [a / 1.6, (b.hypot(rise) / 3.2).max(1.0)];
        for (side, shade) in [(-1.0, 0.82), (1.0, 1.0)] {
            let (p, q) = (at(-a, side * b), at(a, side * b));
            let (r, s) = (at(a, 0.0), at(-a, 0.0));
            self.quad(
                [
                    ([p[0], eaves - drop, p[1]], [0.0, tiles[1]]),
                    ([q[0], eaves - drop, q[1]], [tiles[0], tiles[1]]),
                    ([r[0], ridge, r[1]], [tiles[0], 0.0]),
                    ([s[0], ridge, s[1]], [0.0, 0.0]),
                ],
                Layer::Roof(roof),
                shade,
            );
            let (p, q) = (at(side * long, -short), at(side * long, short));
            let r = at(side * long, 0.0);
            let layer = Layer::Gable(wall).index() as u8;
            for (at, uv) in [
                ([p[0], eaves, p[1]], [0.0, 1.0]),
                ([q[0], eaves, q[1]], [1.0, 1.0]),
                ([r[0], ridge, r[1]], [0.5, 0.0]),
            ] {
                self.corners.push(Vertex {
                    at,
                    uv,
                    side: 0.0,
                    layer,
                    shade: 0.84,
                    paint: 0,
                });
            }
        }
    }

    /// The side of something round, from one height and width to another.
    pub(crate) fn ring(
        &mut self,
        m: [f32; 2],
        [r0, r1]: [f32; 2],
        [y0, y1]: [f32; 2],
        layer: Layer,
        times: f32,
        sides: usize,
    ) {
        for k in 0..sides {
            let spot = |k: usize, r: f32| {
                let a = k as f32 / sides as f32 * TAU;
                [m[0] + a.cos() * r, m[1] + a.sin() * r]
            };
            let (a, b, c, d) = (spot(k, r0), spot(k + 1, r0), spot(k + 1, r1), spot(k, r1));
            let shade = 0.7 + 0.3 * (k as f32 / sides as f32 * TAU + 0.6).sin().abs();
            self.quad(
                [
                    ([a[0], y0, a[1]], [0.0, times]),
                    ([b[0], y0, b[1]], [1.0, times]),
                    ([c[0], y1, c[1]], [1.0, 0.0]),
                    ([d[0], y1, d[1]], [0.0, 0.0]),
                ],
                layer,
                shade,
            );
        }
    }

    fn lighthouse(&mut self, t: &Thing) {
        let (m, r) = ([t.x, t.z], t.w / 2.0);
        let y = |part: f32| part * t.high;
        let (deck, lamp, sides) = (y(GALLERY), r * LAMP, LIGHTHOUSE_SIDES);
        let dark = Layer::DarkStone;
        self.ring(m, [r, r * 0.75], [0.0, y(0.76)], dark, 6.0, sides);
        self.ring(m, [r * 0.75, r], [y(0.76), y(0.78)], dark, 0.3, sides);
        self.ring(m, [r, r], [y(0.78), deck], dark, 0.4, sides);
        self.ring(m, [r, lamp], [deck, deck], dark, 0.5, sides);
        self.ring(m, [r, r], [deck, deck + 1.0], Layer::Rail, 1.0, sides);
        self.ring(
            m,
            [lamp, lamp],
            [deck, y(0.92)],
            Layer::LampGlass,
            1.0,
            sides,
        );
        let roof = [y(0.92), y(1.04)];
        self.ring(m, [r * 0.66, 0.05], roof, dark, 1.0, sides);
        // A door at the foot, and one from the stairs onto the gallery.
        let (s, c) = t.turn.sin_cos();
        for (far, foot) in [(r, 0.0), (lamp, deck)] {
            let out = far * (std::f32::consts::PI / sides as f32).cos() + 0.06;
            let (x, z) = (m[0] + c * out, m[1] + s * out);
            let half = 0.75;
            let (a, b) = ([x + s * half, z - c * half], [x - s * half, z + c * half]);
            let up = [foot, foot + 2.3];
            self.wall(a, b, up, Layer::RedDoor, [1.0, 1.0], 1.0);
        }
    }

    fn tower(&mut self, t: &Thing, roof: Roof) {
        let (m, r) = ([t.x, t.z], t.w / 2.0);
        if t.high < 3.0 {
            // A fountain or a well.
            self.ring(m, [r, r], [0.0, t.high * 0.5], Layer::Stone, 0.3, 10);
            self.ring(
                m,
                [r * 0.85, 0.05],
                [t.high * 0.42, t.high * 0.42],
                Layer::Basin,
                1.0,
                10,
            );
            self.ring(m, [0.35, 0.35], [0.0, t.high], Layer::Stone, 0.5, 6);
            return;
        }
        let sides = if t.w > 30.0 { 20 } else { 8 };
        self.ring(m, [r, r], [0.0, t.high], Layer::Stone, t.high / 4.0, sides);
        if t.w > 60.0 {
            // A stadium has no roof: one sees the inside of its far wall.
            self.ring(
                m,
                [r * 0.8, r],
                [t.high * 0.3, t.high],
                Layer::Boards,
                3.0,
                sides,
            );
        } else {
            let rise = (t.w * 0.7).min(16.0);
            self.ring(
                m,
                [r * 1.12, 0.05],
                [t.high, t.high + rise],
                Layer::Roof(roof),
                2.0,
                sides,
            );
        }
    }

    /// Three broken walls. No two ruins fall the same way: where it stands decides.
    fn ruin(&mut self, t: &Thing) {
        let own = Own::of(t);
        let (w, d) = (t.w / 2.0, t.d / 2.0);
        let seed = (t.x * 7.3 + t.z * 3.1).abs();
        let pieces = [[-w, 0.0, w, 0.0], [-w, 0.0, -w, d], [w, 0.0, w, d * 0.7]];
        for (n, [x0, z0, x1, z1]) in pieces.into_iter().enumerate() {
            const PARTS: usize = 4;
            for k in 0..PARTS {
                let spot = |k: usize| {
                    let u = k as f32 / PARTS as f32;
                    own.at(x0 + (x1 - x0) * u, z0 + (z1 - z0) * u)
                };
                let high = t.high * (0.35 + 0.65 * ((seed + (n * 5 + k) as f32 * 1.9).sin().abs()));
                self.wall(
                    spot(k),
                    spot(k + 1),
                    [0.0, high],
                    Layer::Stone,
                    [0.5, high / 3.0],
                    0.75,
                );
            }
        }
    }

    fn rampart(&mut self, t: &Thing) {
        let own = Own::of(t);
        let (w, d) = (t.w / 2.0, t.d / 2.0);
        let p = [own.at(-w, -d), own.at(w, -d), own.at(w, d), own.at(-w, d)];
        let (layer, up) = (Layer::Stone, [t.w / 4.0, t.high / 3.0]);
        self.wall(p[0], p[1], [0.0, t.high], layer, up, 0.95);
        self.wall(p[2], p[3], [0.0, t.high], layer, up, 0.8);
        self.quad(
            [0, 1, 2, 3].map(|k| {
                (
                    [p[k][0], t.high, p[k][1]],
                    [[0.0, 0.0], [1.0, 0.0], [1.0, 0.3], [0.0, 0.3]][k],
                )
            }),
            layer,
            1.0,
        );
    }

    /// An arch, and its two doors standing open inside.
    fn gatehouse(&mut self, t: &Thing) {
        let own = Own::of(t);
        let v = t.d * 0.2;
        // The arch between the two towers, and one of its doors.
        let (gap, leaf) = (t.w * 0.22, t.w * 0.17);
        let top = t.high - 1.2;
        for v in [-v, v] {
            let (a, b) = (own.at(-gap, v), own.at(gap, v));
            self.wall(a, b, [0.0, top], Layer::GateArch, [1.0, 1.0], 1.0);
        }
        let p = [(-gap, -v), (gap, -v), (gap, v), (-gap, v)];
        self.quad(
            p.map(|(u, v)| {
                let q = own.at(u, v);
                ([q[0], top, q[1]], [u / 4.0, v * 0.3])
            }),
            Layer::Stone,
            1.0,
        );
        for side in [-1.0, 1.0] {
            let (a, b) = (own.at(side * leaf, v), own.at(side * leaf, v + leaf));
            let (up, times) = ([0.0, top * 0.86], [1.0, 1.0]);
            self.wall(a, b, up, Layer::RedDoor, times, 0.9);
        }
    }

    fn gate_tower(&mut self, t: &Thing) {
        let (m, r) = ([t.x, t.z], t.w / 2.0);
        self.ring(m, [r, r], [0.0, t.high], Layer::Stone, 2.0, 10);
        let (roof, up) = (Layer::Roof(Roof::Navy), [t.high, t.high + r * 1.7]);
        self.ring(m, [r * 1.2, 0.05], up, roof, 1.0, 10);
    }

    /// Two long floors. Where its doors are, above them is a balcony with a door of its own.
    fn castle_house(&mut self, t: &Thing) {
        const WALL: Wall = Wall::White;
        let own = Own::of(t);
        let half = [t.w / 2.0, t.d / 2.0];
        let ([w, d], high) = (half, t.high / 2.0);
        let bays = (t.w / FLOOR).round();
        let doors = town::CASTLE_DOORS.map(|u| (u * bays) as usize);
        for side in [-1.0, 1.0] {
            let long = |k: usize| own.at(t.w * k as f32 / bays - w, side * d);
            let deep = (t.d / FLOOR).round();
            let short = |k: usize| own.at(side * w, t.d * k as f32 / deep - d);
            for floor in 0..2 {
                let up = [floor as f32 * high, (floor + 1) as f32 * high];
                for k in 0..bays as usize {
                    let door = doors.contains(&k);
                    let layer = if door {
                        Layer::Door(WALL)
                    } else {
                        Layer::Window(WALL)
                    };
                    self.wall(long(k), long(k + 1), up, layer, [1.0, 1.0], 1.0);
                }
                for k in 0..deep as usize {
                    let layer = Layer::Window(WALL);
                    self.wall(short(k), short(k + 1), up, layer, [1.0, 1.0], 0.76);
                }
            }
            for k in doors {
                let (a, b) = (long(k), long(k + 1));
                let out = |p: [f32; 2], wide: f32| {
                    let along = [b[0] - a[0], b[1] - a[1]];
                    let far = own.at(0.0, side * 1.6);
                    let far = [far[0] - t.x, far[1] - t.z];
                    let near = [p[0] + along[0] * wide, p[1] + along[1] * wide];
                    (near, [near[0] + far[0], near[1] + far[1]])
                };
                let ((a0, a1), (b0, b1)) = (out(a, -0.9), out(b, 0.9));
                let rail = [high - 0.15, high + 0.95];
                for (p, q) in [(a0, a1), (a1, b1), (b1, b0)] {
                    self.wall(p, q, rail, Layer::Rail, [2.0, 1.0], 0.95);
                }
                self.quad(
                    [a0, a1, b1, b0].map(|p| ([p[0], high, p[1]], [p[0] / 4.0, p[1] / 4.0])),
                    Layer::Stone,
                    0.8,
                );
            }
        }
        self.gable_roof(&own, half, t.high, Roof::Teal, WALL);
    }

    fn castle_tower(&mut self, t: &Thing) {
        const STRIPES: usize = 9;
        let (m, r) = ([t.x, t.z], t.w / 2.0);
        let [ledge, brim, drum] = town::TOWER_WALK;
        let (ledge, brim, drum) = (t.high * ledge, r * brim, r * drum);
        let floors = [
            (r, [0.0, ledge * 0.5], Layer::Stripes),
            (r, [ledge * 0.5, ledge], Layer::StripesWindow),
            (drum, [ledge, t.high], Layer::StripesWindow),
        ];
        for (r, y, layer) in floors {
            self.ring(m, [r, r], y, layer, 1.0, STRIPES);
        }
        // Its door looks at the house, to the north.
        let (z, wide) = (t.z - r - 0.06, 1.5);
        let door = Layer::Door(Wall::White);
        let (a, b) = ([t.x - wide, z], [t.x + wide, z]);
        self.wall(a, b, [0.0, FLOOR], door, [1.0, 1.0], 1.0);
        // One walks around the upper half, and there is a door to that too.
        let walk = ledge + town::STONES;
        self.ring(
            m,
            [brim; 2],
            [ledge - 0.5, walk],
            Layer::Stone,
            0.1,
            STRIPES,
        );
        self.ring(m, [brim, r * 0.6], [walk; 2], Layer::Stone, 0.3, STRIPES);
        let z = t.z + drum + 0.06;
        let (a, b) = ([t.x + 0.9, z], [t.x - 0.9, z]);
        self.wall(a, b, [walk, walk + 2.5], door, [1.0, 1.0], 1.0);
        self.ring(
            m,
            [r * 0.82, 0.05],
            [t.high, t.high + r * 1.25],
            Layer::Roof(Roof::Teal),
            2.0,
            STRIPES * 2,
        );
    }

    /// A plain basin of water, for a fountain that the Atlas has no model of.
    fn fountain(&mut self, t: &Thing) {
        const SIDES: usize = 12;
        let (m, r) = ([t.x, t.z], t.w / 2.0);
        self.ring(m, [r, r], [0.0, t.high], Layer::Stone, 0.3, SIDES);
        self.ring(m, [r, r * 0.88], [t.high; 2], Layer::Stone, 0.1, SIDES);
        let water = [t.high - 0.2; 2];
        self.ring(m, [r * 0.88, 0.05], water, Layer::Basin, 2.0, SIDES);
    }

    /// Four walls and a flat top, with its texture repeated about every `bay` metres.
    fn block(&mut self, own: &Own, m: [f32; 2], half: f32, up: [f32; 2], layer: Layer, bay: f32) {
        self.oblong(own, m, [half, half], up, layer, bay);
    }

    pub(crate) fn oblong(
        &mut self,
        own: &Own,
        m: [f32; 2],
        [w, d]: [f32; 2],
        up: [f32; 2],
        layer: Layer,
        bay: f32,
    ) {
        let p = [(-w, -d), (w, -d), (w, d), (-w, d)].map(|(u, v)| own.at(m[0] + u, m[1] + v));
        let high = ((up[1] - up[0]) / bay).round().max(1.0);
        for k in 0..4 {
            let long = 2.0 * if k % 2 == 0 { w } else { d };
            let times = [(long / bay).round().max(1.0), high];
            let shade = [1.0, 0.8, 0.9, 0.72][k];
            self.wall(p[k], p[(k + 1) % 4], up, layer, times, shade);
        }
        let lid = match layer {
            Layer::BlackWindow => Layer::BlackStone,
            Layer::BrickWindow => Layer::Brick,
            Layer::StoneWindow => Layer::Stone,
            other => other,
        };
        let corners = p.map(|p| ([p[0], up[1], p[1]], [p[0] / 4.0, p[1] / 4.0]));
        self.quad(corners, lid, 1.0);
    }

    /// A pillar in the colour of each of Forway's quarters, at the four corners.
    fn quarters(&mut self, own: &Own, out: f32, thick: f32, high: f32) {
        let corners = [(-out, -out), (out, -out), (out, out), (-out, out)];
        for (n, (u, v)) in corners.into_iter().enumerate() {
            let colour = Layer::Quarter(n as u8);
            let (low, middle, top) = (high * 0.75, high * 0.9, high * 1.05);
            self.block(own, [u, v], thick, [0.0, low], Layer::BlackStone, 4.0);
            self.block(own, [u, v], thick * 1.15, [low, middle], colour, 9.0);
            let cone = [thick * 1.3, 0.05];
            self.ring(own.at(u, v), cone, [middle, top], colour, 1.0, 4);
        }
    }

    /// A door on one of four sides, `out` metres from the middle.
    fn black_door(&mut self, own: &Own, side: f32, out: f32, half: f32) {
        let (s, c) = (side * TAU / 4.0).sin_cos();
        let at = |u: f32| own.at(u * c + out * s, u * s - out * c);
        let up = [0.0, half * 2.0];
        self.wall(at(-half), at(half), up, Layer::BlackDoor, [1.0, 1.0], 1.0);
    }

    fn dome(&mut self, m: [f32; 2], r: f32, y: f32) {
        const STEPS: usize = 4;
        let spot = |k: usize| {
            let (s, c) = (k as f32 / STEPS as f32 * TAU / 4.0).sin_cos();
            (r * c.max(0.01), y + r * s)
        };
        for k in 0..STEPS {
            let ((r0, y0), (r1, y1)) = (spot(k), spot(k + 1));
            self.ring(m, [r0, r1], [y0, y1], Layer::Shine, 1.0, 12);
        }
    }

    fn embassy(&mut self, t: &Thing) {
        const BAY: f32 = 3.3;
        let own = Own::of(t);
        let (half, foot) = (t.w / 2.0, t.high * 6.0 / 7.0);
        let upper = [foot, t.high];
        self.block(&own, [0.0; 2], half, [0.0, foot], Layer::BlackWindow, BAY);
        self.block(&own, [0.0; 2], half * 0.76, upper, Layer::BlackWindow, BAY);
        self.dome([t.x, t.z], half * 0.7, t.high);
        self.quarters(&own, half + 0.6, 1.1, t.high * 0.62);
        self.black_door(&own, 0.0, half + 0.08, 2.2);
    }

    fn palace(&mut self, t: &Thing) {
        /// How wide each storey of the tower is, and the part of the height it ends at.
        const TIERS: [(f32, f32); 5] = [
            (1.0, town::TERRACE[0]),
            (town::TERRACE[2], 0.48),
            (0.42, 0.68),
            (0.27, 0.87),
            (0.16, 1.0),
        ];
        let own = Own::of(t);
        let half = t.w / 2.0;
        let mut low = 0.0;
        for (wide, to) in TIERS {
            let (r, high) = (half * wide, t.high * to);
            self.block(&own, [0.0; 2], r, [low, high], Layer::BlackWindow, 3.6);
            let ledge = [(high - 0.6).max(0.0), high + 0.3];
            self.block(&own, [0.0; 2], r + 0.5, ledge, Layer::BlackStone, 4.0);
            low = high;
        }
        self.dome([t.x, t.z], half * 0.16, t.high);
        self.quarters(&own, half + 0.5, 1.8, t.high * 0.34);
        for side in 0..4 {
            self.black_door(&own, side as f32, half + 0.6, 3.4);
        }
        // The door to the terrace, over the one in front.
        let walk = t.high * town::TERRACE[0] + town::STONES;
        let v = -half * town::TERRACE[2] - 0.1;
        let (a, b) = (own.at(-1.5, v), own.at(1.5, v));
        self.wall(a, b, [walk, walk + 3.2], Layer::BlackDoor, [1.0, 1.0], 1.0);
    }

    /// Three halls, one over the other, each under a wide roof, and a red flag on top.
    fn grand_hall(&mut self, t: &Thing) {
        let own = Own::of(t);
        let storey = t.high / 3.4;
        let roof = Layer::Roof(Roof::Clay);
        for (n, size) in [1.0, 0.7, 0.45].into_iter().enumerate() {
            let low = n as f32 * storey;
            let half = [t.w / 2.0 * size, t.d / 2.0 * size];
            // The upper halls stand back, nearer to the rock.
            let v = t.d / 2.0 - half[1];
            let up = [low, low + storey * 0.72];
            self.oblong(&own, [0.0, v], half, up, Layer::Window(Wall::Cream), 4.8);
            // The roof: wide eaves, and up to where the next hall stands.
            let next = [0.7, 0.45 / 0.7, 0.05][n];
            let (out, inner) = (
                [half[0] + 3.6, half[1] + 3.0],
                [half[0] * next, half[1] * next],
            );
            let back = t.d / 2.0 - inner[1];
            let corner = |[w, d]: [f32; 2], v: f32, k: usize| {
                let (a, b) = [(-w, -d), (w, -d), (w, d), (-w, d)][k];
                own.at(a, v + b)
            };
            for k in 0..4 {
                let m = (k + 1) % 4;
                let (a, b) = (corner(out, v, k), corner(out, v, m));
                let (c, d) = (corner(inner, back, m), corner(inner, back, k));
                let (eaves, top) = (up[1] - 0.6, low + storey + 0.2);
                let long = if k % 2 == 0 { out[0] } else { out[1] } / 3.0;
                self.quad(
                    [
                        ([a[0], eaves, a[1]], [0.0, 2.0]),
                        ([b[0], eaves, b[1]], [long, 2.0]),
                        ([c[0], top, c[1]], [long, 0.0]),
                        ([d[0], top, d[1]], [0.0, 0.0]),
                    ],
                    roof,
                    [1.0, 0.85, 0.8, 0.85][k],
                );
            }
        }
        let v = t.d / 2.0 - t.d / 2.0 * 0.45;
        let top = storey * 3.0;
        self.block(&own, [0.0, v], 0.25, [top, top + 9.0], Layer::Boards, 4.0);
        let (a, b) = (own.at(0.3, v), own.at(5.0, v));
        let flag = Layer::Roof(Roof::Red);
        self.wall(a, b, [top + 5.8, top + 8.8], flag, [1.0, 1.0], 1.0);
        let v = -t.d / 2.0 - 0.1;
        let (a, b) = (own.at(-3.4, v), own.at(3.4, v));
        self.wall(a, b, [0.0, 6.8], Layer::BlackDoor, [1.0, 1.0], 1.0);
    }

    /// A piece of the mountain: a sheer wall, and the slope above it, which gets narrower on its way in.
    fn crag(&mut self, t: &Thing, cold: bool) {
        let own = Own::of(t);
        let layer = if cold { Layer::ColdCrag } else { Layer::Crag };
        let front = -t.d / 2.0;
        let (a, b) = (own.at(-t.w / 2.0, front), own.at(t.w / 2.0, front));
        let times = [(t.w / 14.0).round().max(1.0), t.high / 14.0];
        self.wall(a, b, [0.0, t.high], layer, times, 0.86);
        // How far it is to the middle of the mountain, all around which the pieces stand.
        let middle = t.x.hypot(t.z).max(200.0);
        let (deep, rise) = if cold {
            (middle * 0.96, middle * 0.62)
        } else {
            (190.0, 120.0)
        };
        let far = own.at(0.0, front + deep);
        let narrow = 1.0 - deep / middle;
        let (c, d) = (
            [
                far[0] + (b[0] - t.x) * narrow,
                far[1] + (b[1] - t.z) * narrow,
            ],
            [
                far[0] + (a[0] - t.x) * narrow,
                far[1] + (a[1] - t.z) * narrow,
            ],
        );
        let up = deep / 24.0;
        self.quad(
            [
                ([a[0], t.high, a[1]], [0.0, up]),
                ([b[0], t.high, b[1]], [times[0], up]),
                ([c[0], t.high + rise, c[1]], [times[0], 0.0]),
                ([d[0], t.high + rise, d[1]], [0.0, 0.0]),
            ],
            layer,
            1.0,
        );
    }

    /// The galleries of the hall inside the mountain, one over the other around the opening in the middle, and its roof.
    fn atrium(&mut self, t: &Thing) {
        const GALLERY: f32 = 7.0;
        const SIDES: usize = 48;
        let (m, wall, open) = ([t.x, t.z], t.w / 2.0, t.d / 2.0);
        for n in 1..(t.high / GALLERY) as u8 {
            let y = f32::from(n) * GALLERY;
            // Its floor from below, its edge, the rail on that, and lit windows behind it.
            self.ring(m, [open, wall], [y, y], Layer::Boards, 5.0, SIDES);
            self.ring(m, [open; 2], [y, y + 0.7], Layer::Stone, 0.5, SIDES);
            self.ring(m, [open; 2], [y + 0.7, y + 1.8], Layer::Rail, 1.0, SIDES);
            let row = Layer::Window(Wall::Cream);
            self.ring(m, [wall; 2], [y, y + GALLERY / 2.0], row, 1.0, SIDES);
            let up = [y + GALLERY / 2.0, y + GALLERY];
            self.ring(m, [wall; 2], up, Layer::Crag, 0.5, SIDES);
        }
        let roof = [t.high, t.high + 9.0];
        self.ring(m, [wall, 0.05], roof, Layer::Crag, 3.0, SIDES / 2);
    }

    /// A flat hull with a rail, and a striped roof on four posts.
    fn ferry(&mut self, t: &Thing) {
        const DECK: f32 = 0.5;
        let own = Own::of(t);
        let (w, d) = (t.w / 2.0, t.d / 2.0);
        self.oblong(&own, [0.0; 2], [w, d], [0.0, DECK], Layer::Boards, 2.0);
        let deck = [(-w, -d), (w, -d), (w, d), (-w, d)].map(|(u, v)| own.at(u, v));
        let flat = |p: [f32; 2], uv| ([p[0], DECK, p[1]], uv);
        let far = [0.0, 0.0, t.d / 3.0, t.d / 3.0];
        let corners = [0, 1, 2, 3].map(|k| {
            let across = if k == 1 || k == 2 { t.w / 3.0 } else { 0.0 };
            flat(deck[k], [across, far[k]])
        });
        self.quad(corners, Layer::Boards, 0.95);
        // The end that lies at the stage, at `+d`, is open.
        for (a, b, n) in [(3, 0, 5.0), (0, 1, 2.0), (1, 2, 5.0)] {
            let up = [DECK, DECK + 1.0];
            self.wall(deck[a], deck[b], up, Layer::Rail, [n, 1.0], 0.9);
        }
        let under = t.high - 0.5;
        for (u, v) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let post = [u * (w - 0.3), v * (d - 1.6)];
            self.block(&own, post, 0.12, [DECK, under], Layer::Boards, 1.0);
        }
        let roof = [w + 0.2, d - 1.2];
        let up = [under, under + 0.3];
        self.oblong(&own, [0.0; 2], roof, up, Layer::Stripes, 1.0);
        let ridge = [-roof[1], roof[1]].map(|v| own.at(0.0, v));
        for side in [-1.0, 1.0] {
            let eave = [-roof[1], roof[1]].map(|v| own.at(side * roof[0], v));
            self.quad(
                [
                    ([eave[0][0], up[1], eave[0][1]], [0.0, 1.0]),
                    ([eave[1][0], up[1], eave[1][1]], [4.0, 1.0]),
                    ([ridge[1][0], t.high + 0.6, ridge[1][1]], [4.0, 0.0]),
                    ([ridge[0][0], t.high + 0.6, ridge[0][1]], [0.0, 0.0]),
                ],
                Layer::Roof(Roof::Red),
                if side < 0.0 { 0.85 } else { 1.0 },
            );
        }
    }

    /// Turns the windows of a room to the night.
    pub(crate) fn night_falls(&mut self) {
        let day = Layer::Outlook.index() as u8;
        let windows = self.corners.iter_mut().filter(|v| v.layer == day);
        windows.for_each(|v| v.layer = Layer::OutlookNight.index() as u8);
    }

    /// Four walls from the inside with the bays of their house, a floor, and a ceiling on beams.
    /// A room of a house, with its door shut or with a hole for the one that opens.
    pub(crate) fn room(&mut self, t: &Thing, finish: Finish, door: u8, opens: Option<&Door>) {
        let own = Own::of(t);
        let (w, d) = (t.w / 2.0, t.d / 2.0);
        let p = [own.at(-w, -d), own.at(w, -d), own.at(w, d), own.at(-w, d)];
        for side in 0..4 {
            let (m, n) = (p[side], p[(side + 1) % 4]);
            let long = if side % 2 == 0 { t.w } else { t.d };
            // The house is a little longer than its room, and the bays are the house's.
            let bays = ((long + 0.4) / FLOOR).round().max(1.0) as usize;
            let spot = |k: usize| {
                let u = k as f32 / bays as f32;
                [m[0] + (n[0] - m[0]) * u, m[1] + (n[1] - m[1]) * u]
            };
            let [_, window, shut] = walls(finish);
            // What one sees through the windows lies a little behind them.
            let out = |p: [f32; 2]| {
                let far = [p[0] - t.x, p[1] - t.z];
                [t.x + far[0] * 1.012, t.z + far[1] * 1.012]
            };
            let shade = [0.95, 0.85, 1.0, 0.8][side];
            for bay in 0..bays {
                let door = side == usize::from(door) && bay == bays / 2;
                let layer = if door { shut } else { window };
                let (a, b) = (spot(bay), spot(bay + 1));
                if let Some(d) = opens.filter(|_| door) {
                    self.around_a_door([a, b], t.high, (d, 1), layer, shade);
                } else {
                    self.wall(a, b, [0.0, t.high], layer, [1.0, 1.0], shade);
                }
                if !door {
                    let up = [0.0, t.high];
                    self.wall(out(a), out(b), up, Layer::Outlook, [1.0, 1.0], 1.0);
                }
            }
        }
        for (y, shade) in [(0.03, 0.8), (t.high, 0.6)] {
            let uv = [[0.0, 0.0], [t.w / 2.0, 0.0], [t.w / 2.0, 1.0], [0.0, 1.0]];
            let corners = [0, 1, 2, 3].map(|k| ([p[k][0], y, p[k][1]], uv[k]));
            self.quad(corners, Layer::Boards, shade);
        }
        let beams = (t.w / 2.4).round().max(1.0) as i32;
        for k in 0..beams {
            let u = (k as f32 + 0.5) / beams as f32 * t.w - w;
            self.oblong(
                &own,
                [u, 0.0],
                [0.1, d],
                [t.high - 0.25, t.high],
                Layer::Beam,
                1.0,
            );
        }
        self.hanging_lamp(own.at(0.0, 0.0), t.high);
    }

    /// One bay of a wall inside of a great building.
    fn panel(&mut self, t: &Thing, finish: Finish, bay: Bay) {
        let own = Own::of(t);
        let half = [t.w / 2.0, t.d / 2.0];
        let [plain, window, door] = walls(finish);
        let edge = match finish {
            Finish::Black => Layer::BlackStone,
            _ => Layer::Beam,
        };
        let v = -half[1];
        let (a, b) = (own.at(-half[0], v), own.at(half[0], v));
        let shade = shade_of([(b[0] - a[0]) / t.w, 0.0]).max(0.8);
        let up = [0.0, t.high];
        match bay {
            Bay::Plain => {
                let times = [(t.w / FLOOR).round().max(1.0), 1.0];
                self.oblong(&own, [0.0; 2], half, up, edge, FLOOR);
                for (v, turn) in [(v - 0.01, false), (half[1] + 0.01, true)] {
                    let (a, b) = (own.at(-half[0], v), own.at(half[0], v));
                    let (a, b) = if turn { (b, a) } else { (a, b) };
                    self.wall(a, b, up, plain, times, shade);
                }
            }
            Bay::Lintel => {
                self.oblong(&own, [0.0; 2], half, [2.3, t.high], edge, FLOOR);
            }
            Bay::Door => self.wall(a, b, up, door, [1.0, 1.0], shade),
            Bay::Window => {
                self.wall(a, b, up, window, [1.0, 1.0], shade);
                let (a, b) = (own.at(-half[0], half[1]), own.at(half[0], half[1]));
                self.wall(a, b, up, Layer::Outlook, [1.0, 1.0], 1.0);
            }
        }
    }

    /// The floor and the ceiling of a storey, and the outer wall of a round one.
    fn slab(&mut self, t: &Thing, finish: Finish, round: bool, lamps: bool) {
        const SIDES: usize = 16;
        let ground = match finish {
            Finish::White => Layer::Tiles,
            Finish::Black | Finish::Cream | Finish::Brick => Layer::Boards,
        };
        let above = match finish {
            Finish::Black => Layer::BlackStone,
            _ => Layer::Boards,
        };
        let levels = [(0.03, ground, 0.9), (t.high, above, 0.62)];
        if round {
            let (m, r) = ([t.x, t.z], t.w / 2.0);
            let [_, window, _] = walls(finish);
            // The corners of the ring lie on the round wall, so the ring is a little inside of it.
            let r = r / (TAU / SIDES as f32 / 2.0).cos();
            self.ring(m, [r, r], [0.0, t.high], window, 1.0, SIDES);
            let out = r + 0.1;
            self.ring(m, [out, out], [0.0, t.high], Layer::Outlook, 1.0, SIDES);
            for (y, layer, shade) in levels {
                for k in 0..SIDES {
                    let spot = |k: usize| {
                        let (s, c) = (k as f32 / SIDES as f32 * TAU).sin_cos();
                        [m[0] + c * out, m[1] + s * out]
                    };
                    let corners = [m, spot(k), spot(k + 1), spot(k + 1)];
                    let uv = |p: [f32; 2]| [(p[0] - m[0]) / 2.0, (p[1] - m[1]) / 2.0];
                    self.quad(corners.map(|p| ([p[0], y, p[1]], uv(p))), layer, shade);
                }
            }
            return;
        }
        let own = Own::of(t);
        let (w, d) = (t.w / 2.0, t.d / 2.0);
        for (y, layer, shade) in levels {
            let corners = [(-w, -d), (w, -d), (w, d), (-w, d)].map(|(u, v)| {
                let p = own.at(u, v);
                ([p[0], y, p[1]], [u / 2.0, v / 2.0])
            });
            self.quad(corners, layer, shade);
        }
        if finish != Finish::Black {
            let beams = (t.w / 3.0).round().max(1.0) as i32;
            for k in 0..beams {
                let u = (k as f32 + 0.5) / beams as f32 * t.w - w;
                let up = [t.high - 0.25, t.high];
                self.oblong(&own, [u, 0.0], [0.1, d], up, Layer::Beam, 1.0);
            }
            if !lamps {
                return;
            }
            // One lamp for about every six metres of the floor.
            let [across, down] = [t.w, t.d].map(|v| (v / 6.5).round().max(1.0));
            for n in 0..(across * down) as i32 {
                let (i, j) = (n % across as i32, n / across as i32);
                let part = |n: i32, of: f32| (n as f32 + 0.5) / of - 0.5;
                let m = own.at(part(i, across) * t.w, part(j, down) * t.d);
                self.hanging_lamp(m, t.high);
            }
        }
    }

    /// Stairs up as steps, and stairs down as an opening in the floor with rails around it.
    fn flight(&mut self, t: &Thing, up: bool, finish: Finish) {
        let own = Own::of(t);
        let (w, d) = (t.w / 2.0, t.d / 2.0);
        if up {
            let steps = (t.high / 0.25).round();
            let deep = t.d / steps;
            let layer = match finish {
                Finish::White => Layer::Stone,
                _ => Layer::Boards,
            };
            for k in 0..steps as i32 {
                let v = -d + (k as f32 + 0.5) * deep;
                let high = (k as f32 + 1.0) * t.high / steps;
                let shade = if k % 2 == 0 { 0.9 } else { 0.8 };
                let (a, b) = (v - deep / 2.0, v + deep / 2.0);
                // The front of a step and its top. What is under them shows only at the sides.
                let (p, q) = (own.at(-w, a), own.at(w, a));
                let low = high - t.high / steps;
                self.wall(p, q, [low, high], layer, [1.0, 0.2], shade * 0.7);
                let top = [(-w, a), (w, a), (w, b), (-w, b)].map(|(u, v)| {
                    let p = own.at(u, v);
                    ([p[0], high, p[1]], [u / 2.0, v / 2.0])
                });
                self.quad(top, layer, shade);
                for u in [-w, w] {
                    let up = [0.0, high];
                    let long = [0.2, high / 3.0];
                    self.wall(own.at(u, a), own.at(u, b), up, layer, long, 0.6);
                }
            }
            return;
        }
        let hole = [(-w, -d), (w, -d), (w, d), (-w, d)];
        let uv = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        let corners = [0, 1, 2, 3].map(|k| {
            let p = own.at(hole[k].0, hole[k].1);
            ([p[0], 0.05, p[1]], uv[k])
        });
        self.quad(corners, Layer::StairsBelow, 1.0);
        for (a, b) in [((-w, -d), (-w, d)), ((-w, d), (w, d)), ((w, d), (w, -d))] {
            let long = ((a.0 - b.0).abs() + (a.1 - b.1).abs()) / 2.0;
            let times = [long.round().max(1.0), 1.0];
            let (a, b) = (own.at(a.0, a.1), own.at(b.0, b.1));
            self.wall(a, b, [0.0, 0.95], Layer::Rail, times, 0.95);
        }
    }

    pub(crate) fn furniture(&mut self, t: &Thing, what: Furniture) {
        let own = Own::of(t);
        let half = [t.w / 2.0, t.d / 2.0];
        let (w, d) = (half[0], half[1]);
        let front = |mesh: &mut Mesh, layer, times, up| {
            let (a, b) = (own.at(-w, -d - 0.01), own.at(w, -d - 0.01));
            mesh.wall(a, b, up, layer, [times, 1.0], 1.0);
        };
        match what {
            Furniture::Counter => {
                self.oblong(
                    &own,
                    [0.0; 2],
                    half,
                    [0.0, t.high - 0.08],
                    Layer::Boards,
                    1.0,
                );
                let top = [w + 0.08, d + 0.08];
                self.oblong(
                    &own,
                    [0.0; 2],
                    top,
                    [t.high - 0.08, t.high],
                    Layer::Beam,
                    1.0,
                );
            }
            Furniture::Table | Furniture::Stool => {
                let thick = 0.07;
                let top = [t.high - thick, t.high];
                self.oblong(&own, [0.0; 2], half, top, Layer::Boards, 1.0);
                for (u, v) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                    let leg = [u * (w - 0.06), v * (d - 0.06)];
                    self.block(&own, leg, 0.04, [0.0, top[0]], Layer::Beam, 1.0);
                }
            }
            Furniture::Bed => {
                self.oblong(&own, [0.0; 2], half, [0.0, t.high - 0.2], Layer::Beam, 1.0);
                let sheet = [w - 0.04, d - 0.04];
                self.oblong(
                    &own,
                    [0.0; 2],
                    sheet,
                    [t.high - 0.2, t.high],
                    Layer::Quarter(0),
                    2.0,
                );
                let pillow = [0.22, d * 0.7];
                let up = [t.high, t.high + 0.12];
                self.oblong(&own, [0.3 - w, 0.0], pillow, up, Layer::Cloth, 2.0);
            }
            Furniture::Shelf => {
                self.oblong(&own, [0.0; 2], half, [0.0, t.high], Layer::Beam, 1.0);
                front(
                    self,
                    Layer::Shelf,
                    (t.w / 1.6).round().max(1.0),
                    [0.0, t.high],
                );
            }
            Furniture::Hearth => {
                self.oblong(&own, [0.0; 2], half, [0.0, t.high], Layer::Stone, 2.0);
                front(self, Layer::Hearth, 1.0, [0.0, 2.0]);
            }
            Furniture::Crate => {
                self.oblong(&own, [0.0; 2], half, [0.0, t.high], Layer::Boards, 0.9);
                for v in [-d, d] {
                    let (a, b) = (own.at(-w - 0.02, v), own.at(w + 0.02, v));
                    self.wall(a, b, [t.high - 0.1, t.high], Layer::Beam, [1.0, 0.2], 1.0);
                }
            }
            Furniture::Tub => {
                let rim = [0.0, t.high];
                self.oblong(&own, [0.0; 2], half, rim, Layer::WhiteWall, 9.0);
                let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
                let corners = corners.map(|(u, v)| {
                    let p = own.at(u * (w - 0.12), v * (d - 0.12));
                    ([p[0], t.high + 0.01, p[1]], [u, v])
                });
                self.quad(corners, Layer::Basin, 1.0);
            }
            Furniture::Rug => {
                let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
                let corners = corners.map(|(u, v)| {
                    let p = own.at(u * w, v * d);
                    ([p[0], 0.045, p[1]], [u / 2.0 + 0.5, v / 2.0 + 0.5])
                });
                self.quad(corners, Layer::Carpet, 0.95);
            }
            Furniture::Blackboard => front(self, Layer::Blackboard, 1.0, [0.7, t.high]),
            Furniture::Quests => front(self, Layer::Quests, 1.0, [0.7, t.high]),
            Furniture::Barrel => {
                let m = [t.x, t.z];
                let up = |part: f32| part * t.high;
                self.ring(m, [w * 0.82, w], [0.0, up(0.5)], Layer::Boards, 0.5, 10);
                self.ring(m, [w, w * 0.82], [up(0.5), up(1.0)], Layer::Boards, 0.5, 10);
                self.ring(
                    m,
                    [w * 0.82, 0.01],
                    [up(0.96), up(0.96)],
                    Layer::Beam,
                    1.0,
                    10,
                );
            }
        }
    }

    /// The rock around a town in a mountain, in two rows, of which the upper one leans over the lower.
    fn cave_wall(&mut self, t: &Thing) {
        let own = Own::of(t);
        let front = -t.d / 2.0;
        let (a, b) = (own.at(-t.w / 2.0, front), own.at(t.w / 2.0, front));
        let shade = shade_of([(b[0] - a[0]) / t.w, (b[1] - a[1]) / t.w]);
        self.wall(
            a,
            b,
            [0.0, t.high],
            Layer::Crag,
            [t.w / 14.0, t.high / 14.0],
            0.95 * shade,
        );
    }

    /// One piece of the roof over it, in sixteen squares whose corners are as high as the roof is there.
    fn cave_roof(&mut self, t: &Thing) {
        const PARTS: i32 = 4;
        let step = t.w / PARTS as f32;
        let corner = |i: i32, j: i32| {
            let p = [
                t.x - t.w / 2.0 + i as f32 * step,
                t.z - t.d / 2.0 + j as f32 * step,
            ];
            let up = t.high + cave_roof(p);
            // The pattern goes on from piece to piece.
            ([p[0], up, p[1]], [p[0] / 14.0, p[1] / 14.0])
        };
        for j in 0..PARTS {
            for i in 0..PARTS {
                let around = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(a, b)| corner(i + a, j + b));
                // What hangs lower gets more of the light of the lamps.
                let up = around.iter().map(|c| c.0[1] - t.high).sum::<f32>() / 4.0;
                self.quad(around, Layer::Crag, 0.72 - 0.3 * up / CAVE_RISE);
            }
        }
    }

    fn cave_spike(&mut self, t: &Thing) {
        const HIGH: f32 = 52.0;
        let top = HIGH + cave_roof([t.x, t.z]) + 1.0;
        let up = [(top - t.high).max(0.0), top];
        self.ring([t.x, t.z], [0.1, t.w / 2.0], up, Layer::Crag, 2.0, 7);
    }

    /// The main door of a town in a mountain: two pillars of white stone, a beam with a golden sign, and two shut wings.
    fn great_door(&mut self, t: &Thing) {
        let own = Own::of(t);
        let (w, d) = (t.w / 2.0, t.d / 2.0);
        let pillar = 3.0;
        for side in [-1.0, 1.0] {
            let m = [side * (w - pillar), 0.0];
            self.oblong(&own, m, [pillar, d], [0.0, t.high], Layer::Stone, 4.0);
        }
        let beam = [(t.high - 4.0).max(0.0), t.high + 1.0];
        self.oblong(&own, [0.0, -0.3], [w + 1.0, d], beam, Layer::Stone, 4.0);
        let sign = [(t.high - 3.0).max(0.0), t.high];
        self.oblong(
            &own,
            [0.0, -d - 0.3],
            [3.0, 0.3],
            sign,
            Layer::LampGlass,
            3.0,
        );
        let half = w - 2.0 * pillar;
        let up = [0.0, (t.high - 4.0).max(0.1)];
        let (a, b) = (own.at(-half, 0.0), own.at(half, 0.0));
        self.wall(a, b, up, Layer::RedDoor, [1.0, 1.0], 0.9);
    }

    /// Five rows of seats, narrower in front, because they are a part of a ring.
    fn hall_wall(&mut self, t: &Thing) {
        let own = Own::of(t);
        let front = -t.d / 2.0;
        let (a, b) = (own.at(-t.w / 2.0, front), own.at(t.w / 2.0, front));
        self.wall(a, b, [0.0, t.high], Layer::Crag, [1.0, 1.0], 0.9);
    }

    fn lift_shaft(&mut self, t: &Thing) {
        const SIDES: usize = 16;
        let (m, r) = ([t.x, t.z], t.w / 2.0);
        self.ring(m, [r; 2], [0.0, t.high], Layer::Stone, t.high / 4.0, SIDES);
        // A lit band at every gallery.
        for n in 1..(t.high / 7.0) as u8 {
            let y = f32::from(n) * 7.0;
            self.ring(m, [r + 0.3; 2], [y, y + 1.2], Layer::LampGlass, 1.0, SIDES);
        }
    }

    /// A stone frame around a door, an elevator or a stairway. Its front is where one comes from.
    fn way_in(&mut self, t: &Thing, layer: Layer) {
        self.arch(t);
        let own = Own::of(t);
        let half = t.w / 2.0 - 1.8;
        let v = t.d / 2.0 - 0.2;
        let (a, b) = (own.at(-half, v), own.at(half, v));
        let up = [0.0, t.high - 1.4];
        self.wall(a, b, up, layer, [1.0, 1.0], 1.0);
    }

    fn castle(&mut self, t: &Thing, roof: Roof) {
        let own = Own::of(t);
        // The walls lie behind the middle tower, which holds the gate.
        let (half, back) = ([t.w / 2.0, t.d / 2.0 - 4.0], 4.0);
        let bay = t.high / 3.0;
        let walls = [0.0, t.high];
        self.oblong(&own, [0.0, back], half, walls, Layer::StoneWindow, bay);
        let teeth = [t.high, t.high + 1.8];
        for side in [-1.0, 1.0] {
            let rows = [half[0], half[1]].map(|v| (v / 2.0).round() as i32);
            for k in -rows[0]..=rows[0] {
                let u = half[0] * k as f32 / rows[0] as f32;
                let at = [u, back + side * half[1]];
                self.block(&own, at, 0.7, teeth, Layer::Stone, 4.0);
            }
            for k in -rows[1]..=rows[1] {
                let v = back + half[1] * k as f32 / rows[1] as f32;
                self.block(&own, [side * half[0], v], 0.7, teeth, Layer::Stone, 4.0);
            }
        }
        for (u, v, r, high) in [
            (-half[0] + 4.0, -2.0, 7.0, t.high * 2.2),
            (half[0] - 4.0, -2.0, 7.0, t.high * 2.2),
            (0.0, 9.0 - t.d / 2.0, 9.0, t.high * 3.1),
        ] {
            let m = own.at(u, v);
            let floors = (high / 6.0).round();
            self.ring(m, [r, r], [0.0, high], Layer::StoneWindow, floors, 12);
            let top = high + r * 1.9;
            self.ring(m, [r * 1.2, 0.05], [high, top], Layer::Roof(roof), 3.0, 12);
            // A pole and a yellow flag, as on the Atlas's.
            self.ring(
                m,
                [0.25, 0.25],
                [top - 1.0, top + 6.0],
                Layer::Boards,
                1.0,
                4,
            );
            let (a, b) = (own.at(u, v), own.at(u + 4.5, v));
            let flag = Layer::Roof(Roof::Straw);
            self.wall(a, b, [top + 3.0, top + 5.8], flag, [1.0, 1.0], 1.0);
        }
        for side in [-1.0, 0.0] {
            let v = -t.d / 2.0 - 0.1;
            let (a, b) = (own.at(side * 3.0, v), own.at((side + 1.0) * 3.0, v));
            self.wall(a, b, [0.0, 6.0], Layer::RedDoor, [1.0, 1.0], 1.0);
        }
    }

    fn brick_castle(&mut self, t: &Thing) {
        let own = Own::of(t);
        let half = [t.w / 2.0, t.d / 2.0];
        let slate = Layer::Roof(Roof::Slate);
        self.oblong(
            &own,
            [0.0; 2],
            half,
            [0.0, t.high],
            Layer::BrickWindow,
            t.high / 5.0,
        );
        self.gable_roof(&own, half, t.high, Roof::Slate, Wall::Cream);
        // Chimneys along the roof, and a small turret on each wing.
        for u in [-0.8, -0.45, 0.45, 0.8] {
            let up = [t.high, t.high + 8.5];
            self.block(
                &own,
                [u * half[0], half[1] * 0.35],
                0.8,
                up,
                Layer::Brick,
                4.0,
            );
        }
        for u in [-0.62, 0.62] {
            let m = own.at(u * half[0], -half[1] + 1.6);
            let (low, high) = (t.high - 0.5, t.high + 4.0);
            self.ring(m, [2.0, 2.0], [low, high], Layer::BrickWindow, 1.0, 8);
            self.ring(m, [2.5, 0.05], [high, high + 4.5], slate, 1.0, 8);
        }
    }

    fn brick_tower(&mut self, t: &Thing) {
        let own = Own::of(t);
        let (m, r) = ([t.x, t.z], t.w / 2.0);
        let floors = (t.high / 4.0).round();
        self.ring(m, [r, r], [0.0, t.high], Layer::BrickWindow, floors, 12);
        let (slate, cone) = (Layer::Roof(Roof::Slate), [t.high, t.high + r * 1.9]);
        self.ring(m, [r * 1.15, 0.05], cone, slate, 3.0, 12);
        let (a, b) = (own.at(-2.0, -r - 0.08), own.at(2.0, -r - 0.08));
        self.wall(a, b, [0.0, 4.0], Layer::BrickDoor, [1.0, 1.0], 1.0);
    }

    fn great_tree(&mut self, t: &Thing, [bark, leaves, below]: [Layer; 3]) {
        /// The clumps of the crown, ring by ring: how many, how far out, how high, and how big, as parts of the height.
        const CROWN: [(usize, f32, f32, f32); 5] = [
            (11, 0.47, 0.52, 0.17),
            (8, 0.27, 0.58, 0.18),
            (8, 0.33, 0.69, 0.17),
            (5, 0.17, 0.81, 0.16),
            (1, 0.0, 0.89, 0.147),
        ];
        const SIDES: usize = 14;
        let (m, r, high) = ([t.x, t.z], t.w / 2.0, t.high);
        let trunk = [
            (TREE_FOOT, 0.0),
            (1.0, 0.06),
            (0.82, 0.2),
            (0.78, 0.42),
            (1.3, 0.58),
        ];
        for pair in trunk.windows(2) {
            let ((r0, y0), (r1, y1)) = (pair[0], pair[1]);
            let (wide, up) = ([r * r0, r * r1], [high * y0, high * y1]);
            let times = ((up[1] - up[0]) / 9.0).max(0.5);
            self.ring(m, wide, up, bark, times, SIDES);
        }
        for (ring, (count, out, up, size)) in CROWN.into_iter().enumerate() {
            for k in 0..count {
                let a = (k as f32 + ring as f32 * 0.4) / count as f32 * TAU;
                // No two clumps of a ring are quite as high.
                let lift = [0.0, 0.03, -0.02][k % 3] * high * out;
                let at = [m[0] + a.cos() * out * high, m[1] + a.sin() * out * high];
                self.clump(at, size * high, up * high + lift, [leaves, below]);
            }
        }
    }

    /// A round clump of leaves, a little flatter than a ball, and darker from below.
    fn clump(&mut self, m: [f32; 2], r: f32, y: f32, [leaves, dark]: [Layer; 2]) {
        const STEPS: usize = 8;
        const SIDES: usize = 12;
        const FLAT: f32 = 0.75;
        let spot = |k: usize, side: usize| {
            let (s, c) = ((k as f32 / STEPS as f32 - 0.5) * TAU / 2.0).sin_cos();
            let (z, x) = (side as f32 / SIDES as f32 * TAU).sin_cos();
            let wide = r * c.max(0.01);
            [m[0] + x * wide, y + r * FLAT * s, m[1] + z * wide]
        };
        // About a leaf's texture for every seven metres.
        let (over, up) = (
            (r * 0.9 / SIDES as f32).max(0.5),
            (r * 0.45 / STEPS as f32).max(0.5),
        );
        for k in 0..STEPS {
            let below = k < STEPS * 3 / 8;
            let layer = if below { dark } else { leaves };
            for side in 0..SIDES {
                // Lit from above, and only a little from the side: a crown has no corners.
                let light = 0.8 + 0.2 * k as f32 / (STEPS - 1) as f32;
                let turn = 0.95 + 0.05 * (side as f32 / SIDES as f32 * TAU + 0.6).sin();
                let u = side as f32 * over;
                self.quad(
                    [
                        (spot(k, side), [u, up]),
                        (spot(k, side + 1), [u + over, up]),
                        (spot(k + 1, side + 1), [u + over, 0.0]),
                        (spot(k + 1, side), [u, 0.0]),
                    ],
                    layer,
                    light * turn,
                );
            }
        }
    }

    /// Spires like a termite mound's: narrower towards the top, and never quite even.
    fn hive(&mut self, t: &Thing) {
        /// Where each spire stands and how thick it is, as parts of the width, and its part of the height.
        const SPIRES: [(f32, f32, f32, f32); 5] = [
            (0.06, -0.08, 0.36, 1.0),
            (-0.28, 0.02, 0.27, 0.64),
            (0.33, 0.1, 0.22, 0.42),
            (-0.05, 0.3, 0.26, 0.3),
            (0.1, -0.36, 0.2, 0.5),
        ];
        const STEP: f32 = 1.6;
        for (n, (x, z, wide, high)) in SPIRES.into_iter().enumerate() {
            let m = [t.x + x * t.w, t.z + z * t.w];
            let (r, high) = (wide * t.w, high * t.high);
            let steps = (high / STEP).round().max(2.0) as usize;
            let at = |k: usize| {
                let up = k as f32 / steps as f32;
                let wobble = 1.0 + 0.14 * (k as f32 * 1.7 + n as f32).sin();
                (r * (0.3 + 0.7 * (1.0 - up)) * wobble, high * up)
            };
            for k in 0..steps {
                let ((r0, y0), (r1, y1)) = (at(k), at(k + 1));
                self.ring(m, [r0, r1], [y0, y1], Layer::Hive, 1.0, 7);
            }
            let (r0, y0) = at(steps);
            self.ring(m, [r0, 0.05], [y0, y0 + r0], Layer::Hive, 0.4, 7);
        }
    }

    fn pyramid(&mut self, t: &Thing) {
        let own = Own::of(t);
        let half = t.w / 2.0;
        let p =
            [(-half, -half), (half, -half), (half, half), (-half, half)].map(|(u, v)| own.at(u, v));
        let (over, up) = (t.w / 6.0, t.high / 5.0);
        for k in 0..4 {
            let (a, b) = (p[k], p[(k + 1) % 4]);
            // A point, as a very short edge, so that the courses of stone stay level.
            let top = |q: [f32; 2]| [0, 1].map(|i| own.m[i] + (q[i] - own.m[i]) * 0.004);
            let (c, d) = (top(b), top(a));
            self.quad(
                [
                    ([a[0], 0.0, a[1]], [0.0, up]),
                    ([b[0], 0.0, b[1]], [over, up]),
                    ([c[0], t.high, c[1]], [over / 2.0, 0.0]),
                    ([d[0], t.high, d[1]], [over / 2.0, 0.0]),
                ],
                Layer::Sandstone,
                [1.0, 0.8, 0.9, 0.72][k],
            );
        }
        // The way in stands out a little on the side of the street.
        let porch = [0.0, 1.8 - half];
        self.oblong(&own, porch, [3.0, 2.4], [0.0, 5.0], Layer::Sandstone, 4.0);
        let front = -half - 0.65;
        let (a, b) = (own.at(-1.5, front), own.at(1.5, front));
        self.wall(a, b, [0.0, 3.6], Layer::Boards, [1.0, 1.0], 0.6);
    }

    /// "A statue of three fat ladies (Evedyn, Everyn & Evelyn.)" (the World Lore, City.md).
    fn smart_ladies(&mut self, t: &Thing) {
        const FOOT: f32 = 1.5;
        const SIDES: usize = 9;
        let own = Own::of(t);
        let half = [t.w / 2.0, t.d / 2.0];
        self.oblong(&own, [0.0; 2], half, [0.0, FOOT], Layer::Stone, 3.0);
        for (n, u) in [-3.2, 3.2, 0.0].into_iter().enumerate() {
            let m = own.at(u, 0.0);
            let y = FOOT + if n == 2 { 0.4 } else { 0.0 };
            // The dress, the shoulders and the head, each round.
            for (wide, up, layer) in [
                ([1.5, 1.75], [0.0, 1.0], Layer::Cloth),
                ([1.75, 1.1], [1.0, 2.5], Layer::Cloth),
                ([1.1, 0.45], [2.5, 3.1], Layer::Clay),
                ([0.45, 0.8], [3.1, 3.5], Layer::Clay),
                ([0.8, 0.7], [3.5, 4.1], Layer::Clay),
            ] {
                self.ring(m, wide, [y + up[0], y + up[1]], layer, 1.0, SIDES);
            }
            let (brim, hat) = if n == 2 {
                (1.6, Layer::Hat)
            } else {
                (0.75, Layer::Clay)
            };
            self.ring(m, [brim, brim * 0.9], [y + 4.1, y + 4.3], hat, 0.3, SIDES);
            self.ring(m, [brim * 0.9, 0.05], [y + 4.3, y + 5.0], hat, 1.0, SIDES);
            // The two outer ones wave.
            if n < 2 {
                let arm = own.at(u + u.signum() * 1.6, 0.0);
                self.ring(arm, [0.28, 0.24], [y + 2.0, y + 4.2], Layer::Clay, 1.0, 6);
            }
        }
    }

    fn arch(&mut self, t: &Thing) {
        let own = Own::of(t);
        let (half, deep) = (t.w / 2.0, t.d / 2.0);
        for side in [-1.0, 1.0] {
            let m = [side * (half - 0.9), 0.0];
            let up = [0.0, t.high - 1.4];
            self.oblong(&own, m, [0.9, deep], up, Layer::Stone, 3.0);
        }
        let beam = [t.high - 1.4, t.high];
        self.oblong(
            &own,
            [0.0; 2],
            [half + 0.4, deep + 0.2],
            beam,
            Layer::Stone,
            3.0,
        );
    }

    /// Two wheels side by side, with the boards between them.
    fn mill_wheel(&mut self, t: &Thing) {
        const BOARDS: usize = 12;
        let own = Own::of(t);
        let (thin, r) = (t.w / 2.0, t.high / 2.0);
        for u in [-thin, thin] {
            let (a, b) = (own.at(u, -r), own.at(u, r));
            self.wall(a, b, [0.0, t.high], Layer::Wheel, [1.0, 1.0], 0.95);
        }
        for k in 0..BOARDS {
            let spot = |k: usize| {
                let (s, c) = (k as f32 / BOARDS as f32 * TAU).sin_cos();
                (c * r * 0.85, r + s * r * 0.85)
            };
            let ((v0, y0), (v1, y1)) = (spot(k), spot(k + 1));
            let corner = |u: f32, v: f32, y: f32, uv: [f32; 2]| {
                let p = own.at(u, v);
                ([p[0], y, p[1]], uv)
            };
            self.quad(
                [
                    corner(-thin, v0, y0, [0.0, 0.0]),
                    corner(thin, v0, y0, [0.5, 0.0]),
                    corner(thin, v1, y1, [0.5, 0.5]),
                    corner(-thin, v1, y1, [0.0, 0.5]),
                ],
                Layer::Boards,
                0.8,
            );
        }
    }

    fn chimney(&mut self, t: &Thing) {
        let r = t.w / 2.0;
        self.ring([t.x, t.z], [r, r], [0.0, t.high], Layer::Stone, 5.0, 4);
        let top = [t.high, t.high + 0.6];
        self.ring([t.x, t.z], [r * 1.2, r * 1.2], top, Layer::Stone, 0.2, 4);
    }

    fn sprite(&mut self, t: &Thing, s: Sprite) {
        let layer = if s == Sprite::RoundTree {
            // Every tree has its own time to turn in fall.
            Layer::Tree((chance((t.x * 8.0) as i32, (t.z * 8.0) as i32) & 3) as u8)
        } else {
            Layer::Sprite(s)
        };
        self.picture([t.x, t.z], t.w, t.high, layer);
    }

    /// A flat picture that turns to whoever looks.
    fn picture(&mut self, m: [f32; 2], wide: f32, high: f32, layer: Layer) {
        self.hang(m, 0.0, [wide, high], layer);
    }

    /// The same, some way above the ground.
    pub(crate) fn hang(&mut self, m: [f32; 2], low: f32, size: [f32; 2], layer: Layer) {
        self.streak(m, low, size, [0.0; 2], layer);
    }

    /// The same for what the wind blows: its head is `slant` metres back for every metre that it is high.
    pub(crate) fn streak(
        &mut self,
        m: [f32; 2],
        low: f32,
        [wide, high]: [f32; 2],
        slant: [f32; 2],
        layer: Layer,
    ) {
        let w = wide / 2.0;
        let layer = layer.index() as u8;
        let q = [
            (0.0, [0.0, 1.0], -w),
            (0.0, [1.0, 1.0], w),
            (high, [1.0, 0.0], w),
            (high, [0.0, 0.0], -w),
        ];
        for k in [0, 1, 2, 0, 2, 3] {
            let (up, uv, side) = q[k];
            self.corners.push(Vertex {
                at: [m[0] - slant[0] * up, low + up, m[1] - slant[1] * up],
                uv,
                side,
                layer,
                shade: 1.0,
                paint: 0,
            });
        }
    }
}

/// A thing's own directions.
pub(crate) struct Own {
    pub m: [f32; 2],
    turn: (f32, f32),
}

impl Own {
    pub fn of(t: &Thing) -> Own {
        Own {
            m: [t.x, t.z],
            turn: t.turn.sin_cos(),
        }
    }

    /// For something that moves this way.
    pub fn facing(m: [f32; 2], way: [f32; 2]) -> Own {
        Own {
            m,
            turn: (way[0], -way[1]),
        }
    }

    /// For something that belongs to this and stands beside its middle.
    pub fn beside(&self, u: f32, v: f32) -> Own {
        Own {
            m: self.at(u, v),
            turn: self.turn,
        }
    }

    /// The same as [`Own::at`], this high.
    pub fn spot(&self, u: f32, y: f32, v: f32) -> [f32; 3] {
        let p = self.at(u, v);
        [p[0], y, p[1]]
    }

    pub fn at(&self, u: f32, v: f32) -> [f32; 2] {
        let (s, c) = self.turn;
        [self.m[0] + u * c - v * s, self.m[1] + u * s + v * c]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn thing(stand: Stand) -> Thing {
        Thing {
            stand,
            x: 0.0,
            z: 0.0,
            w: 9.0,
            d: 6.0,
            turn: 0.5,
            high: 3.0,
            source: 0,
            lot: None,
        }
    }

    #[test]
    fn a_house_has_one_door() {
        let house = Building {
            roof: Roof::Red,
            wall: Wall::White,
            door: 1,
            floors: 2,
            stilts: false,
            lamp: false,
            gothic: None,
        };
        let mut m = Mesh::default();
        m.stand(&thing(Stand::Building(house)));
        let door = Layer::Door(Wall::White).index() as u8;
        assert_eq!(m.corners.iter().filter(|c| c.layer == door).count(), 6);
        // Three walls in one piece, one in three around its door and one above that, a roof of two slopes and two gables.
        assert_eq!(m.triangles(), 2 * (3 + 3) + 4 + 2);
    }

    #[test]
    fn nothing_is_lower_than_the_ground_or_not_a_number() {
        for stand in [
            Stand::Lighthouse,
            Stand::Tower(Roof::Blue),
            Stand::Ruin,
            Stand::Rampart,
            Stand::Gatehouse,
            Stand::GateTower,
            Stand::CastleHouse,
            Stand::Embassy,
            Stand::Palace,
            Stand::BrickCastle,
            Stand::BrickTower,
            Stand::TastyleafTree,
            Stand::GreatTree,
            Stand::Castle(Roof::Green),
            Stand::GrandHall,
            Stand::Crag { cold: true },
            Stand::MountainDoor,
            Stand::GreatDoor,
            Stand::CaveWall,
            Stand::CaveRoof,
            Stand::CaveSpike,
            Stand::Seats,
            Stand::Atrium,
            Stand::HallWall,
            Stand::LiftShaft,
            Stand::Lift,
            Stand::Ferry,
            Stand::Room {
                finish: Finish::White,
                door: 1,
            },
            Stand::Panel(Finish::Black, Bay::Window),
            Stand::Panel(Finish::White, Bay::Lintel),
            Stand::Slab {
                finish: Finish::Brick,
                round: true,
                lamps: true,
            },
            Stand::Flight {
                up: true,
                finish: Finish::Black,
            },
            Stand::Flight {
                up: false,
                finish: Finish::White,
            },
            Stand::Furniture(Furniture::Tub),
            Stand::Furniture(Furniture::Rug),
            Stand::Furniture(Furniture::Blackboard),
            Stand::Furniture(Furniture::Table),
            Stand::Furniture(Furniture::Hearth),
            Stand::Furniture(Furniture::Barrel),
            Stand::Stairs { up: true },
            Stand::Stairs { up: false },
            Stand::Hive,
            Stand::Nest,
            Stand::Pyramid,
            Stand::SmartLadies,
            Stand::Arch,
            Stand::MillWheel,
            Stand::Fountain,
            Stand::Sight(town::Sight::Fireplace),
            Stand::Sight(town::Sight::Geyser),
            Stand::Sight(town::Sight::SkinPeeler),
            Stand::Sight(town::Sight::Ledges),
            Stand::Sight(town::Sight::Blocks),
            Stand::Sight(town::Sight::Crane),
            Stand::Sight(town::Sight::Mine { cold: true }),
            Stand::Sight(town::Sight::GreatBrunto),
            Stand::Sight(town::Sight::Sunshade),
            Stand::Sight(town::Sight::Face { far: true }),
            Stand::Sight(town::Sight::Falls { far: true }),
            Stand::Sight(town::Sight::Spur),
            Stand::Sight(town::Sight::Porch),
            Stand::Sight(town::Sight::LineEnd),
            Stand::Sight(town::Sight::Tent),
            Stand::Sight(town::Sight::Campfire),
            Stand::Sight(town::Sight::Slope { n: 3 }),
            Stand::Sight(town::Sight::Hole),
            Stand::Sight(town::Sight::OpenGate),
            Stand::Sight(town::Sight::MudWall),
            Stand::Sight(town::Sight::Guardhouse),
            Stand::Sight(town::Sight::MudBeast),
            Stand::Sight(town::Sight::MudSayna),
            Stand::Sight(town::Sight::Cactus),
            Stand::Sight(town::Sight::Triangle),
            Stand::Sight(town::Sight::Pillar),
            Stand::Sight(town::Sight::TriangleRoof),
            Stand::Sight(town::Sight::WhiteBell),
            Stand::Sight(town::Sight::Outfall),
            Stand::Sight(town::Sight::Rod),
            Stand::Sight(town::Sight::Arcade),
            Stand::Sight(town::Sight::Flag { n: 2 }),
            Stand::Sight(town::Sight::Stage),
            Stand::Sight(town::Sight::Spring),
            Stand::Sight(town::Sight::Screen),
            Stand::Sight(town::Sight::BathGate { inner: true }),
            Stand::Sight(town::Sight::Soap),
            Stand::Sight(town::Sight::Cog { teeth: 18 }),
            Stand::Sight(town::Sight::Smokestack),
            Stand::Sight(town::Sight::CakeSign),
            Stand::Sight(town::Sight::Cakes),
            Stand::Sight(town::Sight::Sacks),
            Stand::Sight(town::Sight::ScalePlate),
            Stand::Sight(town::Sight::ScaleDial),
            Stand::Sight(town::Sight::Weight),
            Stand::Sight(town::Sight::SchoolSign { n: 5 }),
            Stand::Sight(town::Sight::Cauldron),
            Stand::Sight(town::Sight::Cloths { n: 1 }),
            Stand::Sight(town::Sight::Anvil),
            Stand::Sight(town::Sight::Stocks),
            Stand::Sight(town::Sight::Ship),
            Stand::Sight(town::Sight::Rowboat),
            Stand::Sight(town::Sight::Mooring),
            Stand::Sight(town::Sight::Timber),
            Stand::Sight(town::Sight::Greenhouse),
            Stand::Sight(town::Sight::Baskets),
            Stand::Sight(town::Sight::Vat),
            Stand::Sight(town::Sight::Ice),
            Stand::Sight(town::Sight::Barrels),
            Stand::Sight(town::Sight::Bombs),
            Stand::Sight(town::Sight::Still),
            Stand::Sight(town::Sight::Tasting),
            Stand::Sight(town::Sight::RedTimber),
            Stand::Sight(town::Sight::RedPlanks),
            Stand::Sight(town::Sight::Jars),
            Stand::Sight(town::Sight::FishRack),
            Stand::Sight(town::Sight::Notices),
            Stand::Sight(town::Sight::Plant {
                crop: town::Crop::Gyut,
            }),
            Stand::Sight(town::Sight::Plant {
                crop: town::Crop::Greenbread,
            }),
            Stand::Sight(town::Sight::Carbey),
            Stand::Sight(town::Sight::GreatGyut),
            Stand::Sight(town::Sight::Greenbread),
            Stand::Sight(town::Sight::Crate {
                crop: town::Crop::Gyut,
            }),
            Stand::Sight(town::Sight::Hides),
            Stand::Sight(town::Sight::Hearts),
            Stand::Sight(town::Sight::FarmSign),
            Stand::Sight(town::Sight::TavernSign { n: 13 }),
            Stand::Sight(town::Sight::BlackTub),
            Stand::Sight(town::Sight::TeaTable),
            Stand::Sight(town::Sight::GreatFish),
            Stand::Sight(town::Sight::Boulder),
            Stand::Sight(town::Sight::CentralHut),
            Stand::Sight(town::Sight::Board {
                says: town::Words::TwoHearts,
            }),
            Stand::Sight(town::Sight::Dummy),
            Stand::Sight(town::Sight::FostStone),
            Stand::Sprite(Sprite::Pine),
        ] {
            let mut m = Mesh::default();
            m.stand(&thing(stand));
            assert!(m.triangles() > 0);
            assert!(
                m.corners
                    .iter()
                    .all(|c| c.at[1] >= 0.0 && c.at.iter().all(|v| v.is_finite()))
            );
        }
    }
}
