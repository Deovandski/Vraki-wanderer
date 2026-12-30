//! Every colour, as `0xRRGGBB`.
//!
//! They are Vraki Atlas's own, from the scripts that draw its pictures (`src/atlas/pixel/nature.ts`, `sprites.ts` and
//! `view.ts` there), so a town here and its picture on the minimap are the same place. The Atlas keeps them in code and
//! not in a data file, so this is a copy by hand: change both.

use town::{Kind, Roof, Wall};

/// Three tones of one thing: the usual one, a darker one and a lighter one.
pub type Tones = [u32; 3];

/// What the ground is painted with.
pub const fn ground(kind: Kind) -> Tones {
    match kind {
        Kind::Water => [0x0077be, 0x0a68ad, 0x2ba6e0],
        Kind::HotWater => [0x5cc8c8, 0x3aaeb8, 0xa8e6e0],
        Kind::Reeds => [0x2f8f8a, 0x3a9a7a, 0x5fae96],
        Kind::Forest => [0x3e8948, 0x357a40, 0x4c9a45],
        Kind::Redtree => [0x6f9a45, 0x7a1f3d, 0x7ba84c],
        Kind::Grass => [0x5a9c48, 0x4c8c40, 0x68aa50],
        Kind::Savanna => [0xb0b45c, 0xa0a450, 0xbdc068],
        Kind::Desert => [0xe4c078, 0xd8b26a, 0xecca86],
        Kind::Mountain => [0x94744e, 0x846644, 0xa08058],
        Kind::Snow => [0xe2ecf4, 0xd2dfeb, 0xffffff],
        Kind::Rock => [0x8e8a88, 0x7e7a7a, 0x9c9896],
        Kind::Cliff => [0x7d6440, 0x6c5636, 0x8c7048],
        Kind::Beach | Kind::Shore => [0xead4aa, 0xd9bf92, 0xf6e6c4],
        Kind::DeadGround => [0x9c9064, 0x8c8058, 0xa89c70],
        Kind::Ash => [0x6a5c5a, 0x5c4f4e, 0x766866],
        Kind::Street => [0xead4aa, 0xd9bf92, 0xf6e6c4],
        Kind::Verge => [0xc79a6b, 0xa5714c, 0xd2a878],
        Kind::Lane => [0xd2a878, 0xc79a6b, 0xead4aa],
        Kind::Floor => [0xc79a6b, 0xbb8d60, 0xd2a878],
        Kind::Planks => [0xb86f50, 0x733e39, 0xc98f5a],
        Kind::Green => [0x63c74d, 0x4c9a45, 0x7ad860],
        Kind::Field => [0x8fbf5a, 0x733e39, 0xc8c860],
        Kind::Paving => [0xc0cbdc, 0x8b9bb4, 0xd2dfeb],
        Kind::RedStone => [0xb9806a, 0xad7460, 0xc99078],
        Kind::BrownQuarter => [0xb86f50, 0xa15f44, 0xc98f5a],
        Kind::RedQuarter => [0xbe4a2f, 0xa33c26, 0xd05c3e],
        Kind::BlueQuarter => [0x3a5fb0, 0x2f4a94, 0x4a6fc8],
        Kind::GreenQuarter => [0x2f7a45, 0x1d5c33, 0x3e8948],
        Kind::Shallows => [0x4cb4de, 0x38a0cc, 0x8ad4ee],
        // The Atlas's `WATERS.sewage`, and the ground that it has around it.
        Kind::Sewage => [0x5a4522, 0x4a371c, 0x8f7a3a],
        Kind::Muck => [0x7d6a44, 0x5e4a2a, 0x94804e],
        Kind::Spring => [0x5cc8c8, 0x3aaeb8, 0xa8e6e0],
        // A stone, the joint between two, and a lighter stone, after Vol 2, picture 2_2.
        Kind::Cobble => [0xc4c0b8, 0x928e8a, 0xd8d5cd],
        // Both painters show the haze instead.
        Kind::Air => [0xbfe3f2, 0xbfe3f2, 0xbfe3f2],
    }
}

/// What a roof is painted with.
pub const fn roof(roof: Roof) -> Tones {
    match roof {
        Roof::Blue => [0x0099db, 0x124e89, 0x4fc1ee],
        Roof::Navy => [0x3a77b8, 0x124e89, 0x5b9bd8],
        Roof::Deep => [0x1b6fa8, 0x0d3a66, 0x2ba6e0],
        Roof::Teal => [0x2f9c95, 0x1d5c63, 0x6fd0c0],
        Roof::Red => [0xbe4a2f, 0x733e39, 0xf77622],
        Roof::Brick => [0xa33c26, 0x5a2a22, 0xd9573c],
        Roof::Brown => [0xb86f50, 0x733e39, 0xe4a672],
        Roof::Bark => [0x733e39, 0x3f2832, 0xb86f50],
        Roof::Green => [0x3e8948, 0x265c42, 0x63c74d],
        Roof::Moss => [0x2f7a45, 0x193c3e, 0x63c74d],
        Roof::Lime => [0x63c74d, 0x3e8948, 0xa8e06a],
        Roof::Straw => [0xe8b84a, 0xa5714c, 0xfee08a],
        Roof::Hay => [0xd99f3e, 0x8f5f45, 0xf6d070],
        Roof::Clay => [0xd2925f, 0x8f5f45, 0xead4aa],
        Roof::Sand => [0xead4aa, 0xb8956a, 0xfff6dc],
        Roof::Slate => [0x5a6988, 0x3a4466, 0x8b9bb4],
        Roof::Ice => [0xc0cbdc, 0x8b9bb4, 0xffffff],
        Roof::White => [0xffffff, 0x8b9bb4, 0xffffff],
        Roof::Pink => [0xf6757a, 0xb55088, 0xffb6b9],
        Roof::Violet => [0x8d5fc4, 0x4d2f7a, 0xc49bf0],
        Roof::Orange => [0xe07b39, 0x8f4a2b, 0xf7a65e],
    }
}

/// What a wall is painted with.
pub const fn wall(wall: Wall) -> Tones {
    match wall {
        Wall::White => [0xffffff, 0xc0cbdc, 0xffffff],
        Wall::Cream => [0xead4aa, 0xd9bf92, 0xf6e6c4],
        Wall::Grey => [0xc0cbdc, 0x8b9bb4, 0xd2dfeb],
        Wall::Dark => [0x3a4466, 0x262b44, 0x5a6988],
        Wall::Village => [0xe8e8e8, 0xc4c1c9, 0xf3f2f3],
    }
}

/// The beams of a house, its door frame and the stalls' posts.
pub const TIMBER: u32 = 0x733e39;
/// The darkest wood.
pub const DARK: u32 = 0x3f2832;
/// Doors and counters.
pub const WOOD: u32 = 0xb86f50;
/// Every window of the Atlas has this one colour.
pub const WINDOW: u32 = 0x41587a;
/// A lit window or lamp. Fost stones shine "in pure, bright" white (Vol 1, chapter II, part 4), and no house has another
/// light: "oil lamps don't exist in Vraki" (the World Lore, Natural and Crafted Resources.md).
pub const LAMPLIGHT: u32 = 0xf4fbff;
/// A door knob.
pub const BRASS: u32 = 0xffcf3f;

/// Splits a colour into red, green and blue, from 0 to 1.
pub fn rgb(c: u32) -> [f32; 3] {
    [16, 8, 0].map(|s| (c >> s & 255) as f32 / 255.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_roof_has_the_colour_that_the_town_knows_it_by() {
        for (r, c) in Roof::ALL.into_iter().zip(Roof::COLOURS) {
            assert_eq!(roof(r)[0], c, "{}", r.name());
        }
    }

    #[test]
    fn lamps_shine_as_the_atlas_says() {
        let file = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../atlas/models/houses.json"
        );
        let text = std::fs::read_to_string(file).unwrap();
        let houses = atlas::Houses::read("houses.json", &text).unwrap();
        assert_eq!(houses.of("sanbi").light, [LAMPLIGHT]);
        // And the walls of a village are as pale as it says.
        assert_eq!(houses.of("fostwater").walls, [wall(Wall::Village)[0]]);
    }
}
