//! What stands in a town.

use crate::Piece;
use crate::homes::Floor;
use atlas::{Origin, Part};
use std::borrow::Cow;

/// The number of a [`Source`] in its town's list.
pub type SourceId = u32;

/// A roof colour, by the Atlas's name for it (`drafts/pixel.json`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
#[allow(missing_docs)]
pub enum Roof {
    Blue,
    Navy,
    Deep,
    Teal,
    Red,
    Brick,
    Brown,
    Bark,
    Green,
    Moss,
    Lime,
    Straw,
    Hay,
    Clay,
    Sand,
    Slate,
    Ice,
    White,
    Pink,
    Violet,
    Orange,
}

impl Roof {
    /// Every roof, in the order of its number.
    pub const ALL: [Roof; 21] = [
        Roof::Blue,
        Roof::Navy,
        Roof::Deep,
        Roof::Teal,
        Roof::Red,
        Roof::Brick,
        Roof::Brown,
        Roof::Bark,
        Roof::Green,
        Roof::Moss,
        Roof::Lime,
        Roof::Straw,
        Roof::Hay,
        Roof::Clay,
        Roof::Sand,
        Roof::Slate,
        Roof::Ice,
        Roof::White,
        Roof::Pink,
        Roof::Violet,
        Roof::Orange,
    ];
    const NAMES: [&'static str; 21] = [
        "blue", "navy", "deep", "teal", "red", "brick", "brown", "bark", "green", "moss", "lime",
        "straw", "hay", "clay", "sand", "slate", "ice", "white", "pink", "violet", "orange",
    ];

    /// The roof the Atlas calls this.
    pub fn named(name: &str) -> Option<Roof> {
        let n = Self::NAMES.iter().position(|v| *v == name)?;
        Some(Self::ALL[n])
    }

    /// The colour of each, in the order of their numbers. The look crate paints them, and a test there holds the two together.
    pub const COLOURS: [u32; 21] = [
        0x0099db, 0x3a77b8, 0x1b6fa8, 0x2f9c95, 0xbe4a2f, 0xa33c26, 0xb86f50, 0x733e39, 0x3e8948,
        0x2f7a45, 0x63c74d, 0xe8b84a, 0xd99f3e, 0xd2925f, 0xead4aa, 0x5a6988, 0xc0cbdc, 0xffffff,
        0xf6757a, 0x8d5fc4, 0xe07b39,
    ];

    /// The nearest of them to a colour.
    pub fn nearest(colour: u32) -> Roof {
        Self::ALL[nearest(colour, Self::COLOURS)]
    }

    /// The Atlas's name for it.
    pub fn name(self) -> &'static str {
        Self::NAMES[self as usize]
    }
}

/// What a wall is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
#[allow(missing_docs)]
pub enum Wall {
    White,
    Cream,
    Grey,
    Dark,
    /// Pale plaster with stones in it and no beams, and a blue door: the houses in the villages around Sanbi.
    Village,
}

impl Wall {
    /// Every wall, in the order of its number.
    pub const ALL: [Wall; 5] = [
        Wall::White,
        Wall::Cream,
        Wall::Grey,
        Wall::Dark,
        Wall::Village,
    ];

    /// The nearest of them to a colour of the Atlas, `rrggbb`.
    pub fn near(colour: &str) -> Wall {
        match colour {
            "ffffff" | "fff6dc" => Wall::White,
            "c0cbdc" | "8b9bb4" => Wall::Grey,
            _ => Wall::Cream,
        }
    }

    /// The nearest of the plain ones to a colour.
    pub fn nearest(colour: u32) -> Wall {
        let plain = [
            (0xffffff, Wall::White),
            (0xead4aa, Wall::Cream),
            (0xc0cbdc, Wall::Grey),
            (0x3a4466, Wall::Dark),
        ];
        plain[nearest(colour, plain.map(|p| p.0))].1
    }
}

/// Which of some colours is the nearest to one.
fn nearest<const N: usize>(colour: u32, of: [u32; N]) -> usize {
    let far = |c: u32| -> u32 {
        let part = |s: u32| (c >> s & 255).abs_diff(colour >> s & 255).pow(2);
        [16, 8, 0].map(part).iter().sum()
    };
    (0..N).min_by_key(|n| far(of[*n])).unwrap_or(0)
}

/// A flat picture that turns to whoever looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
#[allow(missing_docs)]
pub enum Sprite {
    RoundTree,
    Pine,
    Redtree,
    Palm,
    DryTree,
    SnowPine,
    DeadTree,
    Bush,
    Flowers,
    Stall,
    Lamp,
    /// A torch on a post.
    Torch,
    /// The flowers as big as a person that the Sweet Stings feed on.
    PinkBloom,
    VioletBloom,
    WhiteBloom,
    GoldBloom,
    BlueBloom,
    /// An old Soul Wood tree with one of the Trunk People in it, who light the streets of Freeish.
    SoulTree,
    /// The palm with blue fruits that Endlessfog lives on.
    Lonllow,
}

impl Sprite {
    /// Every sprite, in the order of its number.
    pub const ALL: [Sprite; 19] = [
        Sprite::RoundTree,
        Sprite::Pine,
        Sprite::Redtree,
        Sprite::Palm,
        Sprite::DryTree,
        Sprite::SnowPine,
        Sprite::DeadTree,
        Sprite::Bush,
        Sprite::Flowers,
        Sprite::Stall,
        Sprite::Lamp,
        Sprite::Torch,
        Sprite::PinkBloom,
        Sprite::VioletBloom,
        Sprite::WhiteBloom,
        Sprite::GoldBloom,
        Sprite::BlueBloom,
        Sprite::SoulTree,
        Sprite::Lonllow,
    ];
}

/// What stands in a room.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum Furniture {
    Counter,
    Table,
    Stool,
    Bed,
    Shelf,
    Hearth,
    Barrel,
    Crate,
    Tub,
    /// A carpet: one walks over it.
    Rug,
    /// A blackboard: every embassy has the Forway Prosperity Treaty on one.
    Blackboard,
    /// The quest boards.
    Quests,
}

/// What the walls and the floors of a room are made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Finish {
    /// Plaster between timbers, over boards.
    Cream,
    /// White plaster, as in Sanbi.
    White,
    /// The black halls of Forway.
    Black,
    /// Tolerideme's: striped paper over brick.
    Brick,
}

/// A piece of a room's wall, as wide as one bay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bay {
    /// Nothing but wall.
    Plain,
    /// With a window in it.
    Window,
    /// With a door to the street.
    Door,
    /// Only the piece over an open doorway.
    Lintel,
}

/// Walls on four corners, with a gable roof.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Building {
    /// The roof's colour.
    pub roof: Roof,
    /// The walls.
    pub wall: Wall,
    /// Which side the door is on: 0 is the side to its north before it is turned, then clockwise.
    pub door: u8,
    /// How many floors.
    pub floors: u8,
    /// On posts over the ground or the water.
    pub stilts: bool,
    /// With a fost lamp on the wall beside its door.
    pub lamp: bool,
    /// How it is built, when it is one of Forway's own.
    pub gothic: Option<Gothic>,
}

/// A building of Forway's own, such as a school: black stone in two steps, with flat roofs and hard corners in red, like
/// the embassies. Its colours are the Atlas's, as `0xrrggbb`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gothic {
    /// Of its walls.
    pub walls: u32,
    /// Of its corners, from the ground to the top.
    pub corners: u32,
    /// Of the band at each floor.
    pub bands: u32,
}

impl Gothic {
    /// How high the small storey on top of it is, and the battlements around each roof.
    pub const TOP: f32 = 2.6;
    /// See [`Gothic::TOP`].
    pub const BATTLEMENTS: f32 = 0.9;

    /// Nothing for a building that hasn't all of it.
    pub(crate) fn of(m: &atlas::Manner) -> Option<Gothic> {
        (m.steps && m.battlements).then_some(())?;
        Some(Gothic {
            walls: m.walls?,
            corners: m.corners?,
            bands: m.bands?,
        })
    }
}

/// What a thing is, for whoever draws it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Stand {
    /// A model of the Atlas, by its number in [`crate::Town::models`].
    Model(u16),
    /// A stall at a market, with the awning and the sign of a kind of shop: its number in [`crate::Town::fronts`].
    Stall(u16),
    /// The awning and the board of a shop, by the number of its front in [`crate::Town::fronts`]. It hangs on a house.
    Shop(u16),
    /// A house, an inn, a hall.
    Building(Building),
    /// The black tower with a lamp that every lighthouse of Vraki is.
    Lighthouse,
    /// A round stone tower, with a roof of this colour.
    Tower(Roof),
    /// What is left of a house.
    Ruin,
    /// A stretch of town wall.
    Rampart,
    /// Sanbi Castle's gate: an arch with its red doors open. One walks through it.
    Gatehouse,
    /// One of the two small towers beside the gate.
    GateTower,
    /// Sanbi Castle's house: two long white floors, with three doors and three balconies on each long side.
    CastleHouse,
    /// One of Sanbi Castle's towers: white with blue stripes, wide below and narrow above.
    CastleTower,
    /// An embassy of Forway: a square tower of black stone with a shining dome, and a pillar for each of its quarters.
    Embassy,
    /// Forway's palace, the Black Tower: three times as high as an embassy, and narrower towards the top.
    Palace,
    /// Tolerideme's castle: five floors of red brick with bands of white stone.
    BrickCastle,
    /// The round tower in the middle of that castle's front, with its door.
    BrickTower,
    /// The Tastyleaf Tree: a black trunk as wide as a square, under a crown of pale blue leaves.
    TastyleafTree,
    /// An old tree as high as a tower, as the one the village of Treetop is named after.
    GreatTree,
    /// Gandew's Grand Hall: three halls, one over the other.
    GrandHall,
    /// The mountain behind a step of a town that is cut into it, with snow on it or not.
    Crag {
        /// Is it the highest step's?
        cold: bool,
    },
    /// The sheer rock under the edge of such a step. `high` is how far down it goes.
    Brink {
        /// Is it the highest step's?
        cold: bool,
    },
    /// A way into the mountain.
    MountainDoor,
    /// A piece of the rock around a town that is inside a mountain. Its front looks at the town.
    CaveWall,
    /// A square piece of the roof over it, as [`crate::cave_roof`] says how high.
    CaveRoof,
    /// A spike of rock that hangs from that roof. `high` is how far down.
    CaveSpike,
    /// The main door of such a town, from the inside.
    GreatDoor,
    /// A part of an arena: seats in steps, the lowest in front.
    Seats,
    /// The hall inside the mountain, as far as one can't touch it: its galleries and its roof. `d` is how wide the
    /// opening in the middle of them is.
    Atrium,
    /// The rock around that hall's ground floor.
    HallWall,
    /// The round shaft of the elevators, in the middle of the hall.
    LiftShaft,
    /// An elevator's door.
    Lift,
    /// A room from the inside: its walls, its floor and its ceiling. The door is on the same side as its house's.
    Room {
        /// What its walls are made of.
        finish: Finish,
        /// The side its door is on, as in [`Building`].
        door: u8,
    },
    /// One floor of a home: its walls, its floor and its ceiling.
    Storey(Floor),
    /// The stairs up from one floor of a home, with their foot in front.
    Steps {
        /// Are they at the wall on the right? Their railing is on the other side.
        right: bool,
    },
    /// The railing around the hole in a home's floor.
    Railing {
        /// Are the stairs at the wall on the right?
        right: bool,
        /// Is there a railing before the hole too? Not where the next stairs begin.
        front: bool,
    },
    /// Something in a room.
    Furniture(Furniture),
    /// Something that the Atlas has put in a room.
    Piece(Piece),
    /// A piece of a wall inside of a great building. Its front looks into the room.
    Panel(Finish, Bay),
    /// A piece of a wall that the Atlas has told, by its number in [`crate::Room::inner`]. Its front looks into the room.
    Wall(u16),
    /// The same for what isn't in anybody's way: a floor, a ceiling, or the wall around an open door.
    Face(u16),
    /// A model of the Atlas in a room.
    Fitting {
        /// Its number in [`crate::Town::models`].
        model: u16,
        /// How far over the floor it is.
        up: f32,
        /// How much of it there is.
        fit: crate::Fit,
    },
    /// The floor and the ceiling of one storey of it.
    Slab {
        /// What the floor is made of.
        finish: Finish,
        /// Is the storey round, like a tower? Then its outer wall is part of this.
        round: bool,
        /// Do this engine's own lamps hang in it? The Atlas has its own for a floor that it has told.
        lamps: bool,
    },
    /// Stairs, with their foot in front.
    Flight {
        /// Do they go up from here, or down?
        up: bool,
        /// What the walls beside them are made of.
        finish: Finish,
    },
    /// A flat boat that takes people over the water, with a roof on posts.
    Ferry,
    /// A stairway to the next level of the mountain.
    Stairs {
        /// Does it go up?
        up: bool,
    },
    /// A white castle with three towers, under roofs of this colour.
    Castle(Roof),
    /// The Sweetlake Sting Hive: spires of red earth with holes that drip honey.
    Hive,
    /// A nest of the Sweet Stings: the same, but smaller.
    Nest,
    /// A pyramid of sandstone.
    Pyramid,
    /// Tolerideme's statue of three fat ladies, on its pedestal.
    SmartLadies,
    /// An arch over a road. One walks through it.
    Arch,
    /// The wheel on the side of a water mill.
    MillWheel,
    /// A tall square chimney of white stone.
    Chimney,
    /// A round basin with a column in it, and water all around that.
    Fountain,
    /// One of the sights that only a town or two have.
    Sight(crate::Sight),
    /// A flat picture.
    Sprite(Sprite),
}

/// One thing that stands in the town, in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Thing {
    /// What it is.
    pub stand: Stand,
    /// Its middle, to the east.
    pub x: f32,
    /// Its middle, to the south.
    pub z: f32,
    /// How wide it is, along its own x.
    pub w: f32,
    /// How deep it is, along its own z.
    pub d: f32,
    /// How far it is turned, clockwise from above, in radians.
    pub turn: f32,
    /// How high its walls are, without the roof.
    pub high: f32,
    /// Where it comes from.
    pub source: SourceId,
    /// Which lot of its street, for a house this engine placed.
    pub lot: Option<Lot>,
}

/// The name of a house nobody drew: its street (its source), the side, the row back from the street, and the number.
///
/// The name decides everything about the house, so when a street of the Atlas moves, its own houses move along and all
/// the others stay as they were.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Lot {
    /// On the left, going the way the street is drawn.
    pub left: bool,
    /// 0 is on the street.
    pub row: u8,
    /// Counted from the street's start.
    pub number: u16,
}

impl std::fmt::Display for Lot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let side = if self.left { "left" } else { "right" };
        write!(f, "{side}, row {}, lot {}", self.row + 1, self.number + 1)
    }
}

/// Where a thing comes from: an item of the Atlas, or a rule of this engine applied to one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    /// The list of the layout it is in; `None` for a rule that no single item set off.
    pub part: Option<Part>,
    /// The item's id.
    pub item: String,
    /// Its kind and name, for the debug screen.
    pub label: String,
    /// Its line, basis and source in the Atlas.
    pub origin: Origin,
    /// What this engine added by itself: `None` when it only stood the item up.
    pub rule: Option<&'static str>,
    /// The file it is in, when that isn't the town's layout or the world's scenery.
    pub file: Option<Cow<'static, str>>,
}
