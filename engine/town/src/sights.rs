//! The sights that only a town or two have: what they are, and how they are laid out.

use crate::{
    Kind, Stand,
    animals::{Animal, Herd},
    geometry::V2,
    raise::Raising,
    thing::{SourceId, Thing},
};
use std::f32::consts::{PI, TAU};

/// What a farm of Freeish grows on bushes and trees.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Crop {
    /// Red berries, two and two.
    Gyut,
    /// Red berries along the branches.
    Siguash,
    /// Fruits as large as a person, high in a tree.
    Greenbread,
}

/// A piece of a sight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sight {
    /// A stone dome with a fire behind every opening, and a hole for the smoke.
    Fireplace,
    /// A low mound with hot water in it, that throws it up every now and then.
    Geyser,
    /// Flatland's Skin Peeler: spires of red and yellow stone that never stop.
    SkinPeeler,
    /// Rock that is cut away in steps, the lowest in front.
    Ledges,
    /// Blocks of cut stone, ready to go.
    Blocks,
    /// A crane that lifts them.
    Crane,
    /// A hill with a way into it.
    Mine {
        /// Does snow lie on it?
        cold: bool,
    },
    /// Wingarest's Red Winga.
    RedWinga,
    /// Endlessfog's statue of the Brunto who taught people to plant Lonllows.
    GreatBrunto,
    /// A sunshade with two loungers under it.
    Sunshade,
    /// A tent.
    Tent,
    /// A fire between stones.
    Campfire,
    /// Boards under a roof of straw.
    Barn,
    /// A piece of a fence.
    Fence,
    /// A row of Rakuja vines on wires, as long as it is deep.
    Vines,
    /// The roof of a crossing building in Deltacross, on its posts. One walks under it.
    HallRoof,
    /// One of its long sides.
    HallSide,
    /// A stand of the Delta Bar, in the water.
    BarStand,
    /// The spur of the mountain that Flatland's zip line begins on, with the frame that holds the line on top.
    Spur,
    /// The way into it.
    Porch,
    /// The frame at the lower end of the line.
    LineEnd,
    /// A piece of the cliff that Waterfall lies above and below.
    Face {
        /// Does one see it from far away? Not the piece behind the inn half way up.
        far: bool,
    },
    /// The same, with water that falls down in front of it.
    Falls {
        /// See [`Sight::Face`].
        far: bool,
    },
    /// Where that water goes over the edge.
    Spray,
    /// A cloud beyond the edge.
    Cloud,
    /// A piece of the front of the mountain that Sundeath lies in, so many to the left of the main door.
    Slope {
        /// Which piece it is.
        n: i8,
    },
    /// One of the two holes in it.
    Hole,
    /// The door in the wall before it: what lies over it, and its two wings, that stand open.
    OpenGate,
    /// One of its two pillars.
    GatePost,
    /// A piece of that wall.
    MudWall,
    /// The house at the end of it.
    Guardhouse,
    /// A statue of a beast of the land, "their eyes are pure Fost stone, and their bodies are made from mud" (City.md).
    MudBeast,
    /// `companions.rs`: a Sayna made of the same, by the door of the Fost Eye Inn.
    MudSayna,
    /// A cactus.
    Cactus,
    /// Gandew's ballista. It aims at what lies in front of it.
    Ballista,
    /// `monuments.rs`: the original triangle, on its stone.
    Triangle,
    /// A pillar of the hall around it.
    Pillar,
    /// The roof on those. One walks under it.
    TriangleRoof,
    /// The bell before the White Bell's homestead.
    WhiteBell,
    /// `end_lake.rs`: a wall with a great pipe in it, that Forway's sewage comes out of.
    Outfall,
    /// A fishing rod that stands in the ground, with its line in the water.
    Rod,
    /// `arena.rs`: a piece of the wall with arches around Lonida Stadium.
    Arcade,
    /// A flag on it, in the colour of one of Forway's quarters.
    Flag {
        /// Which one.
        n: u8,
    },
    /// The stage in its middle.
    Stage,
    /// `baths.rs`: the stones around a hot spring, and its steam.
    Spring,
    /// A screen of bamboo.
    Screen,
    /// The gate of a bathhouse, with its banner.
    BathGate {
        /// Is it that of InBalls?
        inner: bool,
    },
    /// A table with soap that is shaped like balls.
    Soap,
    /// `works.rs`: a cog on the front of Waterfall's Finger Cake Factory. It turns.
    Cog {
        /// How many teeth it has.
        teeth: u8,
    },
    /// One of its chimneys.
    Smokestack,
    /// The sign over its door.
    CakeSign,
    /// A table with trays of finger cakes.
    Cakes,
    /// Sacks of flour.
    Sacks,
    /// The plate of the scale before Tolerideme's 300kg Club. One can stand on it.
    ScalePlate,
    /// Its dial, on a post.
    ScaleDial,
    /// A weight of iron.
    Weight,
    /// `schools.rs`: the sign of one of Forway's nine schools, on its post.
    SchoolSign {
        /// Which one, from 0: the World Lore's E1 to E9.
        n: u8,
    },
    /// A pot over a fire.
    Cauldron,
    /// A line with cloth on it.
    Cloths {
        /// Which colours.
        n: u8,
    },
    /// An anvil on its block.
    Anvil,
    /// A dummy of straw, to fight against.
    Dummy,
    /// A Fost stone on a pedestal.
    FostStone,
    /// `harbour.rs`: a ship that is being built.
    Stocks,
    /// One that lies at the quay.
    Ship,
    /// A boat with oars.
    Rowboat,
    /// A post at the edge of a wharf, for a boat's rope.
    Mooring,
    /// A heap of trunks.
    Timber,
    /// A house of glass, full of fish.
    Greenhouse,
    /// Baskets of fish.
    Baskets,
    /// A vat of fish oil.
    Vat,
    /// A block of ice.
    Ice,
    /// Barrels of fish oil.
    Barrels,
    /// A crate of deep blue nari bombs.
    Bombs,
    /// `trades.rs`: a pot of copper that spirits are made in.
    Still,
    /// A table with mugs of beer.
    Tasting,
    /// A heap of redtree trunks.
    RedTimber,
    /// Boards sawn from them.
    RedPlanks,
    /// Jars of black honey.
    Jars,
    /// Fish that dry in the open.
    FishRack,
    /// A board with notices.
    Notices,
    /// `farms.rs`: a bush or a tree of a farm.
    Plant {
        /// Of what.
        crop: Crop,
    },
    /// A field of Carbey.
    Carbey,
    /// The Gyut that Big Gyut is named after.
    GreatGyut,
    /// A Greenbread on the ground.
    Greenbread,
    /// A crate of fruit.
    Crate {
        /// Of what.
        crop: Crop,
    },
    /// Hides that dry in frames.
    Hides,
    /// The banner of the guild Two Hearts.
    Hearts,
    /// The sign of a Carbeyland.
    FarmSign,
    /// `taverns.rs`: the sign of a tavern.
    TavernSign {
        /// Whose.
        n: u8,
    },
    /// The tub of the Black Bathtub.
    BlackTub,
    /// A small round table with cups and a cake.
    TeaTable,
    /// A great fish on a frame.
    GreatFish,
    /// A rock that fell.
    Boulder,
    /// Ganyrami's Central Hut: a roof on posts, open all around.
    CentralHut,
    /// On the land between the towns: a post with a board for every road that leaves a circle.
    Signpost,
    /// One of the seven towers that show the way through the desert, with its fire and its mirror.
    SignalTower,
    /// A Shared Wagon that waits for travellers, with its four Eguas.
    SharedWagon,
    /// A name over a door.
    Board {
        /// Whose.
        says: crate::signs::Words,
    },
}

impl Sight {
    /// What it is, for the debug screen.
    pub fn name(self) -> &'static str {
        match self {
            Sight::Fireplace => "a stone fireplace",
            Sight::Geyser => "a geyser",
            Sight::SkinPeeler => "the Skin Peeler Geyser",
            Sight::Ledges => "the rock of a quarry",
            Sight::Blocks => "cut stone",
            Sight::Crane => "a crane",
            Sight::Mine { .. } => "a mine",
            Sight::RedWinga => "the Red Winga Statue",
            Sight::GreatBrunto => "the statue of the great Brunto",
            Sight::Sunshade => "a sunshade",
            Sight::Tent => "a tent",
            Sight::Campfire => "a campfire",
            Sight::Signpost => "a signpost",
            Sight::SharedWagon => "a Shared Wagon",
            Sight::SignalTower => "a Sunpathing Tower",
            Sight::Barn => "a barn",
            Sight::HallRoof | Sight::HallSide => "a crossing building",
            Sight::BarStand => "a stand of the Delta Bar",
            Sight::Spur | Sight::Porch => "a spur of the mountain",
            Sight::LineEnd => "the end of the Sorefaries Line",
            Sight::Face { .. } => "the great cliff",
            Sight::Falls { .. } | Sight::Spray => "the Rainy Waterfalls",
            Sight::Cloud => "a cloud",
            Sight::Fence => "a fence",
            Sight::Vines => "Rakuja vines",
            Sight::Slope { .. } => "the front of the mountain",
            Sight::Hole => "a way into the mountain",
            Sight::OpenGate | Sight::GatePost => "the main door",
            Sight::MudWall => "the wall before the mountain",
            Sight::Guardhouse => "a guard house",
            Sight::MudBeast => "a beast of mud with eyes of Fost stone",
            Sight::MudSayna => "a Sayna of mud with eyes of Fost stone",
            Sight::Cactus => "a cactus",
            Sight::Ballista => "a ballista",
            Sight::Triangle => "the original triangle",
            Sight::Pillar | Sight::TriangleRoof => "the Triangle Hall",
            Sight::WhiteBell => "a white bell",
            Sight::Outfall => "Forway's sewer",
            Sight::Rod => "a fishing rod",
            Sight::Arcade => "the arches of the stadium",
            Sight::Flag { .. } => "a flag",
            Sight::Stage => "a stage",
            Sight::Spring => "a hot spring",
            Sight::Screen => "a screen of bamboo",
            Sight::BathGate { inner: false } => "the gate of OutBalls",
            Sight::BathGate { inner: true } => "the gate of InBalls",
            Sight::Soap => "ball-shaped soap",
            Sight::Cog { .. } => "a cog",
            Sight::Smokestack => "a chimney",
            Sight::CakeSign => "the sign of the Finger Cake Factory",
            Sight::Cakes => "finger cakes",
            Sight::Sacks => "sacks of flour",
            Sight::ScalePlate | Sight::ScaleDial => "a scale",
            Sight::Weight => "a weight of 300 kg",
            Sight::SchoolSign { .. } => "the sign of a school",
            Sight::Cauldron => "a pot over a fire",
            Sight::Cloths { .. } => "cloth on a line",
            Sight::Anvil => "an anvil",
            Sight::Dummy => "a dummy of straw",
            Sight::FostStone => "a Fost stone",
            Sight::Stocks => "a ship that is being built",
            Sight::Ship => "a ship",
            Sight::Rowboat => "a rowboat",
            Sight::Mooring => "a mooring post",
            Sight::Timber => "timber for ships",
            Sight::Greenhouse => "a greenhouse for drying fish",
            Sight::Baskets => "baskets of fish",
            Sight::Vat => "a vat of fish oil",
            Sight::Ice => "Elemental Ice",
            Sight::Barrels => "barrels of fish oil",
            Sight::Bombs => "deep blue nari bombs",
            Sight::Still => "a still of copper",
            Sight::Tasting => "beer to taste",
            Sight::RedTimber => "redtree trunks",
            Sight::RedPlanks => "redtree boards",
            Sight::Jars => "jars of black honey",
            Sight::FishRack => "fish on a rack",
            Sight::Notices => "a board with notices",
            Sight::Plant { crop } => match crop {
                Crop::Gyut => "a Gyut bush",
                Crop::Siguash => "a Siguash bush",
                Crop::Greenbread => "a Greenbread tree",
            },
            Sight::Carbey => "Carbey",
            Sight::GreatGyut => "an oversized Gyut",
            Sight::Greenbread => "a Greenbread",
            Sight::Crate { crop } => match crop {
                Crop::Gyut => "a crate of Gyut",
                Crop::Siguash => "a crate of Siguash",
                Crop::Greenbread => "a crate of Greenbread",
            },
            Sight::Hides => "hides that dry",
            Sight::Hearts => "the banner of Two Hearts",
            Sight::FarmSign => "the sign of Carbeyland",
            Sight::TavernSign { .. } => "the sign of a tavern",
            Sight::BlackTub => "a black bathtub",
            Sight::TeaTable => "a table with tea and cake",
            Sight::GreatFish => "the biggest catch",
            Sight::Boulder => "a rock that fell",
            Sight::CentralHut => "the Central Hut",
            Sight::Board { .. } => "the sign over a door",
        }
    }

    /// Is it a part of Flatland's bathhouses?
    pub(crate) fn in_baths(self) -> bool {
        matches!(
            self,
            Sight::Spring | Sight::Screen | Sight::BathGate { .. } | Sight::Soap
        )
    }

    /// Is it round, for whoever walks into it?
    pub fn is_round(self) -> bool {
        !matches!(
            self,
            Sight::Ledges
                | Sight::SharedWagon
                | Sight::Blocks
                | Sight::GreatBrunto
                | Sight::Slope { .. }
                | Sight::Hole
                | Sight::GatePost
                | Sight::MudWall
                | Sight::Guardhouse
                | Sight::MudBeast
                | Sight::MudSayna
                | Sight::Tent
                | Sight::Ballista
                | Sight::Barn
                | Sight::HallRoof
                | Sight::HallSide
                | Sight::Porch
                | Sight::Face { .. }
                | Sight::Falls { .. }
                | Sight::LineEnd
                | Sight::Fence
                | Sight::Vines
                | Sight::Triangle
                | Sight::TriangleRoof
                | Sight::WhiteBell
                | Sight::Outfall
                | Sight::Arcade
                | Sight::Stage
                | Sight::Screen
                | Sight::Soap
                | Sight::Cog { .. }
                | Sight::CakeSign
                | Sight::Cakes
                | Sight::Sacks
                | Sight::ScalePlate
                | Sight::ScaleDial
                | Sight::Weight
                | Sight::SchoolSign { .. }
                | Sight::Cloths { .. }
                | Sight::Anvil
                | Sight::Stocks
                | Sight::Ship
                | Sight::Rowboat
                | Sight::Timber
                | Sight::Greenhouse
                | Sight::Baskets
                | Sight::Barrels
                | Sight::Bombs
                | Sight::Tasting
                | Sight::RedTimber
                | Sight::RedPlanks
                | Sight::Jars
                | Sight::FishRack
                | Sight::Notices
                | Sight::Carbey
                | Sight::GreatGyut
                | Sight::Crate { .. }
                | Sight::Hides
                | Sight::Hearts
                | Sight::FarmSign
                | Sight::TavernSign { .. }
                | Sight::BlackTub
                | Sight::GreatFish
                | Sight::Board { .. }
        )
    }

    /// Does something rise from it that moves: smoke, steam, water or a flame?
    pub fn moves(self) -> bool {
        matches!(
            self,
            Sight::Fireplace
                | Sight::Geyser
                | Sight::SkinPeeler
                | Sight::Campfire
                | Sight::Face { .. }
                | Sight::Falls { .. }
                | Sight::Spray
                | Sight::Cloud
                | Sight::Outfall
                | Sight::Spring
                | Sight::Smokestack
                | Sight::Cog { .. }
                | Sight::Cauldron
                | Sight::SignalTower
        )
    }
}

/// A spot some way to the right of another, and behind it, for whoever looks along `turn`.
pub(crate) fn beside(at: V2, turn: f32, u: f32, v: f32) -> V2 {
    let (s, c) = turn.sin_cos();
    [at[0] + u * c - v * s, at[1] + u * s + v * c]
}

impl Raising<'_> {
    pub(crate) fn sight(
        &mut self,
        sight: Sight,
        at: V2,
        [w, d, high]: [f32; 3],
        turn: f32,
        from: SourceId,
    ) {
        self.things.push(Thing {
            stand: Stand::Sight(sight),
            x: at[0],
            z: at[1],
            w,
            d,
            turn,
            high,
            source: from,
            lot: None,
        });
    }

    /// Blood City's: "The main fireplaces on the city center where the fire goes non-stop", a "conglomeration of stone
    /// fireplaces" (the World Lore, City.md, which also has a drawing of one). How many there are is this engine's.
    pub(crate) fn fireplaces(&mut self, at: V2, source: SourceId) -> V2 {
        const FAR: f32 = 12.5;
        let at = self.settle(at, FAR + 4.0);
        let (turn, v) = self.facing(at);
        let round: Vec<V2> = (0..24)
            .map(|n| (n as f32 / 24.0 * TAU).sin_cos())
            .map(|(s, c)| [at[0] + s * (FAR + 4.0), at[1] + c * (FAR + 4.0)])
            .collect();
        self.lay_area(source, &round, Kind::Paving, &|k| !k.wet());
        self.sight(Sight::Fireplace, at, [13.0, 13.0, 8.0], turn, source);
        for (n, wide) in [6.0, 5.0, 6.5, 5.5].into_iter().enumerate() {
            // None of them stands between the big one and the street.
            let a = turn + TAU * (n as f32 + 1.0) / 5.0;
            let m = [at[0] + a.sin() * FAR, at[1] - a.cos() * FAR];
            self.sight(Sight::Fireplace, m, [wide, wide, wide * 0.62], a, source);
        }
        [at[0] + v[0] * (FAR + 3.0), at[1] + v[1] * (FAR + 3.0)]
    }

    /// Flatland's. The Skin Peeler has "a scalding hot pond around it" (the World Lore, City.md).
    pub(crate) fn geyser(&mut self, at: V2, source: SourceId, great: bool) -> V2 {
        let (sight, size, pond) = if great {
            (Sight::SkinPeeler, [13.0, 13.0, 11.0], 15.0)
        } else {
            (Sight::Geyser, [5.0, 5.0, 1.0], 4.2)
        };
        let at = self.settle(at, pond + 2.0);
        let ring = |far: f32| -> Vec<V2> {
            (0..28)
                .map(|n| {
                    // Water doesn't dry in a perfect circle.
                    let far = far * (1.0 + 0.09 * (n as f32 * 1.9 + at[0]).sin());
                    let (s, c) = (n as f32 / 28.0 * TAU).sin_cos();
                    [at[0] + s * far, at[1] + c * far]
                })
                .collect()
        };
        self.lay_area(source, &ring(pond + 1.6), Kind::Shore, &|k| !k.wet());
        self.lay_area(source, &ring(pond), Kind::HotWater, &|_| true);
        let (turn, v) = self.facing(at);
        self.sight(sight, at, size, turn, source);
        let out = pond + 3.5;
        [at[0] + v[0] * out, at[1] + v[1] * out]
    }

    /// Blood City's: "a popular source for stone" (the World Lore, City.md). The ground here is flat, so the rock stands
    /// around the floor of the quarry instead of lying under the town.
    pub(crate) fn quarry(&mut self, at: V2, source: SourceId) -> V2 {
        const ROWS: [f32; 2] = [14.0, 27.0];
        const PARTS: u8 = 14;
        let at = self.settle(at, ROWS[1]);
        let turn = self.facing(at).0;
        let part = TAU / f32::from(PARTS);
        let floor: Vec<V2> = (0..PARTS)
            .map(|k| (f32::from(k) * part).sin_cos())
            .map(|(s, c)| [at[0] + s * ROWS[0] * 1.1, at[1] + c * ROWS[0] * 1.1])
            .collect();
        self.lay_area(source, &floor, Kind::Rock, &|k| !k.wet());
        let (far, deep) = ((ROWS[0] + ROWS[1]) / 2.0, ROWS[1] - ROWS[0]);
        let wide = 2.0 * ROWS[1] * (part / 2.0).tan();
        // Open for carts on the side of the street.
        for k in 3..=PARTS - 3 {
            let a = turn + f32::from(k) * part;
            let m = [at[0] + a.sin() * far, at[1] - a.cos() * far];
            let high = 7.0 + 2.5 * (f32::from(k) * 2.3).sin();
            self.sight(Sight::Ledges, m, [wide, deep, high], a + PI, source);
        }
        let spot = |a: f32, far: f32| {
            let (s, c) = (turn + a).sin_cos();
            [at[0] + s * far, at[1] - c * far]
        };
        self.sight(Sight::Crane, spot(2.6, 6.0), [2.4, 2.4, 9.0], turn, source);
        for (a, far, lean) in [(1.6, 8.0, 0.3), (4.4, 9.0, -0.2)] {
            let size = [4.4, 3.0, 2.4];
            self.sight(Sight::Blocks, spot(a, far), size, turn + lean, source);
        }
        spot(0.0, ROWS[0])
    }

    /// A way into a mountain, under a hill of its own rock.
    pub(crate) fn mine(&mut self, at: V2, source: SourceId) -> V2 {
        const WIDE: f32 = 20.0;
        let at = self.settle(at, WIDE / 2.0 + 1.0);
        let cold = self.ground.at(at[0], at[1]) == Kind::Snow;
        let (turn, v) = self.facing(at);
        let size = [WIDE, WIDE, 9.0];
        self.sight(Sight::Mine { cold }, at, size, turn, source);
        let out = WIDE / 2.0 + 4.0;
        [at[0] + v[0] * out, at[1] + v[1] * out]
    }

    /// "The only thing to see on Wingarest if you're a tourist" (the World Lore, City.md). As high as four people,
    /// and its wings are as wide for that as on the world map.
    pub(crate) fn red_winga(&mut self, at: V2, source: SourceId) -> V2 {
        let at = self.settle(at, 6.0);
        let (turn, v) = self.facing(at);
        self.sight(Sight::RedWinga, at, [9.2, 2.8, 8.0], turn, source);
        [at[0] + v[0] * 9.0, at[1] + v[1] * 9.0]
    }

    /// Three tents around a fire.
    pub(crate) fn camp(&mut self, at: V2, source: SourceId) -> V2 {
        const FAR: f32 = 6.0;
        let at = self.settle(at, FAR + 2.5);
        let (turn, v) = self.facing(at);
        self.sight(Sight::Campfire, at, [1.6, 1.6, 1.0], turn, source);
        for k in 1..4u8 {
            let a = turn + f32::from(k) * TAU / 4.0;
            let m = [at[0] + a.sin() * FAR, at[1] - a.cos() * FAR];
            self.sight(Sight::Tent, m, [3.4, 4.4, 2.6], a + PI, source);
        }
        [at[0] + v[0] * 4.0, at[1] + v[1] * 4.0]
    }

    /// Gandew's, "where local crops, including Rakuja, are grown more intensively" (the World Lore, City.md): rows of
    /// vines that run away from the street, and a barn behind them.
    pub(crate) fn farm(&mut self, at: V2, source: SourceId) -> V2 {
        let (at, r) = self.meadow(at, [24.0, 21.0, 18.0, 15.0]);
        let turn = self.facing(at).0;
        let spot = |u: f32, v: f32| beside(at, turn, u, v);
        let size = r / 24.0;
        let (wide, front, back) = (17.0 * size, -17.0 * size, 5.0 * size);
        let field = [(-wide, front), (wide, front), (wide, back), (-wide, back)];
        let field = field.map(|(u, v)| spot(u, v));
        self.lay_area(source, &field, Kind::Field, &|k| !k.wet());
        // The barn first: whoever arrives looks at it, along the lane between the rows.
        let barn = [16.0 * size, 9.0 * size, 8.0 * size];
        self.sight(Sight::Barn, spot(0.0, 13.5 * size), barn, turn, source);
        let rows = ((wide - 1.5) / 3.7) as u8;
        for k in 1..=rows {
            for side in [-1.0, 1.0] {
                // The row in the middle is left out, for whoever comes with a wagon.
                let u = side * (f32::from(k) * 3.7 - 0.6);
                let vines = [0.5, back - front - 2.0, 2.3];
                let v = (front + back) / 2.0;
                self.sight(Sight::Vines, spot(u, v), vines, turn, source);
            }
        }
        spot(0.0, front - 2.0)
    }

    /// Gandew's, "where most Wooly lives" (the World Lore, City.md): a pasture with a fence, open towards the street, and
    /// a barn behind it.
    pub(crate) fn herd(&mut self, at: V2, source: SourceId) -> V2 {
        let (at, r) = self.meadow(at, [30.0, 26.0, 22.0, 18.0]);
        let size = r / 30.0;
        let turn = self.facing(at).0;
        let m = beside(at, turn, 0.0, -8.0 * size);
        let far = 19.0 * size;
        let pieces = (far * TAU / 5.4).round() as u8;
        let part = TAU / f32::from(pieces);
        let round = |k: f32, far: f32| {
            let (s, c) = (turn + k * part).sin_cos();
            [m[0] + s * far, m[1] - c * far]
        };
        let grass: Vec<V2> = (0..pieces)
            .map(|k| round(f32::from(k), far + 1.5))
            .collect();
        self.lay_area(source, &grass, Kind::Grass, &|k| !k.wet());
        // The barn first: whoever arrives looks at it, across the pasture.
        let barn = beside(at, turn, 0.0, 18.0 * size);
        let wide = [18.0 * size, 9.0 * size, 8.0 * size];
        self.sight(Sight::Barn, barn, wide, turn, source);
        for k in 1..pieces {
            let k = f32::from(k);
            let size = [2.0 * far * (part / 2.0).tan(), 0.25, 1.3];
            self.sight(Sight::Fence, round(k, far), size, turn + k * part, source);
        }
        let r = far - 3.5;
        self.herds.push(Herd {
            animal: Animal::Wooly { male: true },
            at: m,
            r,
            // One for every 36 square metres.
            count: (r * r * PI / 36.0) as u8,
            family: self.dice("woolies"),
        });
        round(0.0, far + 2.0)
    }

    /// The nearest free round of the first of these sizes that fits, which no house may take from then on.
    pub(crate) fn meadow(&mut self, at: V2, sizes: [f32; 4]) -> (V2, f32) {
        let found = sizes
            .into_iter()
            .find_map(|r| self.room_for(at, r).map(|at| (at, r)));
        let (at, r) = found.unwrap_or((at, sizes[3]));
        self.kept.push((at, r + 1.0));
        // Nor the way to it from the street.
        if let Some((street, ..)) = self.nearest_street(at) {
            let far = crate::geometry::gap(at, street);
            for n in 0..(far / 4.0).ceil() as u8 {
                let on = crate::geometry::along(at, street, f32::from(n) * 4.0 / far);
                self.kept.push((on, 6.0));
            }
        }
        (at, r)
    }

    /// "A colossal ballista mounted on the cliff edge launches Wozefaries and Sorefaries babies, and troublemakers [...]
    /// into the desert" (the World Lore, Kingdoms.md, the Goodbye Cliff). It stands beside the arch.
    pub(crate) fn ballista(&mut self, arch: V2, turn: f32, source: SourceId) {
        /// How far it can be from the arch, and from the edge.
        const ASIDE: [f32; 6] = [11.0, 14.0, 18.0, 23.0, 29.0, 36.0];
        const BACK: f32 = 5.5;
        let (s, c) = turn.sin_cos();
        // The arch looks at the street, and the ballista away from it.
        let at = ASIDE
            .into_iter()
            .flat_map(|u| [-u, u])
            .map(|u| [arch[0] + u * c + BACK * s, arch[1] + u * s - BACK * c])
            .find(|p| {
                self.ground.at(p[0], p[1]).walkable()
                    && self.things.iter().all(|t| {
                        let far = crate::geometry::gap([t.x, t.z], *p);
                        // The low wall along the edge is no hindrance.
                        t.stand == Stand::Rampart || far > 5.2 + t.w.hypot(t.d) / 2.0
                    })
            });
        if let Some(at) = at {
            self.sight(Sight::Ballista, at, [6.0, 9.0, 6.0], turn + PI, source);
        }
    }
}
