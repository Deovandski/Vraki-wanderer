//! How the sights of a town or two are built, and what rises from them: smoke, steam, water and flames.

use crate::{
    Layer, Mesh, TEXELS,
    mesh::Own,
    textures::{Draw, Page, stones},
};
use std::f32::consts::{PI, TAU};
use town::{Sight, Stand, Thing};

/// What the sights are made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Stuff {
    /// Pale stone with a square opening, and a fire in it.
    FireHole,
    /// The dark stones of a fireplace's dome.
    Dome,
    /// What hot water leaves behind: red.
    RedCrust,
    /// The same in yellow.
    YellowCrust,
    /// The face of a quarry, with the marks of the drills.
    Quarried,
    /// A way into a mine: timber, a lamp and the dark.
    MineMouth,
    /// Red feathers. One sees through between them.
    RedWing,
    /// A tent's cloth.
    Canvas,
    /// Its front, with a way in.
    TentDoor,
    /// Thick steam or smoke.
    Steam,
    /// The same, almost gone.
    ThinSteam,
    /// Water that is thrown up.
    Jet,
    /// A flame.
    Flame,
    /// `animals.rs`, from here on: an Egua's dappled coat.
    EguaHide,
    /// Its orange mane.
    Mane,
    /// A Wooly's.
    Wool,
    /// The cloth over a wagon.
    Cover,
    /// A wagon's wheel.
    CartWheel,
    /// The feathers of a Winga: blue, yellow and red.
    BlueWing,
    /// Those of a Winga of Tolerideme.
    PinkWing,
    /// The door of a barn.
    BarnDoor,
    /// Rakuja, with its fruits.
    Vine,
    /// `falls.rs`: water that falls a long way.
    Falling,
    /// `bruntos.rs`, from here on: a Brunto's red brown fur.
    Russet,
    /// Its pale mane.
    Ruff,
    /// Its hands, its feet and its face.
    PinkSkin,
    /// Wood that is cut into fur.
    Carved,
    /// The same, for a mane of long locks.
    CarvedRuff,
    /// A leaf of a Lonllow, cut from wood.
    CarvedLeaf,
    /// `mountain.rs`, from here on: rock that the sand of a desert has worn.
    SandRock,
    /// The mud of a statue.
    Mud,
    /// Fost stone.
    Fost,
    /// The skin of a cactus.
    Cactus,
    /// `roundies.rs`, from here on: a White Roundie's dark fur.
    RoundieFur,
    /// Its pale belly.
    RoundieBelly,
    /// The orange fur around its neck.
    RoundieCollar,
    /// One of the striped tendrils that hang from that.
    Tendril,
    /// Its face.
    RoundieFace,
    /// `monuments.rs`: gold.
    Gold,
    /// The metal of a white bell.
    Bell,
    /// `saynas.rs`, from here on: the hide of a male.
    Spotted,
    /// That of a female.
    Striped,
    /// A face with large black eyes.
    SaynaFace,
    /// An ear from the front.
    SaynaEar,
    /// The same from behind.
    SaynaEarBack,
    /// The face of one that is made of mud.
    MudFace,
    /// `end_lake.rs`, from here on: old concrete, with its cracks.
    Concrete,
    /// What runs out of a sewer.
    Slurry,
    /// `arena.rs`: pale stone with an arch in it.
    Arches,
    /// `baths.rs`, from here on: bamboo.
    Bamboo,
    /// The banner of OutBalls.
    OutBanner,
    /// That of InBalls.
    InBanner,
    /// Soap.
    Soap,
    /// `works.rs`, from here on: dark iron.
    Iron,
    /// The front of a weight, that says how heavy it is.
    Heavy,
    /// The dial of a scale.
    Dial,
    /// The sign of a bakery of finger cakes.
    CakeSign,
    /// Eight trays of them.
    Trays,
    /// `schools.rs`, from here on: the signs of the first four of Forway's schools.
    Signs,
    /// Those of the next four.
    MoreSigns,
    /// That of the last one.
    LastSign,
    /// Straw, bound with rope.
    Straw,
    /// `harbour.rs`, from here on: panes in a white frame.
    Glass,
    /// Fish on a line.
    DryFish,
    /// A basket.
    Basket,
    /// The skin of a nari bomb, deep blue.
    NariBombs,
    /// Ice.
    Ice,
    /// `trades.rs`, from here on: copper.
    Copper,
    /// The wood of a redtree.
    RedWood,
    /// The end of a redtree trunk.
    RedRings,
    /// A jar of black honey.
    Jar,
    /// A mug of beer.
    Mug,
    /// Sheets of paper on a board.
    Notices,
    /// `farms.rs`, from here on: a bush of Gyut.
    GyutBush,
    /// One of Siguash.
    SiguashBush,
    /// A tree with Greenbreads.
    GreenbreadTree,
    /// Carbey.
    Carbey,
    /// The skin of a Gyut.
    GyutSkin,
    /// That of a Greenbread.
    Rind,
    /// A hide.
    Hide,
    /// Two hearts on a banner.
    Hearts,
    /// `taverns.rs`: four signs.
    Taverns,
    /// Four more.
    MoreTaverns,
    /// And four others.
    OtherTaverns,
    /// The last ones.
    LastTaverns,
    /// The biggest catch.
    GreatFish,
    /// What one writes on.
    Paper,
    /// `ways.rs`: the sun in a mirror far away.
    Flash,
    /// `bentis.rs`, from here on: a Benti's own feathers.
    BentiFeathers,
    /// The wool that comes out between them. One sees through its gaps.
    BentiWool,
    /// A lock of it.
    BentiLock,
    /// One of its eyes.
    BentiEye,
}

impl Stuff {
    /// How many there are.
    pub const COUNT: usize = Stuff::BentiEye as usize + 1;
}

/// How far from the eye something still rises.
const FAR: f32 = 420.0;

/// Something between 0 and 1 that belongs to a spot.
fn own_time(t: &Thing) -> f32 {
    (t.x * 0.137 + t.z * 0.311).rem_euclid(1.0)
}

/// How high a geyser throws its water, as a part of the most it can: nothing for most of its time.
fn eruption(t: &Thing, seconds: f64) -> f32 {
    const EVERY: f64 = 26.0;
    const PART: f32 = 0.36;
    let now = (seconds / EVERY + f64::from(own_time(t))).rem_euclid(1.0) as f32;
    if now > PART {
        return 0.0;
    }
    (now / PART * PI).sin().powf(0.5)
}

impl Mesh {
    /// Adds a sight's triangles.
    pub(crate) fn sight(&mut self, t: &Thing, sight: Sight) {
        match sight {
            Sight::Fireplace => self.fireplace(t),
            Sight::Geyser => self.geyser(t),
            Sight::SkinPeeler => self.skin_peeler(t),
            Sight::Ledges => self.ledges(t),
            Sight::Blocks => self.blocks(t),
            Sight::Crane => self.crane(t),
            Sight::Mine { cold } => self.mine(t, cold),
            Sight::RedWinga => self.red_winga(t),
            Sight::GreatBrunto => self.great_brunto(t),
            Sight::Sunshade => self.sunshade(t),
            Sight::Tent => self.tent(t),
            Sight::Campfire => self.campfire(t),
            Sight::Barn => self.barn(t),
            Sight::HallRoof => self.hall_roof(t),
            Sight::HallSide => self.hall_side(t),
            Sight::BarStand => self.bar_stand(t),
            Sight::Spur => self.spur(t),
            Sight::Porch => self.porch(t, [t.w / 2.0, t.d / 2.0], 0.0, t.high),
            Sight::LineEnd => self.line_end(t),
            Sight::Face { .. } => self.cliff_face(t, 1.0),
            Sight::Falls { .. } => self.cliff_face(t, 0.6),
            Sight::Spray | Sight::Cloud => {}
            Sight::Fence => self.fence(t),
            Sight::Vines => self.vines(t),
            Sight::Slope { n } => self.slope(t, n),
            Sight::Hole => self.hole(t),
            Sight::OpenGate => self.open_gate(t),
            Sight::GatePost => self.gate_post(t),
            Sight::MudWall => self.mud_wall(t),
            Sight::Guardhouse => self.guardhouse(t),
            Sight::MudBeast => self.mud_beast(t),
            Sight::MudSayna => self.mud_sayna(t),
            Sight::Cactus => self.cactus(t),
            Sight::Ballista => self.ballista(t),
            Sight::Triangle => self.triangle(t),
            Sight::Pillar => self.pillar(t),
            Sight::TriangleRoof => self.triangle_roof(t),
            Sight::WhiteBell => self.white_bell(t),
            Sight::Outfall => self.outfall(t),
            Sight::Rod => self.rod(t),
            Sight::Arcade => self.arcade(t),
            Sight::Flag { n } => self.flag(t, n),
            Sight::Stage => self.stage(t),
            Sight::Spring => self.spring(t),
            Sight::Screen => self.screen(t),
            Sight::BathGate { inner } => self.bath_gate(t, inner),
            Sight::Soap => self.soap(t),
            Sight::Cog { .. } => self.cog(t),
            Sight::Smokestack => self.smokestack(t),
            Sight::CakeSign => self.cake_sign(t),
            Sight::Cakes => self.cakes(t),
            Sight::Sacks => self.sacks(t),
            Sight::ScalePlate => self.scale_plate(t),
            Sight::ScaleDial => self.scale_dial(t),
            Sight::Weight => self.weight(t),
            Sight::SchoolSign { n } => self.school_sign(t, n),
            Sight::Cauldron => self.cauldron(t),
            Sight::Cloths { n } => self.cloths(t, n),
            Sight::Anvil => self.anvil(t),
            Sight::Dummy => self.dummy(t),
            Sight::FostStone => self.fost_stone(t),
            Sight::Stocks => self.stocks(t),
            Sight::Ship => self.ship(t),
            Sight::Rowboat => self.rowboat(t),
            Sight::Mooring => self.mooring(t),
            Sight::Timber => self.timber(t),
            Sight::Greenhouse => self.greenhouse(t),
            Sight::Baskets => self.baskets(t),
            Sight::Vat => self.vat(t),
            Sight::Ice => self.ice(t),
            Sight::Barrels => self.barrels(t),
            Sight::Bombs => self.nari_bombs(t),
            Sight::Still => self.still(t),
            Sight::Tasting => self.tasting(t),
            Sight::RedTimber => self.red_timber(t),
            Sight::RedPlanks => self.red_planks(t),
            Sight::Jars => self.jars(t),
            Sight::FishRack => self.fish_rack(t),
            Sight::Notices => self.notices(t),
            Sight::Plant { crop } => self.plant(t, crop),
            Sight::Carbey => self.carbey(t),
            Sight::GreatGyut => self.great_gyut(t),
            Sight::Greenbread => self.greenbread(t),
            Sight::Crate { crop } => self.crate_of(t, crop),
            Sight::Hides => self.hides(t),
            Sight::Hearts => self.hearts(t),
            Sight::FarmSign => self.farm_sign(t),
            Sight::TavernSign { n } => self.tavern_sign(t, n),
            Sight::BlackTub => self.black_tub(t),
            Sight::TeaTable => self.tea_table(t),
            Sight::GreatFish => self.great_fish(t),
            Sight::Boulder => self.boulder(t),
            Sight::CentralHut => self.central_hut(t),
            Sight::Board { says } => self.board(t, says),
            Sight::Signpost => self.signpost(t),
            Sight::SharedWagon => self.shared_wagon(&Own::of(t), None),
            Sight::SignalTower => self.signal_tower(t),
        }
    }

    /// Adds what rises from the sights at one moment, for an eye at one spot and in a wind, in metres a second.
    pub fn rising<'a>(
        &mut self,
        sights: impl IntoIterator<Item = &'a Thing>,
        eye: [f32; 2],
        wind: [f32; 2],
        seconds: f64,
    ) {
        for t in sights {
            let Stand::Sight(sight) = t.stand else {
                continue;
            };
            if (t.x - eye[0]).hypot(t.z - eye[1]) > FAR {
                continue;
            }
            let m = [t.x, t.z];
            // What moves up and down fast, but never as a machine would.
            let shake = |n: f32| {
                let s = (seconds % 1000.0) as f32;
                (s * 9.0 + n).sin() * 0.05 + (s * 14.3 + n * 2.0).sin() * 0.04
            };
            match sight {
                Sight::Fireplace => {
                    self.puffs(t, m, [t.high, t.high * 1.5], t.w * 0.22, wind, seconds);
                }
                Sight::Campfire => {
                    // The one in the Central Hut is far larger than what a camp cooks on.
                    let large = (t.w / 1.6).max(1.0);
                    let high = 1.2 * large * (1.0 + 2.0 * shake(own_time(t) * 9.0));
                    self.hang(m, 0.15, [large, high], Layer::Sight(Stuff::Flame));
                    let smoke = [1.2 * large, 5.0 * large];
                    self.puffs(t, m, smoke, 0.5 * large.sqrt(), wind, seconds);
                }
                Sight::Geyser => {
                    let up = eruption(t, seconds);
                    if up > 0.0 {
                        let high = 13.0 * up * (1.0 + shake(1.0));
                        self.hang(m, 0.8, [2.2, high], Layer::Sight(Stuff::Jet));
                    }
                    let steam = [1.0, 5.0 + 14.0 * up];
                    self.puffs(t, m, steam, 1.1 + 1.4 * up, wind, seconds);
                }
                Sight::SkinPeeler => {
                    let own = Own::of(t);
                    for (n, (u, v, y, high)) in JETS.into_iter().enumerate() {
                        let from = own.at(u * t.w, v * t.w);
                        let high = high * (1.0 + 1.6 * shake(n as f32 * 3.0));
                        let low = y * t.high - 0.5;
                        self.hang(from, low, [2.6, high], Layer::Sight(Stuff::Jet));
                    }
                    self.puffs(t, m, [t.high * 0.8, 30.0], 3.6, wind, seconds);
                }
                Sight::Face { .. } => self.high_clouds(t, seconds),
                Sight::Falls { .. } => {
                    self.falling_water(t, seconds);
                    self.high_clouds(t, seconds);
                    let foot = Own::of(t).at(0.0, 9.0);
                    self.puffs(t, foot, [0.0, 26.0], 6.0, wind, seconds);
                }
                Sight::Cog { teeth } => self.turning_cog(t, teeth, seconds),
                Sight::Smokestack => {
                    self.puffs(t, m, [t.high, 13.0], t.w * 0.45, wind, seconds);
                }
                Sight::Cauldron => {
                    let high = 0.55 * (1.0 + 2.0 * shake(own_time(t) * 9.0));
                    self.hang(m, 0.1, [0.8, high], Layer::Sight(Stuff::Flame));
                    self.puffs(t, m, [t.high, 3.5], 0.35, wind, seconds);
                }
                Sight::Spray => self.puffs(t, m, [0.0, 15.0], 4.5, wind, seconds),
                Sight::Cloud => self.low_cloud(t, seconds),
                Sight::Outfall => self.slurry(t, seconds),
                Sight::Spring => {
                    for n in 0..3u8 {
                        let (s, c) = (f32::from(n) * 2.1 + 0.4).sin_cos();
                        let far = t.w * 0.27;
                        let from = [m[0] + c * far, m[1] + s * far];
                        let high = 5.0 + f32::from(n);
                        self.puffs(t, from, [0.1, high], 0.8, wind, seconds);
                    }
                }
                _ => {}
            }
        }
    }

    /// Adds what one sees of a great cliff from farther away than anything else, for an eye that sees so far.
    pub fn beyond<'a>(
        &mut self,
        sights: impl IntoIterator<Item = &'a Thing>,
        eye: [f32; 2],
        far: f32,
    ) {
        for t in sights {
            match t.stand {
                Stand::Sight(Sight::Face { far: true }) => self.far_face(t, false, eye, far),
                Stand::Sight(Sight::Falls { far: true }) => self.far_face(t, true, eye, far),
                _ => {}
            }
        }
    }

    /// Clouds that rise from a spot, grow, and are gone: from how high, how far, and how wide the first one is.
    fn puffs(
        &mut self,
        t: &Thing,
        m: [f32; 2],
        [low, far]: [f32; 2],
        wide: f32,
        wind: [f32; 2],
        seconds: f64,
    ) {
        const COUNT: usize = 9;
        /// Metres a second.
        const SPEED: f64 = 1.6;
        let time = (seconds * SPEED / f64::from(far)) as f32 + own_time(t);
        for n in 0..COUNT {
            let gone = (time + n as f32 / COUNT as f32).rem_euclid(1.0);
            let sway = (gone * 5.0 + n as f32 * 2.1).sin() * wide * gone;
            // The wind bends it more and more on its way up.
            let blown = wind.map(|w| (w * 0.3).clamp(-1.2, 1.2) * far * gone * gone);
            let at = [m[0] + sway + blown[0], m[1] - sway * 0.6 + blown[1]];
            let size = wide * (1.0 + 2.2 * gone);
            let stuff = if gone < 0.45 {
                Stuff::Steam
            } else {
                Stuff::ThinSteam
            };
            let up = low + far * gone - size * 0.3;
            self.hang(at, up.max(0.0), [size, size], Layer::Sight(stuff));
        }
    }

    /// A round dome over a wall with a fire in every bay, as in the drawing in the World Lore.
    fn fireplace(&mut self, t: &Thing) {
        const SIDES: usize = 10;
        const STEPS: usize = 5;
        const WALL: f32 = 0.38;
        let (m, r) = ([t.x, t.z], t.w / 2.0);
        let low = t.high * WALL;
        let hole = Layer::Sight(Stuff::FireHole);
        self.ring(m, [r, r * 1.04], [0.0, low], hole, 1.0, SIDES);
        let at = |k: usize| {
            let (s, c) = (k as f32 / STEPS as f32 * PI * 0.43).sin_cos();
            (r * 1.04 * c, low + (t.high - low) * s)
        };
        let dome = Layer::Sight(Stuff::Dome);
        for k in 0..STEPS {
            let ((r0, y0), (r1, y1)) = (at(k), at(k + 1));
            self.ring(m, [r0, r1], [y0, y1], dome, 0.7, SIDES);
        }
        let (r1, y1) = at(STEPS);
        let rim = [y1 - 0.05, y1 + r * 0.1];
        self.ring(m, [r1 * 1.15, r1 * 1.25], rim, Layer::Stone, 0.3, SIDES);
        let lid = [rim[1] - 0.05; 2];
        self.ring(m, [r1 * 1.25, 0.05], lid, Layer::Beam, 0.3, SIDES);
    }

    fn geyser(&mut self, t: &Thing) {
        const SIDES: usize = 10;
        let (m, r) = ([t.x, t.z], t.w / 2.0);
        let (red, yellow) = (Stuff::RedCrust, Stuff::YellowCrust);
        let (a, b) = (t.high * 0.45, t.high);
        self.ring(m, [r, r * 0.8], [0.0, a], Layer::Sight(yellow), 0.5, SIDES);
        self.ring(
            m,
            [r * 0.8, r * 0.42],
            [a, b],
            Layer::Sight(red),
            0.5,
            SIDES,
        );
        let hole = [b - 0.15; 2];
        self.ring(m, [r * 0.44, 0.05], hole, Layer::Basin, 0.5, SIDES);
    }

    /// Two high spires and small ones, on wide flat steps.
    fn skin_peeler(&mut self, t: &Thing) {
        /// Where each spire stands, how thick it is, and its part of the height.
        const SPIRES: [(f32, f32, f32, f32); 5] = [
            (0.1, 0.0, 0.3, 1.0),
            (-0.18, 0.06, 0.24, 0.86),
            (-0.4, -0.02, 0.14, 0.48),
            (0.36, -0.08, 0.17, 0.42),
            (0.02, -0.28, 0.2, 0.34),
        ];
        const STEPS: usize = 6;
        let own = Own::of(t);
        let m = own.m;
        let yellow = Layer::Sight(Stuff::YellowCrust);
        for (n, wide) in [0.98, 0.84, 0.7].into_iter().enumerate() {
            let (r, y) = (t.w * wide, n as f32 * 0.55);
            self.ring(m, [r, r * 0.97], [y, y + 0.55], yellow, 0.3, 16);
            let top = [y + 0.55; 2];
            self.ring(m, [r * 0.97, r * 0.5], top, yellow, 1.0, 16);
        }
        let red = Layer::Sight(Stuff::RedCrust);
        for (n, (u, v, wide, high)) in SPIRES.into_iter().enumerate() {
            let p = own.at(u * t.w, v * t.w);
            let at = |k: usize| {
                let up = k as f32 / STEPS as f32;
                let bulge = 1.0 + 0.13 * (k as f32 * 2.1 + n as f32 * 1.3).sin();
                let r = wide * t.w * (1.0 - up * 0.82) * bulge;
                (r, 1.4 + (high * t.high - 1.4) * up)
            };
            for k in 0..STEPS {
                let ((r0, y0), (r1, y1)) = (at(k), at(k + 1));
                self.ring(p, [r0, r1], [y0, y1], red, 0.6, 9);
            }
            let (r, y) = at(STEPS);
            self.ring(p, [r, 0.05], [y, y], Layer::Basin, 0.3, 9);
        }
    }

    fn ledges(&mut self, t: &Thing) {
        const ROWS: usize = 3;
        /// How wide its front is, as a part of its back: it is a piece of a ring.
        const NARROW: f32 = 0.55;
        let own = Own::of(t);
        let at = |side: f32, part: f32| {
            let half = t.w / 2.0 * (NARROW + (1.0 - NARROW) * part);
            own.at(side * half, (part - 0.5) * t.d)
        };
        let rock = Layer::Sight(Stuff::Quarried);
        for k in 0..ROWS {
            let (from, to) = (k as f32 / 3.0, (k + 1) as f32 / 3.0);
            let (low, high) = (t.high * from, t.high * to);
            let wide = (t.w * (NARROW + (1.0 - NARROW) * from) / 3.5).max(1.0);
            self.wall(
                at(-1.0, from),
                at(1.0, from),
                [low, high],
                rock,
                [wide, 1.0],
                0.86,
            );
            let top = [(-1.0, from), (1.0, from), (1.0, to), (-1.0, to)].map(|(side, part)| {
                let p = at(side, part);
                ([p[0], high, p[1]], [side * wide / 2.0, part * 3.0])
            });
            self.quad(top, rock, 1.0);
            for side in [-1.0, 1.0] {
                let (a, b) = (at(side, from), at(side, to));
                self.wall(a, b, [0.0, high], rock, [1.0, high / 3.0], 0.7);
            }
        }
        let (a, b) = (at(1.0, 1.0), at(-1.0, 1.0));
        self.wall(a, b, [0.0, t.high], rock, [3.0, 2.0], 0.76);
    }

    fn blocks(&mut self, t: &Thing) {
        let own = Own::of(t);
        for (u, v, y) in [
            (-1.4, -0.7, 0.0),
            (0.2, -0.75, 0.0),
            (1.6, -0.5, 0.0),
            (-0.9, 0.8, 0.0),
            (0.8, 0.75, 0.0),
            (-0.7, -0.4, 1.2),
        ] {
            let up = [y, y + 1.15];
            self.oblong(&own, [u, v], [0.72, 0.6], up, Layer::Stone, 1.6);
        }
    }

    /// A mast, an arm that leans out from it, and a block on its rope.
    fn crane(&mut self, t: &Thing) {
        let own = Own::of(t);
        let at = |u: f32, y: f32, v: f32| {
            let p = own.at(u, v);
            [p[0], y, p[1]]
        };
        let top = t.high;
        self.oblong(&own, [0.0; 2], [1.2, 1.2], [0.0, 0.3], Layer::Boards, 2.0);
        self.beam(at(0.0, 0.0, 0.0), at(0.0, top, 0.0), 0.36, Layer::Beam);
        for (u, v) in [(1.1, 0.0), (-1.1, 0.0), (0.0, 1.1), (0.0, -1.1)] {
            self.beam(at(u, 0.2, v), at(0.0, 2.6, 0.0), 0.2, Layer::Beam);
        }
        let tip = at(4.6, top - 0.6, -1.6);
        self.beam(at(0.0, top * 0.55, 0.0), tip, 0.28, Layer::Beam);
        self.beam(at(0.0, top, 0.0), tip, 0.08, Layer::Cloth);
        let load = at(4.6, 3.2, -1.6);
        self.beam(tip, load, 0.08, Layer::Cloth);
        let up = [2.1, 3.2];
        self.oblong(&own, [4.6, -1.6], [0.75, 0.6], up, Layer::Stone, 1.6);
    }

    fn mine(&mut self, t: &Thing, cold: bool) {
        const SIDES: usize = 9;
        let own = Own::of(t);
        let r = t.w / 2.0;
        let rock = if cold { Layer::ColdCrag } else { Layer::Crag };
        /// Heaps that grew into one: where each lies, how wide it is, and its part of the height.
        const HEAPS: [(f32, f32, f32, f32); 5] = [
            (0.0, 0.12, 0.84, 0.8),
            (0.2, 0.34, 0.62, 1.0),
            (-0.42, 0.2, 0.5, 0.62),
            (0.5, -0.1, 0.42, 0.46),
            (-0.3, -0.42, 0.36, 0.34),
        ];
        const STEPS: [(f32, f32); 4] = [(1.0, 0.0), (0.8, 0.4), (0.5, 0.78), (0.16, 1.0)];
        for (n, (u, v, wide, high)) in HEAPS.into_iter().enumerate() {
            let m = own.at(u * r, v * r);
            for (k, pair) in STEPS.windows(2).enumerate() {
                let ((r0, y0), (r1, y1)) = (pair[0], pair[1]);
                let bump = |k: usize| 1.0 + 0.1 * ((n * 3 + k * 2) as f32 * 1.7).sin();
                let round = [r0 * wide * r * bump(k), r1 * wide * r * bump(k + 1)];
                let up = [y0 * high * t.high, y1 * high * t.high];
                self.ring(m, round, up, rock, 0.5, SIDES - n % 3);
            }
            let top = [high * t.high; 2];
            self.ring(m, [0.18 * wide * r, 0.05], top, rock, 0.3, SIDES - n % 3);
        }
        // The way in stands out of the hill, on the side of the street.
        let (half, high) = (2.1, 3.6);
        let front = -r * 0.86;
        self.porch(t, [half, 2.4], front + 2.4, high);
    }

    /// The way into a rock: half as wide and deep as `half`, its middle `v` behind the middle of the thing.
    pub(crate) fn porch(&mut self, t: &Thing, [half, deep]: [f32; 2], v: f32, high: f32) {
        let own = Own::of(t);
        self.oblong(&own, [0.0, v], [half, deep], [0.0, high], Layer::Beam, 1.2);
        let front = v - deep - 0.05;
        let (a, b) = (own.at(-half, front), own.at(half, front));
        let mouth = Layer::Sight(Stuff::MineMouth);
        self.wall(a, b, [0.0, high], mouth, [1.0, 1.0], 1.0);
    }

    fn tent(&mut self, t: &Thing) {
        let own = Own::of(t);
        let (w, d) = (t.w / 2.0, t.d / 2.0);
        let at = |u: f32, y: f32, v: f32| {
            let p = own.at(u, v);
            [p[0], y, p[1]]
        };
        let cloth = Layer::Sight(Stuff::Canvas);
        for (side, shade) in [(-1.0, 1.0), (1.0, 0.8)] {
            self.quad(
                [
                    (at(side * w, 0.0, -d), [0.0, 1.0]),
                    (at(side * w, 0.0, d), [2.0, 1.0]),
                    (at(0.0, t.high, d), [2.0, 0.0]),
                    (at(0.0, t.high, -d), [0.0, 0.0]),
                ],
                cloth,
                shade,
            );
        }
        for (v, layer) in [(-d, Layer::Sight(Stuff::TentDoor)), (d, cloth)] {
            // The ends are a little inside, so that the roof stands over them.
            let v = v * 0.94;
            self.quad(
                [
                    (at(-w * 0.94, 0.0, v), [0.0, 1.0]),
                    (at(w * 0.94, 0.0, v), [1.0, 1.0]),
                    (at(0.02, t.high * 0.95, v), [0.52, 0.0]),
                    (at(-0.02, t.high * 0.95, v), [0.48, 0.0]),
                ],
                layer,
                0.9,
            );
        }
    }

    fn campfire(&mut self, t: &Thing) {
        let (m, r) = ([t.x, t.z], t.w / 2.0);
        self.ring(m, [r, r * 0.9], [0.0, 0.28], Layer::Stone, 0.2, 9);
        self.ring(m, [r * 0.9, r * 0.6], [0.28, 0.1], Layer::Stone, 0.2, 9);
        self.ring(m, [r * 0.6, 0.05], [0.1, 0.1], Layer::Beam, 0.2, 9);
        let own = Own::of(t);
        for a in [0.4_f32, 2.5, 4.6] {
            let (s, c) = a.sin_cos();
            let p = own.at(c * r * 0.6, s * r * 0.6);
            let top = [m[0], 0.62, m[1]];
            self.beam([p[0], 0.12, p[1]], top, 0.16, Layer::OldBark);
        }
    }

    /// Two towers of rope with an arm in each, a slide between them, and a frame under all that. The World Lore has a
    /// drawing of such a one. This one throws babies, so there are "spaces that fit babies, like an indent on the wood that
    /// each fits a baby" (Deovandski, 2026-12-31, issue 118).
    fn ballista(&mut self, t: &Thing) {
        let own = Own::of(t);
        let at = |u: f32, y: f32, v: f32| {
            let p = own.at(u, v);
            [p[0], y, p[1]]
        };
        let (w, d, high) = (t.w / 2.0, t.d / 2.0, t.high);
        let (wood, dark) = (Layer::Boards, Layer::Beam);
        // The frame, and the box that carries the slide.
        for u in [-w * 0.6, w * 0.6] {
            self.oblong(&own, [u, 0.0], [0.28, d], [0.0, 0.5], dark, 1.5);
        }
        for v in [-d * 0.9, 0.0, d * 0.9] {
            self.oblong(&own, [0.0, v], [w * 0.75, 0.22], [0.05, 0.45], wood, 1.5);
        }
        let front = -d * 0.45;
        let deck = high * 0.42;
        self.oblong(&own, [0.0, front], [1.0, 1.0], [0.5, deck], wood, 1.5);
        self.slide(&own, [(d * 0.95, 0.75), (-d * 1.1, high * 0.72)]);
        for u in [-1.5, 1.5] {
            let post = [deck - 0.3, high];
            self.oblong(&own, [u, front], [0.42, 0.5], post, dark, 1.2);
            let rope = [deck + 0.3, high - 0.4];
            self.ring(
                own.at(u, front - 0.55),
                [0.24, 0.24],
                rope,
                Layer::Cloth,
                3.0,
                6,
            );
        }
        let head = [high, high + 0.4];
        self.oblong(&own, [0.0, front], [2.0, 0.6], head, dark, 1.2);
        let arm = high * 0.7;
        for side in [-1.0, 1.0] {
            let end = at(side * w * 1.25, arm, front + 1.6);
            self.beam(at(side * 1.55, arm, front - 0.3), end, 0.3, dark);
            self.beam(end, at(0.0, 2.0, d * 0.45), 0.07, Layer::Cloth);
        }
    }

    /// The slide of the ballista, which leans: low where it is loaded, high where it aims. Two rows of dents lie in it, each
    /// as long and as deep as a baby, with rounded ends. `ends` are how far back and how high its floor begins and ends.
    fn slide(&mut self, own: &Own, ends: [(f32, f32); 2]) {
        /// Half of its width, how thick it is, and how deep a dent is.
        const HALF: f32 = 0.98;
        const THICK: f32 = 0.55;
        const DEEP: f32 = 0.3;
        /// How long and how wide a dent is, and how far it is to the next.
        const DENT: [f32; 2] = [0.78, 0.66];
        const NEXT: f32 = 1.0;
        /// How much of its length has dents: before that lies what pushes them.
        const FROM: f32 = 0.9;
        let [(v0, y0), (v1, y1)] = ends;
        let long = (v1 - v0).hypot(y1 - y0);
        let (along, up) = ((v1 - v0) / long, (y1 - y0) / long);
        // Across it, along it and out of it.
        let at = |u: f32, l: f32, h: f32| {
            own.spot(u, y0 + up * l + along.abs() * h, v0 + along * l + up * h)
        };
        let mut board = |c: [[f32; 3]; 4], layer: Layer, shade: f32| {
            let [w, l] = [(0, 1), (1, 2)].map(|(a, b): (usize, usize)| {
                (0..3)
                    .map(|i| (c[a][i] - c[b][i]).powi(2))
                    .sum::<f32>()
                    .sqrt()
                    / 2.0
            });
            self.quad(
                [
                    (c[0], [0.0, l]),
                    (c[1], [w, l]),
                    (c[2], [w, 0.0]),
                    (c[3], [0.0, 0.0]),
                ],
                layer,
                shade,
            );
        };
        let wood = Layer::Boards;
        // Its sides, its ends and what one sees from below.
        for u in [-HALF, HALF] {
            board(
                [
                    at(u, 0.0, 0.0),
                    at(u, long, 0.0),
                    at(u, long, THICK),
                    at(u, 0.0, THICK),
                ],
                wood,
                0.8,
            );
        }
        for l in [0.0, long] {
            board(
                [
                    at(-HALF, l, 0.0),
                    at(HALF, l, 0.0),
                    at(HALF, l, THICK),
                    at(-HALF, l, THICK),
                ],
                wood,
                0.7,
            );
        }
        board(
            [
                at(-HALF, 0.0, 0.0),
                at(HALF, 0.0, 0.0),
                at(HALF, long, 0.0),
                at(-HALF, long, 0.0),
            ],
            wood,
            0.6,
        );
        // The top, around the dents.
        let count = ((long - FROM) / NEXT) as usize;
        let mut top = |[u0, u1]: [f32; 2], [l0, l1]: [f32; 2]| {
            board(
                [
                    at(u0, l0, THICK),
                    at(u1, l0, THICK),
                    at(u1, l1, THICK),
                    at(u0, l1, THICK),
                ],
                wood,
                1.0,
            );
        };
        let [l, w] = DENT;
        let rows = [-HALF / 2.0, HALF / 2.0];
        top([-HALF, HALF], [0.0, FROM]);
        top([-HALF, HALF], [FROM + count as f32 * NEXT, long]);
        for [a, b] in [
            [-HALF, rows[0] - w / 2.0],
            [rows[0] + w / 2.0, rows[1] - w / 2.0],
            [rows[1] + w / 2.0, HALF],
        ] {
            top([a, b], [FROM, FROM + count as f32 * NEXT]);
        }
        // Where each dent begins, and its middle across.
        let dents: Vec<[f32; 2]> = (0..count)
            .flat_map(|n| rows.map(|u| [u, FROM + (n as f32 + 0.5) * NEXT - l / 2.0]))
            .collect();
        for &[u, dent] in &dents {
            let rest = (NEXT - l) / 2.0;
            top([u - w / 2.0, u + w / 2.0], [dent - rest, dent]);
            top([u - w / 2.0, u + w / 2.0], [dent + l, dent + l + rest]);
        }
        for [u, dent] in dents {
            let half = [w / 2.0, l / 2.0];
            self.dent(&at, [u, dent + l / 2.0], half, [THICK, THICK - DEEP]);
        }
    }

    /// A round hollow: a rim of wood in the corners of its opening, a wall that gets narrower, and a floor.
    fn dent(
        &mut self,
        at: &impl Fn(f32, f32, f32) -> [f32; 3],
        [u, l]: [f32; 2],
        [w, h]: [f32; 2],
        [top, floor]: [f32; 2],
    ) {
        const SIDES: usize = 8;
        let ring = |k: usize, part: f32, up: f32| {
            let (s, c) = ((k as f32 + 0.5) / SIDES as f32 * TAU).sin_cos();
            // A little squarer than an oval.
            let wide = |v: f32| (v * 1.12).clamp(-1.0, 1.0) * part;
            at(u + wide(c) * w, l + wide(s) * h, up)
        };
        let uv = |k: usize| [k as f32 * 0.25, 0.0];
        for k in 0..SIDES {
            let corner = {
                let (s, c) = ((k as f32 + 0.5) / SIDES as f32 * TAU).sin_cos();
                at(u + w * c.signum(), l + h * s.signum(), top)
            };
            if k % 2 == 0 {
                let rim = [ring(k, 1.0, top), ring(k + 1, 1.0, top), corner, corner];
                self.quad(rim.map(|p| (p, [0.2, 0.2])), Layer::Boards, 1.0);
            }
            let wall = [
                (ring(k, 0.78, floor), [0.0, 0.3]),
                (ring(k + 1, 0.78, floor), [0.25, 0.3]),
                (ring(k + 1, 1.0, top), [0.25, 0.0]),
                (ring(k, 1.0, top), [0.0, 0.0]),
            ];
            self.quad(wall, Layer::Boards, 0.72);
        }
        for k in [0, 2, 4] {
            let q = [0, k + 1, k + 2, k + 3].map(|k| (ring(k, 0.78, floor), uv(k)));
            self.quad(q, Layer::Boards, 0.52);
        }
    }

    /// A straight piece of timber or rope from one spot to another.
    pub(crate) fn beam(&mut self, a: [f32; 3], b: [f32; 3], thick: f32, layer: Layer) {
        let way = [0, 1, 2].map(|i| b[i] - a[i]);
        let long = way[0].hypot(way[1]).hypot(way[2]).max(1e-3);
        let flat = way[0].hypot(way[2]);
        // One side that is level, and one that is square to both.
        let level = if flat > 1e-3 {
            [-way[2] / flat, 0.0, way[0] / flat]
        } else {
            [1.0, 0.0, 0.0]
        };
        let n = way.map(|v| v / long);
        let up = [
            level[1] * n[2] - level[2] * n[1],
            level[2] * n[0] - level[0] * n[2],
            level[0] * n[1] - level[1] * n[0],
        ];
        let h = thick / 2.0;
        let edge = |p: [f32; 3], l: f32, u: f32| {
            let q = [0, 1, 2].map(|i| p[i] + (level[i] * l + up[i] * u) * h);
            [q[0], q[1].max(0.0), q[2]]
        };
        let times = (long / 2.0).max(1.0);
        let around = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        for k in 0..4 {
            let ((l0, u0), (l1, u1)) = (around[k], around[(k + 1) % 4]);
            self.quad(
                [
                    (edge(a, l0, u0), [0.0, times]),
                    (edge(a, l1, u1), [0.3, times]),
                    (edge(b, l1, u1), [0.3, 0.0]),
                    (edge(b, l0, u0), [0.0, 0.0]),
                ],
                layer,
                [0.7, 0.85, 1.0, 0.8][k],
            );
        }
    }
}

/// The Skin Peeler's two jets: where, from what part of the height, and how high.
const JETS: [(f32, f32, f32, f32); 2] = [(0.1, 0.0, 1.0, 9.0), (-0.18, 0.06, 0.86, 7.5)];

/// A cloud: how much of it is left, from 0 to 1.
fn cloud(p: &mut Page<'_>, left: f32) {
    p.each(|x, y| {
        let far = |u: f32, v: f32, r: f32| ((x as f32 - u).hypot(y as f32 - v) - r).min(9.0);
        let edge = [
            (11.0, 18.0, 8.5),
            (20.0, 19.0, 8.0),
            (16.0, 11.0, 8.0),
            (15.0, 16.0, 10.0),
        ]
        .into_iter()
        .map(|(u, v, r)| far(u, v, r))
        .fold(9.0, f32::min);
        // In fours, so that a thin cloud is a pattern and not a fog of dots.
        let grain = [0.1, 0.6, 0.85, 0.35][((x & 1) + 2 * (y & 1)) as usize];
        let thick = left * (-edge / 4.0).clamp(0.0, 1.0).sqrt();
        (thick > grain).then_some(if y < 14 { 0xffffff } else { 0xdfe6ee })
    });
}

/// Paints all of it.
pub(crate) fn paint(on: &mut Draw<'_>) {
    const DARK: u32 = 0x3f2832;
    const TIMBER: u32 = 0x733e39;
    on(Layer::Sight(Stuff::FireHole), &|p| {
        stones(p, 0xc9ccd2, 0xa8adb8, 0xdde0e6);
        p.block(8, 9, 23, 27, 0x5a5a66);
        p.block(10, 11, 21, 27, 0x2b2422);
        // The fire: taller in the middle.
        for x in 10..=21 {
            let mid = (x as f32 - 15.5).abs();
            let top = 14 + (mid * 1.5) as i32 + (x * 5 % 3);
            p.block_of(x, top, x, 27, 0xe85a1c, crate::GLOWS);
            p.block_of(x, top + 4, x, 27, 0xf7a622, crate::GLOWS);
            p.block_of(x, top + 8, x, 27, 0xfee761, crate::GLOWS);
        }
    });
    on(Layer::Sight(Stuff::Dome), &|p| {
        stones(p, 0x6d6a72, 0x46434c, 0x8b8890)
    });
    let crust = |p: &mut Page<'_>, [base, dark, light, drip]: [u32; 4]| {
        p.each(|x, y| {
            let wave = ((x as f32 * 0.9).sin() * 2.0 + (x as f32 * 0.37).cos() * 3.0) as i32;
            Some(match (y + wave).rem_euclid(16) {
                0 => light,
                7 | 8 if x % 5 < 3 => dark,
                n if n > 11 && x % 7 < 2 => drip,
                _ => base,
            })
        });
    };
    on(Layer::Sight(Stuff::RedCrust), &|p| {
        crust(p, [0xbe4a2f, 0x8a2a22, 0xe0703a, 0xf7a622]);
    });
    on(Layer::Sight(Stuff::YellowCrust), &|p| {
        crust(p, [0xd9b23a, 0xa8822a, 0xf4dc6a, 0xe08a3a]);
    });
    on(Layer::Sight(Stuff::Quarried), &|p| {
        p.each(|x, y| {
            Some(if y < 2 {
                0xb4b0ac
            } else if x % 8 == 3 && y % 16 < 11 {
                0x6a6666
            } else if (x * 7 + y * 13) % 41 == 0 {
                0xa8a4a0
            } else if y > 29 {
                0x6e6a6a
            } else {
                0x8a8684
            })
        });
    });
    on(Layer::Sight(Stuff::MineMouth), &|p| {
        p.block(0, 0, 31, 31, 0x181425);
        for (x, y, c) in [(6, 8, 0x262030), (10, 12, 0x201a2a)] {
            p.block(x, y, 31 - x, 31, c);
        }
        p.block(0, 0, 31, 3, TIMBER);
        p.block(0, 0, 3, 31, 0xb86f50);
        p.block(28, 0, 31, 31, 0xb86f50);
        p.block(3, 0, 3, 31, DARK);
        p.block(28, 0, 28, 31, DARK);
        // Rails, and a lamp under the beam.
        for y in 20..32 {
            let out = (y - 18) / 2;
            p.block(14 - out, y, 14 - out, y, 0x8b9bb4);
            p.block(17 + out, y, 17 + out, y, 0x8b9bb4);
        }
        p.block(15, 4, 15, 6, 0x8b9bb4);
        p.block_of(14, 7, 17, 10, 0xfee761, crate::GLOWS);
    });
    on(Layer::Sight(Stuff::RedWing), &|p| {
        p.each(|x, y| {
            // Feathers hang from the wing's upper edge, the longer the farther out.
            let feather = x / 4;
            let long = 14 + feather * 2 + (feather % 2) * 2;
            (y < long && (x % 4 != 3 || y < long / 2)).then_some(if y < 4 {
                0x8a2a22
            } else if x % 4 == 0 {
                0xe0703a
            } else if y > long - 4 {
                0x6a1c22
            } else {
                0xbe4a2f
            })
        });
    });
    let canvas = |p: &mut Page<'_>| {
        p.each(|x, y| {
            Some(if y > 29 {
                DARK
            } else if x % 16 < 8 {
                0xd9c49a
            } else {
                0xbe4a2f
            })
        });
    };
    on(Layer::Sight(Stuff::Canvas), &canvas);
    on(Layer::Sight(Stuff::TentDoor), &|p| {
        p.block(0, 0, 31, 31, 0xd9c49a);
        for y in 6..32 {
            let half = (y - 6) / 4;
            p.block(15 - half, y, 16 + half, y, 0x2b2422);
        }
    });
    on(Layer::Sight(Stuff::Steam), &|p| cloud(p, 1.0));
    on(Layer::Sight(Stuff::ThinSteam), &|p| cloud(p, 0.52));
    on(Layer::Sight(Stuff::Jet), &|p| {
        p.each(|x, y| {
            // Wide and torn at the top, narrow at the foot.
            let half = 3.0 + (TEXELS as i32 - 1 - y) as f32 * 0.32;
            let off = (x as f32 - 15.5).abs();
            let whole = off < half * 0.45;
            let torn = off < half && (x * 5 + y * 3) % 7 < 3;
            (whole || torn).then_some(match (x + y * 2) % 5 {
                0 => 0x8bd0ee,
                1 => 0xc0e8ff,
                _ => 0xffffff,
            })
        });
    });
    on(Layer::Sight(Stuff::Falling), &|p| {
        p.each(|x, y| {
            // Threads of water, each as long as it likes, over the darker water behind them.
            let thread = (x * 7 + x / 3 * 5) % 11;
            let along = (y + x * 13).rem_euclid(32);
            Some(match (thread, along) {
                (0..=2, 0..=21) => 0xffffff,
                (3..=5, 6..=27) => 0xd6f0ff,
                (6 | 7, 10..=20) => 0xa8dcf6,
                (9, 0..=8) => 0x4fa8dc,
                _ => 0x84c8ee,
            })
        });
    });
    on(Layer::Sight(Stuff::Flame), &|p| {
        for y in 0..32 {
            let wide = |far: f32| (far * (y as f32 / 31.0 * PI * 0.86).sin().max(0.0)) as i32;
            let lean = ((y as f32 / 32.0 * TAU).sin() * 2.0) as i32;
            for (far, top, c) in [(9.0, 0, 0xe85a1c), (6.0, 9, 0xf7a622), (3.5, 17, 0xfee761)] {
                let half = wide(far);
                if y >= top && half > 0 {
                    p.block_of(16 - half + lean, y, 15 + half + lean, y, c, crate::GLOWS);
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn geyser() -> Thing {
        Thing {
            stand: Stand::Sight(Sight::Geyser),
            x: 10.0,
            z: -20.0,
            w: 5.0,
            d: 5.0,
            turn: 0.0,
            high: 1.0,
            source: 0,
            lot: None,
        }
    }

    #[test]
    fn a_geyser_rests_and_comes_back() {
        let t = geyser();
        let up: Vec<bool> = (0..52).map(|s| eruption(&t, f64::from(s)) > 0.0).collect();
        assert!(up[..26].contains(&true) && up[..26].contains(&false));
        assert_eq!(up[..26], up[26..]);
    }

    #[test]
    fn steam_is_never_under_the_ground_and_only_seen_from_near() {
        let t = geyser();
        for n in 0..200 {
            let mut m = Mesh::default();
            m.rising([&t], [0.0; 2], [2.0, -1.0], f64::from(n) * 0.37);
            assert!(m.triangles() >= 18);
            assert!(m.corners.iter().all(|c| c.at[1] >= 0.0));
        }
        let mut m = Mesh::default();
        m.rising([&t], [5000.0, 0.0], [0.0; 2], 3.0);
        assert_eq!(m.triangles(), 0);
    }
}
