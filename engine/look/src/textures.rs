//! The small pictures on walls, roofs and sprites, drawn by code.

use crate::palette::{BRASS, DARK, LAMPLIGHT, TIMBER, Tones, WINDOW, WOOD, roof, wall};
use crate::{chance, sights::Stuff};
use town::{LOOKS, Roof, Sprite, Wall};

/// How many texels a texture has each way.
pub const TEXELS: usize = 32;

/// Which texture a triangle wears.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    /// Nearly white, for what brings its own colour: a model of the Atlas.
    Grain,
    /// A bay of a wall with a window.
    Window(Wall),
    /// A bay with a door.
    Door(Wall),
    /// The gable under a roof.
    Gable(Wall),
    /// Tiles.
    Roof(Roof),
    /// The dark stone of a lighthouse.
    DarkStone,
    /// The pale stone of town walls and towers.
    Stone,
    /// The glass around a lamp.
    LampGlass,
    /// A side of a fost lamp: white stones behind glass, in dark wood.
    FostLamp,
    /// The light of such a lamp on the wall behind it. Only there while lamps are lit.
    Halo,
    /// What gives light in a model of the Atlas, in the model's own colour.
    Glow,
    /// A quarter of the light around such a thing, from its middle to the right and down.
    HaloQuarter,
    /// Posts and planks.
    Boards,
    /// A fountain's water.
    Basin,
    /// White plaster with a broad blue stripe: a tower of Sanbi Castle.
    Stripes,
    /// The same with a window in it.
    StripesWindow,
    /// The arch of Sanbi Castle's gate. One sees through it.
    GateArch,
    /// One of the gate's red doors.
    RedDoor,
    /// The rail of a balcony.
    Rail,
    /// Forway's black stone.
    BlackStone,
    /// A window in it.
    BlackWindow,
    /// A door in it, between two lanterns.
    BlackDoor,
    /// The stone that shines in every colour, on the embassies' tops.
    Shine,
    /// The colour of one of Forway's four quarters.
    Quarter(u8),
    /// Tolerideme's red brick, with a window in white stone.
    BrickWindow,
    /// A door in white stone, in red brick.
    BrickDoor,
    /// Red brick alone.
    Brick,
    /// A figure of the biggest Sanbi fish caught to date.
    Fish,
    /// The black bark of the Tastyleaf Tree.
    Bark,
    /// Its pale blue leaves, in the light.
    Leaves,
    /// The same leaves from below.
    LeavesBelow,
    /// The red earth of a hive of Sweet Stings, with a hole that drips honey.
    Hive,
    /// Courses of sandstone.
    Sandstone,
    /// The red clay of the Smart Ladies.
    Clay,
    /// Their pale dresses.
    Cloth,
    /// The hat of the one in the middle.
    Hat,
    /// A mill wheel. One sees through it.
    Wheel,
    /// A drop of rain, drawn long by its fall.
    Rain,
    /// A flake of snow.
    Snow,
    /// A window in pale stone.
    StoneWindow,
    /// The brown bark of an old tree.
    OldBark,
    /// Green leaves, in the light.
    GreenLeaves,
    /// The same from below.
    GreenBelow,
    /// The brown rock of Gandew's mountain, in long ribs.
    Crag,
    /// The same under snow.
    ColdCrag,
    /// An elevator behind its lattice door, with a lamp in it.
    LiftDoor,
    /// Stairs that go up into the rock.
    StairsUp,
    /// Stairs that go down into it.
    StairsDown,
    /// A bay of a room's wall with a window, from the inside.
    RoomWindow,
    /// What one sees through a window: the sky by day.
    Outlook,
    /// The same at night.
    OutlookNight,
    /// A bay of a room's wall with nothing in it.
    RoomWall,
    /// The same in white, as in Sanbi.
    WhiteWall,
    /// With a window.
    WhiteWindow,
    /// With a door.
    WhiteDoor,
    /// The same of Forway's halls.
    ForwayWall,
    /// With a window.
    ForwayWindow,
    /// With a door.
    ForwayDoor,
    /// The same of Tolerideme's castle.
    PaperWall,
    /// With a window.
    PaperWindow,
    /// With a door.
    PaperDoor,
    /// A floor of stone tiles.
    Tiles,
    /// A carpet.
    Carpet,
    /// White letters on a blackboard.
    Blackboard,
    /// Papers on a board.
    Quests,
    /// Stairs that go down, seen from above.
    StairsBelow,
    /// A bay with the door, from the inside.
    RoomDoor,
    /// Dark timber: beams, table legs and the tops of counters.
    Beam,
    /// Shelves full of jars, books and loaves.
    Shelf,
    /// A fire in a stone hearth.
    Hearth,
    /// Smooth plaster, nearly white, for a room's own colour.
    Plaster,
    /// Boards of a floor, the same.
    Planks,
    /// Small tiles, the same.
    SmallTiles,
    /// Slabs of stone, the same.
    Slabs,
    /// A flower on every one of the small tiles. One sees through it.
    FlowerPrint,
    /// Fish all over a ceiling. One sees through it.
    FishPrint,
    /// Somebody in the street: which look they have, which foot is in front, and whether one sees their back.
    Person(u8, bool, bool),
    /// A Sweet Sting in the air: does it fly to the left, and are its wings up?
    Sting(bool, bool),
    /// One of the trees that turn in fall, each at its own time ([`TREES`]).
    Tree(u8),
    /// What one of the rare sights is made of.
    Sight(Stuff),
    /// A flat picture.
    Sprite(Sprite),
}

const WALLS: usize = Wall::ALL.len();
const ROOFS: usize = Roof::ALL.len();
const PLAIN: usize = 3 * WALLS + ROOFS;

/// Everybody's.
const PEOPLE: usize = 4 * LOOKS as usize;
const STINGS: usize = 4;
/// How many trees there are that lose their leaves. In summer they are all the same.
pub(crate) const TREES: u8 = 4;

/// How many textures there are.
pub const LAYERS: usize =
    PLAIN + 75 + PEOPLE + STINGS + TREES as usize + Stuff::COUNT + Sprite::ALL.len();

/// A corner has one byte for it.
const _: () = assert!(LAYERS <= 256);

impl Layer {
    /// Its place in [`textures`].
    pub const fn index(self) -> usize {
        match self {
            Layer::Window(w) => w as usize,
            Layer::Door(w) => WALLS + w as usize,
            Layer::Gable(w) => 2 * WALLS + w as usize,
            Layer::Roof(r) => 3 * WALLS + r as usize,
            Layer::DarkStone => PLAIN,
            Layer::Stone => PLAIN + 1,
            Layer::LampGlass => PLAIN + 2,
            Layer::Boards => PLAIN + 3,
            Layer::Basin => PLAIN + 4,
            Layer::Stripes => PLAIN + 5,
            Layer::StripesWindow => PLAIN + 6,
            Layer::GateArch => PLAIN + 7,
            Layer::RedDoor => PLAIN + 8,
            Layer::Rail => PLAIN + 9,
            Layer::BlackStone => PLAIN + 10,
            Layer::BlackWindow => PLAIN + 11,
            Layer::BlackDoor => PLAIN + 12,
            Layer::Shine => PLAIN + 13,
            Layer::Quarter(n) => PLAIN + 14 + (n & 3) as usize,
            Layer::BrickWindow => PLAIN + 18,
            Layer::BrickDoor => PLAIN + 19,
            Layer::Brick => PLAIN + 20,
            Layer::Fish => PLAIN + 21,
            Layer::Bark => PLAIN + 22,
            Layer::Leaves => PLAIN + 23,
            Layer::LeavesBelow => PLAIN + 24,
            Layer::Hive => PLAIN + 25,
            Layer::Sandstone => PLAIN + 26,
            Layer::Clay => PLAIN + 27,
            Layer::Cloth => PLAIN + 28,
            Layer::Hat => PLAIN + 29,
            Layer::Wheel => PLAIN + 30,
            Layer::Rain => PLAIN + 31,
            Layer::Snow => PLAIN + 32,
            Layer::StoneWindow => PLAIN + 33,
            Layer::OldBark => PLAIN + 34,
            Layer::GreenLeaves => PLAIN + 35,
            Layer::GreenBelow => PLAIN + 36,
            Layer::Crag => PLAIN + 37,
            Layer::ColdCrag => PLAIN + 38,
            Layer::LiftDoor => PLAIN + 39,
            Layer::StairsUp => PLAIN + 40,
            Layer::StairsDown => PLAIN + 41,
            Layer::RoomWindow => PLAIN + 42,
            Layer::RoomDoor => PLAIN + 43,
            Layer::Beam => PLAIN + 44,
            Layer::Shelf => PLAIN + 45,
            Layer::Hearth => PLAIN + 46,
            Layer::Outlook => PLAIN + 47,
            Layer::OutlookNight => PLAIN + 48,
            Layer::RoomWall => PLAIN + 49,
            Layer::WhiteWall => PLAIN + 50,
            Layer::WhiteWindow => PLAIN + 51,
            Layer::WhiteDoor => PLAIN + 52,
            Layer::ForwayWall => PLAIN + 53,
            Layer::ForwayWindow => PLAIN + 54,
            Layer::ForwayDoor => PLAIN + 55,
            Layer::PaperWall => PLAIN + 56,
            Layer::PaperWindow => PLAIN + 57,
            Layer::PaperDoor => PLAIN + 58,
            Layer::Tiles => PLAIN + 59,
            Layer::Carpet => PLAIN + 60,
            Layer::Blackboard => PLAIN + 61,
            Layer::Quests => PLAIN + 62,
            Layer::StairsBelow => PLAIN + 63,
            Layer::FostLamp => PLAIN + 64,
            Layer::Halo => PLAIN + 65,
            Layer::Grain => PLAIN + 66,
            Layer::Glow => PLAIN + 67,
            Layer::HaloQuarter => PLAIN + 68,
            Layer::Plaster => PLAIN + 69,
            Layer::Planks => PLAIN + 70,
            Layer::SmallTiles => PLAIN + 71,
            Layer::Slabs => PLAIN + 72,
            Layer::FlowerPrint => PLAIN + 73,
            Layer::FishPrint => PLAIN + 74,
            Layer::Person(look, step, back) => {
                PLAIN + 75 + 4 * (look % LOOKS) as usize + 2 * back as usize + step as usize
            }
            Layer::Sting(left, up) => PLAIN + 75 + PEOPLE + 2 * left as usize + up as usize,
            Layer::Tree(n) => PLAIN + 75 + PEOPLE + STINGS + (n % TREES) as usize,
            Layer::Sight(s) => PLAIN + 75 + PEOPLE + STINGS + TREES as usize + s as usize,
            Layer::Sprite(s) => {
                PLAIN + 75 + PEOPLE + STINGS + TREES as usize + Stuff::COUNT + s as usize
            }
        }
    }
}

/// See-through, painted, painted with something that shines at night, and with something that shines in the rain.
const CLEAR: u8 = 0;
const SOLID: u8 = 255;
const SHINES: u8 = 200;
/// How a texture says that a texel shines at night in its own colour.
pub const GLOWS: u8 = 215;
/// How a texture says that a texel shines at night in its own colour, and that there is nothing by day.
pub const HALO: u8 = 140;
/// How a texture says that a texel shines in the rain.
pub const RAINLIT: u8 = 230;

/// Light around something, with fewer dots the farther out: 0 is its middle, and 1 where it ends.
fn halo(p: &mut Page<'_>, far: impl Fn(f32, f32) -> f32) {
    for (x, y) in (0..32).flat_map(|y| (0..32).map(move |x| (x, y))) {
        let far = far(x as f32, y as f32);
        if (chance(x, y + 90) & 255) as f32 / 255.0 < 1.2 - 1.2 * far {
            let c = [0xe6ece6, 0xbccabf, 0x93aa99, 0x6f8c78][(far * 4.0).min(3.0) as usize];
            p.block_of(x, y, x, y, c, HALO);
        }
    }
}

pub(crate) struct Page<'a>(&'a mut [u8]);

impl Page<'_> {
    fn dot(&mut self, x: i32, y: i32, c: u32, a: u8) {
        if (0..TEXELS as i32).contains(&x) && (0..TEXELS as i32).contains(&y) {
            let i = (y as usize * TEXELS + x as usize) * 4;
            self.0[i..i + 4].copy_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, c as u8, a]);
        }
    }

    pub fn block(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: u32) {
        self.block_of(x0, y0, x1, y1, c, SOLID);
    }

    pub fn block_of(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: u32, a: u8) {
        for y in y0..=y1 {
            for x in x0..=x1 {
                self.dot(x, y, c, a);
            }
        }
    }

    pub fn each(&mut self, paint: impl Fn(i32, i32) -> Option<u32>) {
        for y in 0..TEXELS as i32 {
            for x in 0..TEXELS as i32 {
                if let Some(c) = paint(x, y) {
                    self.dot(x, y, c, SOLID);
                }
            }
        }
    }
}

/// Every texture, one after the other, four bytes a texel: red, green, blue, and how it is painted. The last one is 0
/// for see-through, 255 for paint, 200 for paint that shines white at night, 140 for what is only there then, 215 for paint that shines then in its own
/// colour, and 230 for paint that shines in the rain.
pub fn textures() -> Vec<u8> {
    let page = TEXELS * TEXELS * 4;
    let mut all = vec![CLEAR; LAYERS * page];
    let mut on = |layer: Layer, draw: &dyn Fn(&mut Page<'_>)| {
        let at = layer.index() * page;
        draw(&mut Page(&mut all[at..at + page]));
    };
    stone_house(&mut on);
    crate::told::textures(&mut on);
    for w in Wall::ALL.into_iter().filter(|w| *w != Wall::Village) {
        on(Layer::Window(w), &|p| {
            plaster(p, wall(w));
            frame(p);
            p.block(9, 9, 22, 21, TIMBER);
            p.block_of(10, 10, 21, 20, WINDOW, SHINES);
            p.block(15, 10, 16, 20, TIMBER);
            p.block(10, 15, 21, 15, TIMBER);
        });
        on(Layer::Door(w), &|p| {
            plaster(p, wall(w));
            frame(p);
            p.block(9, 7, 22, 31, DARK);
            p.block(10, 8, 21, 31, WOOD);
            p.block(13, 8, 13, 31, TIMBER);
            p.block(18, 8, 18, 31, TIMBER);
            p.block(19, 20, 20, 21, BRASS);
        });
        on(Layer::Gable(w), &|p| {
            plaster(p, wall(w));
            p.block(15, 0, 16, 31, TIMBER);
            p.block(0, 30, 31, 31, TIMBER);
        });
    }
    for r in Roof::ALL {
        let [base, dark, light] = roof(r);
        on(Layer::Roof(r), &|p| {
            p.each(|x, y| {
                let course = y >> 2;
                Some(if y % 4 == 3 || (x + course * 5) % 10 == 0 {
                    dark
                } else if (x / 2 + y / 2) % 7 == 0 {
                    light
                } else {
                    base
                })
            });
        });
    }
    // One dot in five is a little darker, so that a plain colour looks as painted as everything around it.
    on(Layer::Grain, &|p| {
        p.each(|x, y| {
            Some(match chance(x, y) % 16 {
                0 | 1 => 0xe4e4e4,
                2 => 0xd6d6d6,
                _ => 0xffffff,
            })
        });
    });
    // White, so that a paint makes it any colour. By day it is as plain as the rest, and at night it shines.
    on(Layer::Glow, &|p| p.block_of(0, 0, 31, 31, 0xffffff, GLOWS));
    on(Layer::DarkStone, &|p| {
        stones(p, 0x262b44, 0x181425, 0x3a4466)
    });
    on(Layer::Stone, &|p| stones(p, 0xc0cbdc, 0x8b9bb4, 0xd2dfeb));
    on(Layer::LampGlass, &|p| {
        p.block_of(0, 0, 31, 31, LAMPLIGHT, SHINES);
        for x in [0, 1, 15, 16] {
            p.block(x, 0, x, 31, DARK);
        }
    });
    on(Layer::FostLamp, &|p| {
        p.block_of(0, 0, 31, 31, 0xe3ebee, SHINES);
        // By day one sees the stones at the bottom of the glass.
        p.block_of(5, 20, 26, 27, 0xffffff, SHINES);
        for (y0, y1) in [(0, 4), (27, 31)] {
            p.block(0, y0, 31, y1, 0x4a201c);
            p.block(0, y0, 31, y0, 0x6b322b);
        }
        for x in [9, 19] {
            p.block(x, 4, x + 3, 27, 0x4a201c);
        }
    });
    on(Layer::Halo, &|p| {
        halo(p, |x, y| (x - 15.5).hypot(y - 15.5) / 16.0);
    });
    on(Layer::HaloQuarter, &|p| halo(p, |x, y| x.hypot(y) / 32.0));
    on(Layer::Boards, &|p| {
        p.each(|x, _| Some(if x % 8 == 7 { TIMBER } else { WOOD }));
    });
    on(Layer::Basin, &|p| {
        p.each(|x, y| {
            Some(if (x * 3 + y * 5) % 13 == 0 {
                0xffffff
            } else {
                0x2ce8f5
            })
        });
    });
    let stripes = |p: &mut Page<'_>| {
        p.block(0, 0, 31, 31, 0xf3f1e6);
        p.block(16, 0, 31, 31, 0x4f86c6);
        p.block(16, 0, 16, 31, 0x3f70a3);
        for y in [10, 21] {
            p.block(2, y, 13, y, 0xdcd8ca);
        }
    };
    on(Layer::Stripes, &stripes);
    on(Layer::StripesWindow, &|p| {
        stripes(p);
        p.block(3, 9, 12, 23, 0xc9d3d8);
        p.block_of(4, 10, 11, 22, WINDOW, SHINES);
        p.block(7, 10, 8, 22, 0xc9d3d8);
    });
    on(Layer::GateArch, &|p| {
        stones(p, 0xc2bcab, 0x8e8878, 0xd2ccbc);
        for y in 0..32 {
            let half = if y >= 14 {
                13.0
            } else {
                (169.0 - ((14 - y) * (14 - y)) as f32).max(0.0).sqrt()
            };
            let half = half as i32;
            if half > 0 {
                p.block(15 - half, y, 16 + half, y, 0x8e8878);
                p.block_of(16 - half, y, 15 + half, y, 0, CLEAR);
            }
        }
    });
    on(Layer::RedDoor, &|p| {
        p.block(0, 0, 31, 31, 0xb0303c);
        for x in [0, 8, 16, 24, 31] {
            p.block(x, 0, x, 31, 0x7a1f2c);
        }
        for y in [4, 26] {
            p.block(0, y, 31, y + 1, 0x5a1420);
        }
        p.block(26, 15, 28, 18, 0xffd166);
    });
    on(Layer::Rail, &|p| {
        p.block(0, 0, 31, 4, 0xe4e8e4);
        p.block(0, 26, 31, 31, 0xc9d3d8);
        for x in [1, 9, 17, 25] {
            p.block(x, 5, x + 2, 25, 0xa9b6bd);
        }
    });
    black(&mut on);
    crate::sights::paint(&mut on);
    crate::animals::paint(&mut on);
    crate::bruntos::paint(&mut on);
    crate::mountain::paint(&mut on);
    crate::roundies::paint(&mut on);
    crate::monuments::paint(&mut on);
    crate::saynas::paint(&mut on);
    crate::bentis::paint(&mut on);
    crate::end_lake::paint(&mut on);
    crate::arena::paint(&mut on);
    crate::baths::paint(&mut on);
    crate::works::paint(&mut on);
    crate::schools::paint(&mut on);
    crate::harbour::paint(&mut on);
    crate::trades::paint(&mut on);
    crate::farms::paint(&mut on);
    crate::taverns::paint(&mut on);
    brick(&mut on);
    on(Layer::Fish, &|p| {
        p.each(|x, y| {
            // It leaps: the head is up and to the right, the tail below.
            let (u, v) = ((x + 31 - y) as f32 - 31.0, (x - 31 + y) as f32);
            let body = (u - 4.0).powi(2) / 380.0 + v * v / 90.0 < 1.0;
            let tail = (-26.0..-12.0).contains(&u) && v.abs() < -(u + 12.0) * 0.9 + 1.0;
            (body || tail).then_some(if (x, y) == (22, 8) {
                DARK
            } else if v > 3.0 {
                0xdfe9f2
            } else if (x + y * 2) % 5 == 0 {
                0x4fc1ee
            } else {
                0x0099db
            })
        });
    });
    tastyleaf(&mut on);
    landmarks(&mut on);
    for look in 0..LOOKS {
        for step in [false, true] {
            for back in [false, true] {
                on(Layer::Person(look, step, back), &|p| {
                    person(p, look, step, back);
                });
            }
        }
    }
    for (left, up) in [(false, false), (false, true), (true, false), (true, true)] {
        on(Layer::Sting(left, up), &|p| sting(p, left, up));
    }
    for n in 0..TREES {
        on(Layer::Tree(n), &|p| sprite(p, Sprite::RoundTree));
    }
    for s in Sprite::ALL {
        on(Layer::Sprite(s), &|p| sprite(p, s));
    }
    all
}

pub(crate) type Draw<'a> = dyn FnMut(Layer, &dyn Fn(&mut Page<'_>)) + 'a;

/// The Tastyleaf Tree, in the colours the Atlas draws it with (`sprites.ts`).
fn tastyleaf(on: &mut Draw<'_>) {
    on(Layer::Bark, &|p| {
        p.each(|x, y| {
            // Ridges that run up the trunk, and wander a little.
            let ridge = (x + ((y as f32 * 0.39).sin() * 1.5) as i32).rem_euclid(8);
            Some(match ridge {
                0 => 0x181425,
                1 | 2 => 0x3a4466,
                5 if (x * 3 + y) % 7 < 3 => 0x181425,
                _ => 0x262b44,
            })
        });
    });
    let leaves = |p: &mut Page<'_>, [mid, light, dark]: [u32; 3]| {
        p.each(|x, y| {
            let n = (x / 2 * 7 + y / 2 * 13 + (x / 2 * y / 2) % 5) % 11;
            Some(match n {
                0..=2 => light,
                3 | 4 => dark,
                _ => mid,
            })
        });
    };
    // The Tastyleaf Tree lights up when it rains (the World Lore).
    let in_rain = |p: &mut Page<'_>| {
        for t in p.0.as_chunks_mut::<4>().0 {
            t[3] = RAINLIT;
        }
    };
    on(Layer::Rain, &|p| p.block(0, 0, 31, 31, 0xc4d2ea));
    on(Layer::Snow, &|p| {
        p.block(6, 0, 25, 31, 0xffffff);
        p.block(0, 6, 31, 25, 0xffffff);
    });
    on(Layer::Leaves, &|p| {
        leaves(p, [0x8fdcf2, 0xd8fbff, 0x5cb8dc]);
        in_rain(p);
    });
    on(Layer::GreenLeaves, &|p| {
        leaves(p, [0x3e8948, 0x63c74d, 0x265c42]);
    });
    on(Layer::GreenBelow, &|p| {
        leaves(p, [0x265c42, 0x327a4c, 0x1c4632]);
    });
    let ribs = |p: &mut Page<'_>, [mid, light, dark, line]: [u32; 4]| {
        p.each(|x, y| {
            let lean = x + ((y as f32 * 0.196).sin() * 2.0) as i32;
            Some(match lean.rem_euclid(16) {
                0 | 1 => line,
                2..=4 => dark,
                8..=10 if (y / 3 + x / 4) % 5 != 0 => light,
                _ if (x * 5 + y * 3) % 37 == 0 => dark,
                _ => mid,
            })
        });
    };
    on(Layer::Crag, &|p| {
        ribs(p, [0x9a7343, 0xb0864f, 0x8a6238, 0x75522e])
    });
    on(Layer::ColdCrag, &|p| {
        ribs(p, [0xdfe8f2, 0xffffff, 0xb8c8da, 0x8f9cb4])
    });
    on(Layer::LiftDoor, &|p| {
        // The cage: boards behind, a lamp above, and a brass lattice that closes in the middle.
        p.block(0, 0, 31, 31, 0x3a2a22);
        p.block(3, 3, 28, 31, 0x8a6238);
        for x in [8, 13, 18, 23] {
            p.block(x, 3, x, 31, 0x75522e);
        }
        p.block(3, 26, 28, 31, 0x5c4028);
        p.block_of(12, 4, 19, 6, 0xffffff, SHINES);
        p.each(|x, y| {
            let bar = (x + y).rem_euclid(8) == 0 || (x - y).rem_euclid(8) == 0;
            ((3..=28).contains(&x) && y > 7 && bar).then_some(0xc9973a)
        });
        p.block(15, 7, 16, 31, 0xe8b84c);
    });
    on(Layer::StairsUp, &|p| {
        // Every step up is a little farther away: narrower, and nearer to the lamp at the top.
        p.block(0, 0, 31, 31, 0x2a2024);
        const TREADS: [i32; 9] = [31, 27, 23, 19, 16, 13, 10, 8, 6];
        for (n, s) in TREADS.windows(2).enumerate() {
            let n = n as i32;
            p.block(1 + n, s[1] + 1, 30 - n, s[0], 0x8b8172);
            p.block(1 + n, s[1] + 1, 30 - n, s[1] + 1, 0xd2ccbc);
        }
        p.block_of(13, 1, 18, 4, 0xffffff, SHINES);
    });
    on(Layer::StairsDown, &|p| {
        // One sees the first steps from above and then the dark, under a slanting roof with a lamp.
        p.block(0, 0, 31, 31, 0x181425);
        for n in 0..5 {
            p.block(1 + n, 31 - n * 3, 30 - n, 31 - n * 3, 0xd2ccbc);
            let shade = [0x9a9080, 0x7a7266, 0x5c564e, 0x403c3a][(n as usize).min(3)];
            p.block(1 + n, 29 - n * 3, 30 - n, 30 - n * 3, shade);
        }
        for n in 0..6 {
            p.block(n * 2, n, 31 - n * 2, n, 0x5c4028);
        }
        p.block_of(3, 9, 5, 12, 0xffffff, SHINES);
        p.block_of(26, 9, 28, 12, 0xffffff, SHINES);
    });
    rooms(on);
    on(Layer::OldBark, &|p| {
        p.each(|x, y| {
            let ridge = (x + ((y as f32 * 0.39).sin() * 1.5) as i32).rem_euclid(8);
            Some(match ridge {
                0 => 0x3f2832,
                1 | 2 => 0xb86f50,
                5 if (x * 3 + y) % 7 < 3 => 0x3f2832,
                _ => 0x733e39,
            })
        });
    });
    on(Layer::StoneWindow, &|p| {
        stones(p, 0xc0cbdc, 0x8b9bb4, 0xd2dfeb);
        p.block(11, 8, 20, 24, 0x8b9bb4);
        p.block_of(13, 10, 18, 23, WINDOW, SHINES);
        p.block(13, 16, 18, 16, 0x8b9bb4);
    });
    on(Layer::LeavesBelow, &|p| {
        leaves(p, [0x3a8fb7, 0x5cb8dc, 0x2f7596]);
        in_rain(p);
    });
}

/// Somebody walking, in the coats, hair and skin of the Atlas's `creatures.ts`.
fn person(p: &mut Page<'_>, look: u8, step: bool, back: bool) {
    const COATS: [u32; 6] = [0xb8443c, 0x3d6f8f, 0x4f8a4a, 0xc9973a, 0x7a559b, 0xe8e0cf];
    const HAIR: [u32; 6] = [0x2a1d16, 0x6b4423, 0xc08a3e, 0x1d1d26, 0x8e8e96, 0x7c3422];
    const SKIN: [u32; 6] = [0xe0ac7e, 0x9a6440, 0xf0c8a0, 0x6e4630, 0xc98d5c, 0xe0ac7e];
    const LEGS: u32 = 0x2e2a38;
    let n = usize::from(look) % 6;
    let (coat, hair, skin) = (COATS[n], HAIR[n], SKIN[n]);
    let shade = (coat >> 1) & 0x7f7f7f;
    // The head, with hair over it and down one side.
    p.block(13, 1, 18, 8, skin);
    p.block(12, 0, 19, 3, hair);
    p.block(12, 4, 13, 6, hair);
    if back {
        p.block(12, 0, 19, 6, hair);
    } else {
        p.block(16, 5, 16, 5, DARK);
        p.block(18, 5, 18, 5, DARK);
    }
    // The coat, its belt, and the arms, which swing against the legs.
    p.block(11, 9, 20, 21, coat);
    p.block(11, 16, 20, 16, shade);
    let (left, right) = if step { (16, 19) } else { (19, 16) };
    p.block(9, 10, 10, left, coat);
    p.block(9, left + 1, 10, left + 2, skin);
    p.block(21, 10, 22, right, coat);
    p.block(21, right + 1, 22, right + 2, skin);
    let (left, right) = if step { (31, 28) } else { (28, 31) };
    p.block(12, 22, 14, left, LEGS);
    p.block(17, 22, 19, right, LEGS);
}

/// Smaller landmarks, in the colours of the Atlas's `landmarks.ts` and `sprites.ts`.
fn landmarks(on: &mut Draw<'_>) {
    on(Layer::Hive, &|p| {
        p.each(|x, y| {
            Some(match (x * 5 + y * 3) % 17 {
                0..=2 => 0xe08a50,
                3 | 4 => 0x8a4224,
                5 => 0xa8532e,
                _ => 0xc4683a,
            })
        });
        p.block(13, 8, 18, 15, DARK);
        p.block(14, 16, 16, 21, 0xfee761);
        p.block(15, 22, 15, 26, 0xf7a622);
    });
    on(Layer::Sandstone, &|p| {
        stones(p, 0xe4c078, 0xc79a6b, 0xf6d79a)
    });
    on(Layer::Clay, &|p| {
        p.each(|x, y| Some([0xc9623f, 0xe58a62][usize::from((x + y * 3) % 13 == 0)]));
    });
    on(Layer::Cloth, &|p| {
        p.each(|x, _| Some([0xf7dfe2, 0xd9a9b4][usize::from(x % 8 == 0)]));
    });
    on(Layer::Hat, &|p| {
        p.each(|_, y| Some([0xe85f86, 0xff9ab4, 0xf6757a][(y / 6 % 3) as usize]));
    });
    on(Layer::Wheel, &|p| {
        p.each(|x, y| {
            let (u, v) = (x as f32 - 15.5, y as f32 - 15.5);
            let far = u.hypot(v);
            let turn = v.atan2(u) / std::f32::consts::TAU * 8.0;
            let spoke = (turn - turn.round()).abs() * far < 1.1;
            let rim = (12.0..14.0).contains(&far) || far < 3.0;
            let paddle = (14.0..15.8).contains(&far) && spoke;
            (rim || paddle || (spoke && far < 12.0)).then_some(if rim { WOOD } else { TIMBER })
        });
    });
}

/// Forway's stone, in the colours of the Atlas's `embassy.ts`.
fn black(on: &mut Draw<'_>) {
    let stone = |p: &mut Page<'_>| stones(p, 0x262b44, 0x181425, 0x3a4466);
    on(Layer::BlackStone, &stone);
    on(Layer::BlackWindow, &|p| {
        stone(p);
        p.block(10, 7, 21, 24, 0x5a6988);
        p.block_of(12, 9, 19, 22, WINDOW, SHINES);
        p.block(12, 15, 19, 15, 0x5a6988);
    });
    on(Layer::BlackDoor, &|p| {
        stone(p);
        for y in 3..32 {
            let half = if y >= 14 {
                11.0
            } else {
                (121.0 - ((14 - y) * (14 - y)) as f32).max(0.0).sqrt()
            };
            let half = half as i32;
            p.block(15 - half, y, 16 + half, y, 0x5a6988);
            p.block(17 - half, y, 14 + half, y, 0x181425);
        }
        p.block(15, 8, 16, 31, 0x3a4466);
        for x in [1, 28] {
            p.block(x, 13, x + 2, 18, 0x733e39);
            p.block_of(x, 14, x + 2, 17, 0xffffff, SHINES);
        }
    });
    on(Layer::Shine, &|p| {
        const SHINE: [u32; 8] = [
            0xffd0f4, 0xf59be0, 0xb98cf0, 0x7fb4f5, 0x6fe0d8, 0x9bee9a, 0xf4ec86, 0xf7b27a,
        ];
        p.each(|x, y| {
            let wave =
                (x as f32 * 0.4 + (y as f32 * 0.39).sin() * 2.0 + y as f32 * 0.2 + 2.0) as usize;
            Some(SHINE[wave % 8])
        });
    });
    for (n, c) in [0xf2a65e, 0x63c74d, 0x0099db, 0xe43b44]
        .into_iter()
        .enumerate()
    {
        on(Layer::Quarter(n as u8), &|p| {
            p.block(0, 0, 31, 31, c);
            p.block(0, 0, 31, 2, 0xffffff);
            p.block(0, 29, 31, 31, DARK);
        });
    }
}

/// What one sees inside a house.
fn rooms(on: &mut Draw<'_>) {
    const TIMBER_DARK: u32 = 0x733e39;
    /// Plaster between timbers, over boards as high as a table: what is above, its specks, the boards and their gaps.
    type Colours = [u32; 4];
    const CREAM: Colours = [0xead4aa, 0xdcc08e, 0xb86f50, 0x8f4f3c];
    const WHITE: Colours = [0xf4f1e8, 0xdfe0e4, 0xc0cbdc, 0x8b9bb4];
    let wall = |p: &mut Page<'_>, [plain, speck, boards, gaps]: Colours| {
        p.each(|x, y| {
            Some(if (x * 7 + y * 11) % 37 == 0 {
                speck
            } else {
                plain
            })
        });
        p.block(0, 0, 31, 2, TIMBER_DARK);
        p.block(0, 0, 1, 31, TIMBER_DARK);
        p.block(2, 21, 31, 31, boards);
        p.block(2, 21, 31, 21, TIMBER_DARK);
        for x in [8, 14, 20, 26] {
            p.block(x, 22, x, 31, gaps);
        }
    };
    // Four panes one looks through, in their frame.
    let window = |p: &mut Page<'_>, frame: u32, sill: u32| {
        p.block(9, 6, 24, 17, frame);
        for (x, y) in [(10, 7), (18, 7), (10, 13), (18, 13)] {
            p.block_of(x, y, x + 5, y + 3, 0, CLEAR);
        }
        p.block(8, 18, 25, 18, sill);
    };
    let door = |p: &mut Page<'_>| {
        p.block(9, 8, 23, 31, 0x3f2832);
        p.block(10, 9, 22, 31, 0xb86f50);
        for x in [13, 16, 19] {
            p.block(x, 9, x, 31, 0x8f4f3c);
        }
        p.block(10, 13, 22, 13, TIMBER_DARK);
        p.block(10, 26, 22, 26, TIMBER_DARK);
        p.block(20, 20, 21, 21, 0xfeae34);
    };
    for (plain, open, shut, colours) in [
        (Layer::RoomWall, Layer::RoomWindow, Layer::RoomDoor, CREAM),
        (
            Layer::WhiteWall,
            Layer::WhiteWindow,
            Layer::WhiteDoor,
            WHITE,
        ),
    ] {
        on(plain, &|p| wall(p, colours));
        on(open, &|p| {
            wall(p, colours);
            window(p, TIMBER_DARK, 0x8f4f3c);
        });
        on(shut, &|p| {
            wall(p, colours);
            door(p);
        });
    }
    // The night has the green of the moon, as outside.
    for (layer, sky, gleam) in [
        (Layer::Outlook, 0x8bd0ee, 0xffffff),
        (Layer::OutlookNight, 0x17382f, 0x3f7f62),
    ] {
        on(layer, &|p| {
            p.block(0, 0, 31, 31, sky);
            for (x, y) in [(10, 7), (18, 7), (10, 13), (18, 13)] {
                p.block(x, y, x + 2, y, gleam);
            }
        });
    }
    // The dark blue halls of the Atlas's embassy, with its orange lamps and its windows of many colours.
    let hall = |p: &mut Page<'_>| {
        p.each(|x, y| {
            Some(match (x % 8, y) {
                (_, 0..=2) => 0x262b44,
                (_, 28..) => 0x4a3b3a,
                (0, _) => 0x2b3150,
                (1, _) => 0x46507a,
                _ => 0x3a4466,
            })
        });
    };
    on(Layer::ForwayWall, &|p| {
        hall(p);
        p.block(14, 8, 17, 11, 0xb86f50);
        p.block_of(15, 9, 16, 10, 0xffffff, SHINES);
    });
    on(Layer::ForwayWindow, &|p| {
        hall(p);
        const GLASS: [u32; 6] = [0xf6a5c0, 0xfee761, 0x9be28d, 0x8bd0ee, 0xb49be8, 0xf77622];
        p.each(|x, y| {
            let (u, v) = ((x as f32 - 15.5) / 5.5, (y as f32 - 13.5) / 8.5);
            let far = u.hypot(v);
            if far < 0.82 {
                Some(GLASS[((x + y * 2) / 5 % 6) as usize])
            } else if far < 1.0 {
                Some(0x262b44)
            } else {
                None
            }
        });
    });
    on(Layer::ForwayDoor, &|p| {
        hall(p);
        p.block(6, 6, 25, 31, 0x181425);
        p.block(7, 7, 24, 31, 0x5a6988);
        p.block(15, 7, 16, 31, 0x181425);
        for y in [12, 20] {
            p.block(7, y, 24, y, 0x3a4466);
        }
        p.block(13, 20, 14, 22, 0xfeae34);
        p.block(17, 20, 18, 22, 0xfeae34);
    });
    // Tolerideme likes its rooms in colour.
    let paper = |p: &mut Page<'_>| {
        p.each(|x, _| Some([0xfee0a0, 0xf6c46a][usize::from(x % 8 < 4)]));
        p.block(0, 0, 31, 1, 0xa33b2e);
        p.block(0, 24, 31, 31, 0xa33b2e);
        p.block(0, 24, 31, 24, 0xf2e6da);
        for (x, y) in [
            (5, 27),
            (15, 27),
            (25, 27),
            (0, 30),
            (10, 30),
            (20, 30),
            (30, 30),
        ] {
            p.block(x, y, x + 1, y, 0x7a2a22);
        }
    };
    on(Layer::PaperWall, &paper);
    on(Layer::PaperWindow, &|p| {
        paper(p);
        window(p, 0xf2e6da, 0xf2e6da);
    });
    on(Layer::PaperDoor, &|p| {
        paper(p);
        door(p);
    });
    on(Layer::Tiles, &|p| {
        p.each(|x, y| {
            let (column, row) = (x / 8, y / 8);
            Some(if x % 8 == 7 || y % 8 == 7 {
                0xb7b3a2
            } else if (column * 3 + row * 5) % 4 == 0 {
                0xd2ceba
            } else {
                0xdedac8
            })
        });
    });
    on(Layer::Carpet, &|p| {
        p.block(0, 0, 31, 31, 0xf2d9a0);
        p.block(1, 1, 30, 30, 0xa33b4a);
        p.block(3, 3, 28, 28, 0xf2d9a0);
        p.block(4, 4, 27, 27, 0xc05561);
        for (x, y) in [(10, 10), (20, 10), (10, 20), (20, 20), (15, 15)] {
            p.block(x, y, x + 1, y + 1, 0xf2d9a0);
        }
    });
    on(Layer::Blackboard, &|p| {
        p.block(0, 0, 31, 31, 0x733e39);
        p.block(1, 2, 30, 29, 0x181425);
        for (row, y) in (5..28).step_by(3).enumerate() {
            let mut x = 3;
            for word in 0..6 {
                let long = 2 + (row as i32 * 5 + word * 3) % 4;
                if x + long > 28 {
                    break;
                }
                p.block(x, y, x + long, y, 0xf4f1e8);
                x += long + 2;
            }
        }
    });
    on(Layer::Quests, &|p| {
        p.block(0, 0, 31, 31, 0x733e39);
        p.block(1, 2, 30, 29, 0xe0a35c);
        const PAPERS: [u32; 4] = [0xf4f1e8, 0xf6757a, 0xf4f1e8, 0xfee761];
        for k in 0..12 {
            let (x, y) = (3 + k % 4 * 7, 4 + k / 4 * 9 + k % 3);
            p.block(x, y, x + 4, y + 5, PAPERS[(k * 5 % 4) as usize]);
            p.block(x + 1, y + 2, x + 3, y + 2, 0x8b9bb4);
            p.block(x + 2, y, x + 2, y, 0xe43b44);
        }
    });
    on(Layer::StairsBelow, &|p| {
        const DEEPER: [u32; 8] = [
            0xc0b9a6, 0xa39d8d, 0x868176, 0x6b675f, 0x514e49, 0x3a3836, 0x262526, 0x181425,
        ];
        p.each(|_, y| {
            let step = DEEPER[(y / 4).clamp(0, 7) as usize];
            Some(if y % 4 == 3 { 0x181425 } else { step })
        });
    });
    on(Layer::Beam, &|p| {
        p.each(|x, y| {
            Some(if (x + y * 3) % 11 == 0 {
                0x5a2f30
            } else {
                0x733e39
            })
        });
    });
    on(Layer::Shelf, &|p| {
        const GOODS: [u32; 7] = [
            0xe43b44, 0xfeae34, 0x63c74d, 0x0099db, 0xead4aa, 0xb55088, 0xc0cbdc,
        ];
        p.block(0, 0, 31, 31, 0x3f2832);
        for (row, foot) in [7, 15, 23, 31].into_iter().enumerate() {
            p.block(0, foot, 31, foot, 0xb86f50);
            for k in 0..6 {
                let n = row as i32 * 5 + k * 3;
                let (x, high) = (1 + k * 5 + n % 2, 3 + n % 4);
                p.block(
                    x,
                    foot - high,
                    x + 2 + n % 2,
                    foot - 1,
                    GOODS[(n % 7) as usize],
                );
            }
        }
        p.block(0, 0, 0, 31, 0x733e39);
        p.block(31, 0, 31, 31, 0x733e39);
    });
    on(Layer::Hearth, &|p| {
        stones(p, 0xc0cbdc, 0x8b9bb4, 0xd2dfeb);
        p.block(5, 8, 26, 31, 0x181425);
        p.block(3, 6, 28, 7, 0x5a6988);
        p.block(8, 28, 23, 30, 0x733e39);
        for (x, high, c) in [
            (8, 7, 0xe43b44),
            (11, 12, 0xf77622),
            (15, 15, 0xf77622),
            (19, 10, 0xf77622),
            (22, 6, 0xe43b44),
            (12, 7, 0xfee761),
            (16, 10, 0xfee761),
            (19, 5, 0xfee761),
        ] {
            p.block_of(x, 28 - high, x + 2, 27, c, GLOWS);
        }
    });
}

/// The houses in the villages around Sanbi, after Vol 2, picture 2_3, by Mitsukiven and Feiourm: pale stone without
/// beams, a window in a brown frame, a blue door under a stone lintel, and a window of triangles in the gable.
fn stone_house(on: &mut Draw<'_>) {
    const FRAME: u32 = 0x5e2f28;
    const PANE: u32 = 0x5f93bd;
    let wall_of = |p: &mut Page<'_>| {
        let [base, spot, light] = wall(Wall::Village);
        p.block(0, 0, 31, 31, base);
        for (x, y, long, c) in [
            (2, 3, 5, spot),
            (21, 6, 4, light),
            (25, 16, 5, spot),
            (1, 20, 4, light),
            (4, 27, 6, spot),
            (19, 28, 5, spot),
            (14, 1, 4, light),
        ] {
            p.block(x, y, x + long, y + 1, c);
        }
    };
    on(Layer::Window(Wall::Village), &|p| {
        wall_of(p);
        p.block(8, 9, 23, 22, FRAME);
        p.block_of(9, 10, 22, 21, PANE, SHINES);
        p.block(15, 9, 16, 22, FRAME);
        p.block(8, 15, 23, 16, FRAME);
    });
    on(Layer::Door(Wall::Village), &|p| {
        wall_of(p);
        p.block(6, 4, 25, 7, 0x9d9aa3);
        p.block(7, 5, 24, 6, 0xc9c6cb);
        p.block(9, 8, 22, 31, 0x4f86c6);
        for x in [12, 17] {
            p.block(x, 8, x, 31, 0x4377b3);
        }
        p.block(10, 19, 10, 22, 0x2b3a55);
    });
    on(Layer::Gable(Wall::Village), &|p| {
        wall_of(p);
        // The gable is a triangle: its texture is as wide as the house at the bottom, and a point at the top.
        // A dot of it is more than twice as wide as it is high.
        for y in 8..=25i32 {
            let half = (y - 6) / 4;
            for x in 15 - half..=16 + half {
                let edge = x == 15 - half || x == 16 + half;
                if edge || y == 25 || y == 17 || (y > 17 && (x == 15 || x == 16) && y < 20) {
                    p.block(x, y, x, y, 0x8a5a34);
                } else {
                    p.block_of(x, y, x, y, PANE, SHINES);
                }
            }
        }
    });
}

/// Tolerideme's brick, in the colours of the Atlas's `landmarks.ts`.
fn brick(on: &mut Draw<'_>) {
    const WHITE: u32 = 0xf2e6da;
    let wall = |p: &mut Page<'_>| {
        p.each(|x, y| {
            let row = y >> 2;
            let along = x + if row & 1 == 1 { 4 } else { 0 };
            Some(if y % 4 == 3 || along % 8 == 7 {
                0x6e2a20
            } else if (along >> 3) * 5 % 7 == row % 7 {
                0xbb5a3e
            } else {
                0x9a3f2a
            })
        });
        p.block(0, 28, 31, 30, WHITE);
        p.block(0, 31, 31, 31, 0xc4b0a4);
    };
    on(Layer::Brick, &wall);
    on(Layer::BrickWindow, &|p| {
        wall(p);
        p.block(8, 4, 23, 24, WHITE);
        p.block_of(11, 7, 20, 21, WINDOW, SHINES);
        p.block(15, 7, 16, 21, WHITE);
        p.block(11, 13, 20, 13, WHITE);
    });
    on(Layer::BrickDoor, &|p| {
        wall(p);
        p.block(5, 2, 26, 31, WHITE);
        p.block(8, 6, 23, 31, TIMBER);
        p.block(15, 6, 16, 31, DARK);
        p.block(13, 18, 13, 20, 0xffd166);
        p.block(18, 18, 18, 20, 0xffd166);
    });
}

fn plaster(p: &mut Page<'_>, [base, spot, _]: Tones) {
    p.block(0, 0, 31, 31, base);
    for i in 0..44 {
        let (x, y) = ((i * 53 + i * i) % 32, (i * 37) % 32);
        p.block(x, y, x + 1, y, spot);
    }
}

/// Beams above and at the sides of a bay, and its stone foot.
fn frame(p: &mut Page<'_>) {
    p.block(0, 0, 31, 1, TIMBER);
    p.block(0, 0, 0, 31, TIMBER);
    p.block(31, 0, 31, 31, TIMBER);
    p.block(0, 30, 31, 31, 0x8b9bb4);
}

pub(crate) fn stones(p: &mut Page<'_>, base: u32, joint: u32, light: u32) {
    p.each(|x, y| {
        let row = y >> 3;
        let along = x + if row & 1 == 1 { 8 } else { 0 };
        Some(if y % 8 == 7 || along % 16 == 15 {
            joint
        } else if y % 8 == 0 && (along >> 4) % 2 == 0 {
            light
        } else {
            base
        })
    });
}

fn sprite(p: &mut Page<'_>, s: Sprite) {
    match s {
        Sprite::RoundTree => crown(p, 0x4c9a45, 0x3e8948, 0xa8e06a, DARK),
        Sprite::Redtree => crown(p, 0xb0288a, 0x7a1f3d, 0xe85fd0, DARK),
        Sprite::Pine => pine(p, 0x327a4c, 0x265c42, 0x3e8948),
        Sprite::SnowPine => pine(p, 0xd2dfeb, 0x3a6a5a, 0xffffff),
        Sprite::Palm => {
            for y in 8..32 {
                let x = 15 + (31 - y) / 9;
                p.block(x, y, x + 1, y, if y % 3 == 0 { TIMBER } else { WOOD });
            }
            for (dx, dy) in [(-1, 0), (1, 0), (-1, 1), (1, 1), (0, -1)] {
                for n in 0..13 {
                    let (x, y) = (18 + dx * n, 7 + dy * n / 2 + n * n / 22);
                    p.block(
                        x,
                        y,
                        x + 1,
                        y + 1,
                        if n % 3 == 0 { 0x3e8948 } else { 0x63a04d },
                    );
                }
            }
        }
        Sprite::DryTree => {
            branches(p, TIMBER);
            for (x, y) in [(4, 5), (10, 2), (18, 3), (24, 6)] {
                p.block(x, y, x + 6, y + 3, 0xa0a450);
                p.block(x + 1, y, x + 4, y, 0xd6d680);
            }
        }
        Sprite::DeadTree => branches(p, 0x54443f),
        Sprite::Bush => p.each(|x, y| {
            let (dx, dy) = (x as f32 - 15.5, y as f32 - 22.0);
            let lump = ((x / 4 * 7) % 5) as f32;
            let leaf = if (x * 5 + y * 3) % 17 == 0 {
                0x8fd05a
            } else if dx + dy > 8.0 {
                0x357a40
            } else {
                0x4c8c40
            };
            (dx * dx / 230.0 + dy * dy / (110.0 + lump * 12.0) < 1.0 && y > 9).then_some(leaf)
        }),
        Sprite::Flowers => p.each(|x, y| {
            let (dx, dy) = (x as f32 - 15.5, y as f32 - 24.0);
            let lump = ((x / 3 * 5) % 7) as f32;
            if dx * dx / 240.0 + dy * dy / (90.0 + lump * 16.0) >= 1.0 {
                return None;
            }
            // The Atlas's own flowers, two texels wide, over dark leaves.
            let bed = (x / 2 * 7 + y / 2 * 11) % 9;
            const BLOOMS: [u32; 3] = [0xe2645a, 0xe9b0d0, 0xf3d25a];
            Some(if bed < 2 && y < 27 {
                BLOOMS[((x / 2 + y / 2 * 2) % 3) as usize]
            } else if (x + y) % 3 == 0 {
                0x3f7a35
            } else {
                0x4c8a3f
            })
        }),
        Sprite::Stall => {
            p.block(2, 21, 29, 31, WOOD);
            p.block(2, 21, 29, 21, TIMBER);
            const WARES: [u32; 4] = [0xe43b44, 0x63c74d, 0xfee761, 0xf77622];
            for i in 0..7 {
                p.block(4 + i * 4, 18, 5 + i * 4, 20, WARES[i as usize % 4]);
            }
            p.block(2, 8, 3, 21, TIMBER);
            p.block(28, 8, 29, 21, TIMBER);
            for x in 0..32 {
                let c = if x / 4 % 2 == 0 { 0xbe4a2f } else { 0xffffff };
                p.block(x, 2, x, 9 + (x / 4 % 2), c);
            }
        }
        Sprite::Lamp => {
            p.block(15, 8, 16, 31, 0x3a4466);
            p.block(13, 30, 18, 31, 0x3a4466);
            // White stones behind glass, in wood.
            p.block(12, 0, 19, 8, 0x4a201c);
            p.block_of(13, 2, 18, 6, 0xffffff, SHINES);
        }
        Sprite::Torch => {
            p.block(15, 7, 16, 31, 0x5c4028);
            p.block(14, 6, 17, 9, 0x3f2832);
            for (x, y0, y1, c) in [
                (13, 3, 6, 0xe43b44),
                (14, 1, 6, 0xf77622),
                (15, 0, 6, 0xf77622),
                (16, 2, 6, 0xf77622),
                (17, 3, 6, 0xe43b44),
                (15, 3, 6, 0xfee761),
                (16, 4, 6, 0xfee761),
            ] {
                p.block_of(x, y0, x, y1, c, GLOWS);
            }
        }
        Sprite::Lonllow => crate::bruntos::lonllow(p),
        Sprite::SoulTree => {
            p.each(|x, y| {
                let (x, y) = (x & !1, y & !1);
                let (dx, dy) = (x as f32 - 15.0, y as f32 - 8.0);
                let leaf = match (x / 2 * 7 + y / 2 * 5) % 23 {
                    0 => 0x63c74d,
                    _ if dx * 0.5 + dy > 3.0 => 0x265c42,
                    _ => 0x327a4c,
                };
                (dx * dx / 240.0 + dy * dy / 82.0 < 1.0).then_some(leaf)
            });
            // An old trunk with roots, and somebody small on it: four arms, and a flame in each, no two alike.
            p.block(12, 15, 19, 31, 0x3f2832);
            p.block(12, 15, 13, 31, 0x5a3a40);
            p.block(10, 29, 21, 31, 0x3f2832);
            p.block(9, 31, 22, 31, 0x3f2832);
            p.block(15, 23, 16, 26, 0xc98f5a);
            p.dot(15, 24, DARK, SOLID);
            p.dot(16, 24, DARK, SOLID);
            p.block(15, 22, 16, 22, 0xfee08a);
            for (x, y, flame) in [
                (12, 22, 0xe43b44),
                (18, 22, 0x2ce8f5),
                (12, 26, 0xfee761),
                (18, 26, 0x63e05d),
            ] {
                p.block(
                    if x < 15 { 14 } else { 17 },
                    y + 1,
                    if x < 15 { 14 } else { 17 },
                    y + 1,
                    0xc98f5a,
                );
                p.block_of(x, y, x + 1, y + 1, flame, GLOWS);
            }
        }
        Sprite::PinkBloom => bloom(p, 0xf6757a, 0xb55088, 0xfee761),
        Sprite::VioletBloom => bloom(p, 0xc49bf0, 0x8d5fc4, 0xfee761),
        Sprite::WhiteBloom => bloom(p, 0xffffff, 0xc0cbdc, 0xf7a622),
        Sprite::GoldBloom => bloom(p, 0xfee761, 0xf7a622, 0x733e39),
        Sprite::BlueBloom => bloom(p, 0x4fc1ee, 0x0099db, 0xfff6dc),
    }
}

/// A flower as big as a person, in the colours the Atlas draws it with (`landmarks.ts`).
fn bloom(p: &mut Page<'_>, petal: u32, dark: u32, heart: u32) {
    p.block(15, 16, 16, 31, 0x2f7a45);
    for n in 0..5 {
        p.block(9 + n, 25 - n / 2, 10 + n, 26 - n / 2, 0x63c74d);
        p.block(21 - n, 22 - n / 2, 22 - n, 23 - n / 2, 0x4c9a45);
    }
    p.each(|x, y| {
        // Two texels at a time, like the trees.
        let (dx, dy) = ((x & !1) as f32 - 15.0, (y & !1) as f32 - 9.0);
        let far = dx.hypot(dy);
        let edge = 7.6 + 1.9 * (dy.atan2(dx) * 6.0).cos();
        if far < 2.6 {
            Some(heart)
        } else if far > edge {
            None
        } else {
            Some(if dy > 3.5 || far < 4.0 { dark } else { petal })
        }
    });
}

/// A Sweet Sting, as the Atlas draws it (`landmarks.ts`): gold with black stripes, a white collar and pale wings.
fn sting(p: &mut Page<'_>, left: bool, up: bool) {
    // The Atlas's drawing is twenty dots long; here a dot is a texel and a half.
    let mut bar = |a: f32, b: f32, y: f32, high: f32, c: u32| {
        let at = |v: f32| (v * 1.5) as i32;
        let (x0, x1) = (at(a + 10.0), at(b + 11.0) - 1);
        let (x0, x1) = if left { (x0, x1) } else { (31 - x1, 31 - x0) };
        let y0 = 17 + (y * 1.5).round() as i32;
        p.block(x0, y0, x1, y0 + (high * 1.5).round() as i32 - 1, c);
    };
    for (a, y) in [(-2.0, 3.0), (0.0, 3.0), (4.0, 3.0)] {
        bar(a, a, y, 2.0, 0x3a3a44);
    }
    // The body, from the collar back.
    bar(-1.0, 7.0, -1.0, 1.0, 0xf6d070);
    bar(-1.0, 9.0, 0.0, 2.0, 0xe8b84a);
    bar(-1.0, 8.0, 2.0, 1.0, 0xc98f2a);
    for i in [2.0, 5.0, 8.0] {
        bar(i, i, -1.0, 4.0, 0x181425);
    }
    bar(-3.0, -2.0, -2.0, 3.0, 0xffffff);
    bar(-3.0, -2.0, 1.0, 2.0, 0xd8d0dc);
    // The head, with its eye, its feelers and its pincers.
    bar(-7.0, -4.0, -2.0, 1.0, 0xf6d070);
    bar(-8.0, -4.0, -1.0, 2.0, 0xe8b84a);
    bar(-7.0, -4.0, 1.0, 1.0, 0xc98f2a);
    bar(-7.0, -6.0, -1.0, 2.0, 0x181425);
    bar(-7.0, -7.0, -1.0, 0.7, 0xffffff);
    bar(-9.0, -8.0, 1.0, 1.0, 0x8b9bb4);
    bar(-9.0, -9.0, -4.0, 2.0, DARK);
    // The wings: up over the back, or flat along it.
    if up {
        bar(-1.0, 3.0, -4.0, 2.0, 0xc9d3e4);
        bar(0.0, 5.0, -7.0, 3.0, 0xeef3fa);
        bar(1.0, 7.0, -10.0, 3.0, 0xffffff);
    } else {
        bar(-1.0, 4.0, -2.0, 1.0, 0xc9d3e4);
        bar(1.0, 9.0, -3.0, 1.0, 0xffffff);
        bar(3.0, 10.0, -4.0, 1.0, 0xeef3fa);
    }
}

/// A tree with these leaves, its middle, its shade and its light, and this much of them missing.
pub(crate) fn turning_tree(page: &mut [u8], [base, shade, light]: [u32; 3], thin: f32) {
    page.fill(CLEAR);
    let p = &mut Page(page);
    branches(p, DARK);
    let leaves = &mut [0u8; TEXELS * TEXELS * 4];
    crown(&mut Page(leaves), base, shade, light, DARK);
    for (i, t) in leaves.as_chunks::<4>().0.iter().enumerate() {
        let (x, y) = ((i % TEXELS) as i32, (i / TEXELS) as i32);
        let gone = (chance(x / 2, y / 2 + 40) & 255) as f32 / 255.0 < thin;
        // The trunk is always there.
        if t[3] != CLEAR && (y >= 22 || !gone) {
            p.0[i * 4..][..4].copy_from_slice(t);
        }
    }
}

/// The same tree without leaves.
pub(crate) fn bare_tree(page: &mut [u8]) {
    page.fill(CLEAR);
    let p = &mut Page(page);
    p.block(13, 23, 18, 31, DARK);
    p.block(17, 23, 18, 31, 0x2b1c24);
    branches(p, DARK);
}

fn crown(p: &mut Page<'_>, base: u32, shade: u32, light: u32, trunk: u32) {
    p.block(13, 23, 18, 31, trunk);
    p.block(17, 23, 18, 31, 0x2b1c24);
    p.each(|x, y| {
        // Two texels at a time, so a tree close by is as coarse as the house beside it.
        let (x, y) = (x & !1, y & !1);
        let (dx, dy) = (x as f32 - 14.5, y as f32 - 12.0);
        let lump = ((x * 3 + y * 7) % 11) as f32;
        let leaf = if (x / 2 * 7 + y / 2 * 5) % 23 == 0 {
            light
        } else if dx + dy > 5.0 || (x / 2 + y / 2 * 3) % 13 == 0 {
            shade
        } else {
            base
        };
        (dx * dx / 225.0 + dy * dy / 150.0 < 1.0 - lump * 0.012 && y < 26).then_some(leaf)
    });
}

fn pine(p: &mut Page<'_>, base: u32, shade: u32, light: u32) {
    p.block(14, 27, 17, 31, DARK);
    p.each(|x, y| {
        let wide = 2 + y % 9 + y / 4;
        let d = x - 16;
        (y < 28 && d >= -wide && d < wide).then_some(if y % 9 > 6 || d > wide / 2 {
            shade
        } else if d < -wide / 2 {
            light
        } else {
            base
        })
    });
}

fn branches(p: &mut Page<'_>, c: u32) {
    p.block(15, 12, 17, 31, c);
    for n in 0..11 {
        p.block(15 - n, 15 - n, 16 - n, 16 - n, c);
        p.block(17 + n, 17 - n, 18 + n, 18 - n, c);
        if n < 7 {
            p.block(16 + n / 3, 12 - n, 17 + n / 3, 13 - n, c);
            p.block(8 - n / 2, 8 - n, 8 - n / 2, 9 - n, c);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_layer_has_its_own_page_with_something_on_it() {
        let all = textures();
        let page = TEXELS * TEXELS * 4;
        assert_eq!(all.len(), LAYERS * page);
        for (n, p) in all.chunks_exact(page).enumerate() {
            assert!(
                p.as_chunks::<4>().0.iter().any(|t| t[3] != CLEAR),
                "layer {n} is empty"
            );
        }
        assert_eq!(Layer::Sprite(Sprite::Lonllow).index(), LAYERS - 1);
    }

    #[test]
    fn walls_have_no_holes() {
        let all = textures();
        let page = TEXELS * TEXELS * 4;
        for w in Wall::ALL {
            let at = Layer::Window(w).index() * page;
            assert!(
                all[at..at + page]
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .all(|t| t[3] != CLEAR)
            );
        }
    }
}
