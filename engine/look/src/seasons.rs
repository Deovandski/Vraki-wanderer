//! What a season does to a town: only colours change, a tree turns, loses its leaves and grows them back, and snow lies
//! on whatever has a top. The houses and the streets stay as they are, and summer is never touched.
//!
//! The colours are the Atlas's own (`src/atlas/pixel/seasons.ts`), after Deovandski's rulings for the world map: spring is
//! never brighter than summer, pines stay green, rock stays rock, and snow comes only from the weather. The Atlas keeps
//! them in code and not in a data file, so this is a copy by hand: change both.
//!
//! Both painters get finished textures and tones from here, so neither knows about seasons.

use crate::palette::{self, Tones};
use crate::textures::{Layer, TEXELS, TREES, bare_tree, textures, turning_tree};
use atlas::{Look, Season, Turn};
use town::{Kind, Roof, Sprite};

/// How a town is dressed on a day, in steps, so that its textures are only made again for a change one can see.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dress {
    /// The season, or two of them during a turn.
    pub turn: Turn,
    /// How much of the ground is white, 0 to 1.
    pub snow: f64,
    /// Is it a place where it never gets cold?
    pub mild: bool,
    /// Does the town stand in the desert?
    pub desert: bool,
}

/// A colour in summer, spring, fall and winter, and under snow.
type Year = [u32; 5];
type Dye = fn(u32) -> Year;

const SNOW: u32 = 0xe8eef5;

impl Dress {
    /// As everything is painted.
    pub const SUMMER: Dress = Dress {
        turn: Turn::whole(Season::Summer),
        snow: 0.0,
        mild: false,
        desert: false,
    };

    /// A town's dress for a season and this much snow.
    pub fn of(turn: Turn, snow: f64, look: &Look) -> Dress {
        if look.cave {
            return Dress::SUMMER; // no season gets in there
        }
        let mild = look.seasons.as_deref() == Some("mild");
        let part = (turn.part * 12.0).round() / 12.0;
        let turn = match part {
            p if p >= 1.0 => Turn::whole(turn.to),
            p if p <= 0.0 => Turn::whole(turn.from),
            _ => Turn { part, ..turn },
        };
        Dress {
            turn,
            snow: if mild {
                0.0
            } else {
                (snow * 4.0).round() / 4.0
            },
            mild,
            desert: look.land.as_deref() == Some("desert"),
        }
    }

    /// The three tones of a kind of ground.
    pub fn ground(&self, kind: Kind) -> Tones {
        let tones = palette::ground(kind);
        let Some(dye) = ground_dye(kind, self.desert) else {
            return tones;
        };
        // Snow lies in spots first: each tone turns white at its own moment.
        let spots = [0.5, 0.85, 0.15];
        [0, 1, 2].map(|n| {
            let year = self.year(dye(tones[n]));
            let white = smooth(spots[n] - 0.2, spots[n] + 0.2, self.snow * 1.45 - 0.22);
            mix(self.now(year, self.turn.part), year[4], white)
        })
    }

    /// Every texture, as [`textures`] has them in summer.
    pub fn textures(&self) -> Vec<u8> {
        let mut all = textures();
        if *self == Dress::SUMMER {
            return all;
        }
        let page = TEXELS * TEXELS * 4;
        let mut on = |layer: Layer, change: &dyn Fn(&mut [u8])| {
            let at = layer.index() * page;
            change(&mut all[at..at + page]);
        };
        for (sprite, dye) in SPRITES {
            on(Layer::Sprite(sprite), &|p| self.dye(p, dye));
        }
        for layer in [Layer::GreenLeaves, Layer::GreenBelow] {
            on(layer, &|p| self.dye(p, leaves));
        }
        for n in 0..TREES {
            on(Layer::Tree(n), &|p| self.tree(p, n));
        }
        if self.snow > 0.0 {
            for roof in Roof::ALL {
                on(Layer::Roof(roof), &|p| self.snow_in_spots(p));
            }
            for layer in [Layer::GreenLeaves, Layer::Leaves] {
                on(layer, &|p| self.snow_in_spots(p));
            }
            for sprite in Sprite::ALL {
                // Under the cloth of a stall it stays dry.
                on(Layer::Sprite(sprite), &|p| {
                    self.snow_on_top(p, sprite == Sprite::Stall)
                });
            }
            for n in 0..TREES {
                on(Layer::Tree(n), &|p| self.snow_on_top(p, false));
            }
        }
        all
    }

    /// A little of every season where it never gets cold.
    fn year(&self, year: Year) -> Year {
        if !self.mild {
            return year;
        }
        let [summer, spring, fall, winter, _] = year;
        let cold = mix(summer, winter, 0.35);
        [
            summer,
            mix(summer, spring, 0.5),
            mix(summer, fall, 0.5),
            cold,
            cold,
        ]
    }

    /// A colour on this day, without snow, when this much of the turn is done.
    fn now(&self, year: Year, part: f64) -> u32 {
        let of = |s: Season| {
            year[match s {
                Season::Summer => 0,
                Season::Spring => 1,
                Season::Fall => 2,
                Season::Winter => 3,
            }]
        };
        mix(of(self.turn.from), of(self.turn.to), part)
    }

    fn dye(&self, page: &mut [u8], dye: Dye) {
        for t in page.as_chunks_mut::<4>().0 {
            let c = u32::from_be_bytes([0, t[0], t[1], t[2]]);
            put(t, self.now(self.year(dye(c)), self.turn.part));
        }
    }

    /// A tree that loses its leaves. There are a few of them, each with its own moment and its own fall colours, so that a
    /// wood turns tree by tree.
    fn tree(&self, page: &mut [u8], n: u8) {
        let moment = 0.08 + 0.84 * (f64::from(n) + 0.5) / f64::from(TREES);
        let season = if self.turn.part >= moment {
            self.turn.to
        } else {
            self.turn.from
        };
        // Where it never gets cold a tree here and there turns, and none goes bare.
        if self.mild && (n != 0 || season != Season::Fall) {
            return;
        }
        match season {
            Season::Summer => {}
            Season::Spring => turning_tree(page, [0x4c9a45, 0x3e8948, 0xa8e06a], 0.42),
            Season::Fall => turning_tree(page, TURNED[n as usize % TURNED.len()], 0.12),
            Season::Winter => bare_tree(page),
        }
    }

    /// Snow on something flat that one sees from the side, like a roof.
    fn snow_in_spots(&self, page: &mut [u8]) {
        for (i, t) in page.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            // Two texels at a time, so that it lies in patches.
            let (x, y) = ((i % TEXELS / 2) as i32, (i / TEXELS / 2) as i32);
            let spot = f64::from(crate::chance(x, y) & 255) / 255.0;
            if t[3] != 0 && spot < self.snow * 1.1 {
                let c = u32::from_be_bytes([0, t[0], t[1], t[2]]);
                put(t, mix(c, SNOW, 0.84));
            }
        }
    }

    /// Snow on whatever has nothing right above it in a picture, or only on the highest of it, where that is a roof.
    fn snow_on_top(&self, page: &mut [u8], roofed: bool) {
        let deep = (self.snow * 3.0).ceil() as usize;
        for x in 0..TEXELS {
            let mut under = deep; // nothing stands on the upper edge
            let mut dry = false;
            for y in 0..TEXELS {
                let t = &mut page[(y * TEXELS + x) * 4..][..4];
                if t[3] == 0 {
                    under = if dry { deep } else { 0 };
                    continue;
                }
                dry = roofed;
                if under < deep {
                    let c = u32::from_be_bytes([0, t[0], t[1], t[2]]);
                    put(t, mix(c, SNOW, 0.88));
                }
                under += 1;
            }
        }
    }
}

/// The colours a tree turns: its middle, its shade and its light.
const TURNED: [[u32; 3]; 4] = [
    [0xc8582a, 0x8f3a1e, 0xf0963c],
    [0xd9862e, 0x9a5a1c, 0xf6c050],
    [0xc8a032, 0x8a6a1e, 0xf0d860],
    [0xa83c2c, 0x7a2a22, 0xe0683c],
];

/// The sprites with something green on them. Pines keep their needles.
const SPRITES: [(Sprite, Dye); 11] = [
    (Sprite::Redtree, redtree),
    (Sprite::Bush, bush),
    (Sprite::DryTree, savanna),
    (Sprite::Palm, palm),
    (Sprite::Flowers, lawn),
    (Sprite::SoulTree, leaves),
    (Sprite::PinkBloom, bloom),
    (Sprite::VioletBloom, bloom),
    (Sprite::WhiteBloom, bloom),
    (Sprite::GoldBloom, bloom),
    (Sprite::BlueBloom, bloom),
];

fn ground_dye(kind: Kind, desert: bool) -> Option<Dye> {
    Some(match kind {
        Kind::Forest => |c| known(c, &FOREST, snowfield),
        Kind::Redtree => |c| known(c, &REDWOOD, snowfield),
        Kind::Grass => |c| known(c, &GRASS, snowfield),
        Kind::Savanna => |c| known(c, &SAVANNA, snowfield),
        Kind::Desert => dunes,
        Kind::Mountain | Kind::Rock | Kind::Cliff | Kind::Beach | Kind::Shore => snowfield,
        Kind::DeadGround => |c| {
            let to = [
                (0xa09a66, 0.15),
                (0xa08850, 0.3),
                (0x928a74, 0.45),
                (SNOW, 0.7),
            ];
            towards(c, to)
        },
        Kind::Green => plants,
        Kind::Field => crops,
        Kind::Street | Kind::Cobble | Kind::Lane | Kind::Planks | Kind::Floor | Kind::Verge
            if desert =>
        {
            dunes
        }
        Kind::Street | Kind::Cobble | Kind::Lane | Kind::Planks => |c| {
            let to = [(c, 0.0), (c, 0.0), (0x8c8478, 0.1), (0xdfe6ee, 0.36)];
            towards(c, to)
        },
        Kind::Floor
        | Kind::Verge
        | Kind::Paving
        | Kind::Muck
        | Kind::RedStone
        | Kind::BrownQuarter
        | Kind::RedQuarter
        | Kind::BlueQuarter
        | Kind::GreenQuarter => |c| {
            let to = [(c, 0.0), (c, 0.0), (0x8c8478, 0.12), (SNOW, 0.66)];
            towards(c, to)
        },
        Kind::Water
        | Kind::HotWater
        | Kind::Shallows
        | Kind::Sewage
        | Kind::Spring
        | Kind::Reeds
        | Kind::Snow
        | Kind::Ash
        | Kind::Air => {
            return None;
        }
    })
}

type Known = (u32, [u32; 4]);

const FOREST: [Known; 3] = [
    (0x3e8948, [0x5d8745, 0x7f7c3c, 0x6c7356, 0xd3dde6]),
    (0x4c9a45, [0x6c9348, 0xa87034, 0x78785a, 0xe6edf4]),
    (0x357a40, [0x55793f, 0x6f7238, 0x606850, 0xc2cedb]),
];
const REDWOOD: [Known; 3] = [
    (0x6f9a45, [0x7b9148, 0x8a7440, 0x7c7a5c, 0xd6dfe8]),
    (0x7ba84c, [0x8a9c4e, 0x9a6a3c, 0x888264, 0xe6edf4]),
    (0x7a1f3d, [0x7a3446, 0x6e1a2c, 0x6e4a50, 0xc4cfdc]),
];
const GRASS: [Known; 3] = [
    (0x5a9c48, [0x74964c, 0x9c9048, 0x88876a, 0xdbe3eb]),
    (0x68aa50, [0x84a454, 0xae9e50, 0x949274, 0xeaf0f6]),
    (0x4c8c40, [0x688a46, 0x8a8240, 0x7c7c60, 0xc9d4df]),
];
const SAVANNA: [Known; 4] = [
    (0xb0b45c, [0xb2b060, 0xb89f54, 0xa69e74, 0xdde3e6]),
    (0xbdc068, [0xbeba6a, 0xc6ac60, 0xb2aa82, 0xebf0f2]),
    (0xa0a450, [0xa4a256, 0xa89048, 0x989068, 0xcdd5da]),
    (0xd6d680, [0xd2ce84, 0xdac078, 0xc6be98, 0xffffff]),
];
/// Rows that come up in spring and are stubble by the end of fall, over bare earth.
const CROPS: [Known; 3] = [
    (0x8fbf5a, [0x907850, 0xc0a454, 0x8c7a58, 0xe2e9f0]),
    (0x733e39, [0x7c9448, 0x80583e, 0x6c5440, 0xaca090]),
    (0xc8c860, [0x94784f, 0xcdb068, 0x8f7a58, 0xe2e9f0]),
];
const REDTREE: [Known; 3] = [
    (0xb0288a, [0xa8407e, 0x7a1828, 0x6a4854, 0x6a4854]),
    (0x7a1f3d, [0x7a2f46, 0x5a1420, 0x5c3a44, 0x5c3a44]),
    (0xe85fd0, [0xd878b4, 0xc03448, 0x92687a, 0x92687a]),
];
const LEAVES: [Known; 4] = [
    (0x265c42, [0x4a6e40, 0x8a4a24, 0x5a5644, 0x5a5644]),
    (0x327a4c, [0x587c44, 0xa55d28, 0x645f4a, 0x645f4a]),
    (0x3e8948, [0x668f48, 0xc0702c, 0x6e6850, 0x6e6850]),
    (0x63c74d, [0x9cc05c, 0xeca040, 0x8a8468, 0x8a8468]),
];
const BUSH: [Known; 3] = [
    (0x357a40, [0x357a40, 0x606a32, 0x556740, 0x556740]),
    (0x4c8c40, [0x4c8c40, 0x928b3e, 0x7e8654, 0x7e8654]),
    (0x8fd05a, [0x8fd05a, 0xbdbf5b, 0xa9b372, 0xa9b372]),
];
const PALM: [Known; 2] = [
    (0x3e8948, [0x3e8948, 0x5b8946, 0x6d8a51, 0x6d8a51]),
    (0x63a04d, [0x63a04d, 0x84a34e, 0x91a261, 0x91a261]),
];
const BLOOMS: [u32; 3] = [0xe2645a, 0xe9b0d0, 0xf3d25a];

fn same(c: u32) -> Year {
    [c; 5]
}

/// A colour that is pulled towards another one in each season, this far.
fn towards(c: u32, to: [(u32, f64); 4]) -> Year {
    let [a, b, d, e] = to.map(|(other, far)| mix(c, other, far));
    [c, a, b, d, e]
}

fn known(c: u32, table: &[Known], rest: Dye) -> Year {
    table.iter().find(|k| k.0 == c).map_or_else(
        || rest(c),
        |(_, [spring, fall, winter, snow])| [c, *spring, *fall, *winter, *snow],
    )
}

fn snowfield(c: u32) -> Year {
    [c, c, c, c, mix(c, SNOW, 0.84)]
}

/// The desert has no leaves to lose. It pales in winter, and snow is only a veil.
fn dunes(c: u32) -> Year {
    let to = [
        (0xefe0b8, 0.12),
        (0xcf9f5c, 0.16),
        (0xd2c6a4, 0.42),
        (0xf3eee4, 0.6),
    ];
    towards(c, to)
}

fn plants(c: u32) -> Year {
    let to = [
        (0x9a9a58, 0.3),
        (0xb0923e, 0.55),
        (0x8c8a66, 0.66),
        (SNOW, 0.86),
    ];
    towards(c, to)
}

fn crops(c: u32) -> Year {
    known(c, &CROPS, snowfield)
}

fn redtree(c: u32) -> Year {
    known(c, &REDTREE, same)
}

fn leaves(c: u32) -> Year {
    known(c, &LEAVES, same)
}

fn bush(c: u32) -> Year {
    known(c, &BUSH, same)
}

fn savanna(c: u32) -> Year {
    known(c, &SAVANNA, same)
}

fn palm(c: u32) -> Year {
    known(c, &PALM, same)
}

/// A bed of a castle's garden: its flowers wither, and its leaves go as the lawn does.
fn lawn(c: u32) -> Year {
    if BLOOMS.contains(&c) {
        let to = [
            (0x6a9a45, 0.45),
            (0xa8762e, 0.55),
            (0x7c7a54, 1.0),
            (0x7c7a54, 1.0),
        ];
        return towards(c, to);
    }
    plants(c)
}

/// The flowers of the Sweet Stings.
fn bloom(c: u32) -> Year {
    let to = [
        (0x7fa850, 0.3),
        (0xa87a3a, 0.5),
        (0x7c7058, 0.75),
        (0xb4b4b0, 0.7),
    ];
    towards(c, to)
}

fn mix(a: u32, b: u32, far: f64) -> u32 {
    [16, 8, 0].into_iter().fold(0, |c, s| {
        let of = |c: u32| f64::from((c >> s) & 255);
        c | ((of(a) + (of(b) - of(a)) * far).round() as u32) << s
    })
}

fn put(texel: &mut [u8], c: u32) {
    texel[..3].copy_from_slice(&c.to_be_bytes()[1..]);
}

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn look(land: &str, seasons: Option<&str>) -> Look {
        Look {
            land: Some(land.into()),
            seasons: seasons.map(String::from),
            ..Look::default()
        }
    }

    #[test]
    fn summer_changes_nothing() {
        let summer = Dress::of(Turn::whole(Season::Summer), 0.0, &look("forest", None));
        assert_eq!(summer, Dress::SUMMER);
        assert!(summer.textures() == textures());
        for kind in Kind::ALL {
            assert_eq!(summer.ground(kind), palette::ground(kind));
        }
    }

    #[test]
    fn a_colour_that_changes_is_one_that_is_painted() {
        // A copy by hand goes wrong when somebody changes a colour at one end.
        let all = textures();
        let page = TEXELS * TEXELS * 4;
        let has = |layers: &[Layer], c: u32| {
            layers.iter().any(|l| {
                let at = l.index() * page;
                let texels = all[at..at + page].as_chunks::<4>().0;
                texels
                    .iter()
                    .any(|t| t[3] != 0 && u32::from_be_bytes([0, t[0], t[1], t[2]]) == c)
            })
        };
        let sprite = Layer::Sprite;
        let green = [
            Layer::GreenLeaves,
            Layer::GreenBelow,
            sprite(Sprite::SoulTree),
        ];
        for (table, layers) in [
            (&REDTREE[..], &[sprite(Sprite::Redtree)][..]),
            (&LEAVES[..], &green[..]),
            (&BUSH[..], &[sprite(Sprite::Bush)][..]),
            (&PALM[..], &[sprite(Sprite::Palm)][..]),
            (&SAVANNA[2..], &[sprite(Sprite::DryTree)][..]),
        ] {
            for (c, _) in table {
                assert!(has(layers, *c), "{c:06x} is on none of {layers:?}");
            }
        }
        for (kind, table) in [
            (Kind::Forest, FOREST),
            (Kind::Redtree, REDWOOD),
            (Kind::Grass, GRASS),
            (Kind::Field, CROPS),
        ] {
            let tones = palette::ground(kind);
            assert!(tones.iter().all(|t| table.iter().any(|k| k.0 == *t)));
        }
    }

    #[test]
    fn a_wood_turns_tree_by_tree_and_goes_bare() {
        let page = TEXELS * TEXELS * 4;
        let trees = |d: Dress| -> Vec<Vec<u8>> {
            let all = d.textures();
            let of = |n: u8| Layer::Tree(n).index() * page;
            (0..TREES)
                .map(|n| all[of(n)..of(n) + page].to_vec())
                .collect()
        };
        let summer = trees(Dress::SUMMER);
        let dress = |part: f64| {
            let turn = Turn {
                from: Season::Summer,
                to: Season::Fall,
                part,
            };
            Dress::of(turn, 0.0, &look("forest", None))
        };
        let turned = |part: f64| {
            let now = trees(dress(part));
            now.iter().zip(&summer).filter(|(a, b)| a != b).count()
        };
        assert_eq!([0.0, 0.5, 1.0].map(turned), [0, 2, 4]);
        // In winter there is less to see of a tree than in summer.
        let winter = Dress::of(Turn::whole(Season::Winter), 0.0, &look("forest", None));
        let paint = |p: &Vec<u8>| p.as_chunks::<4>().0.iter().filter(|t| t[3] != 0).count();
        assert!(paint(&trees(winter)[0]) * 2 < paint(&summer[0]));
    }

    #[test]
    fn snow_covers_the_country_but_not_a_mild_town() {
        let winter = Turn::whole(Season::Winter);
        let light = |c: u32| (c >> 16) + ((c >> 8) & 255) + (c & 255);
        let snowy = Dress::of(winter, 1.0, &look("forest", None));
        assert!(light(snowy.ground(Kind::Forest)[0]) > 600);
        assert!(light(snowy.ground(Kind::Street)[0]) > 600);
        assert_eq!(
            snowy.ground(Kind::Water),
            palette::ground(Kind::Water),
            "no ice on the water"
        );
        let mild = Dress::of(winter, 1.0, &look("forest", Some("mild")));
        assert!(light(mild.ground(Kind::Forest)[0]) < 400);
        assert_eq!(mild.snow, 0.0);
    }
}
