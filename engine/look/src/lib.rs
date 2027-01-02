//! How a town looks: its colours, its textures, its triangles, and the light on it.
//!
//! The look is Vraki Atlas's pixel art, stood up: its colours, small textures with hard edges, and a picture so low that
//! every pixel shows. This crate says *what* to draw. The painters (`soft`, and WebGL 2 in `web`) say how.

mod air;
mod animals;
mod arena;
mod baths;
mod bentis;
mod blocks;
mod boats;
mod bodies;
mod bruntos;
mod camera;
mod doors;
mod doorways;
mod end_lake;
mod extras;
mod falls;
mod farms;
mod gothic;
mod harbour;
mod hills;
mod homes;
mod light;
mod line;
mod mesh;
mod monuments;
mod mountain;
mod novels;
pub mod palette;
mod pick;
mod pieces;
mod quality;
mod rider;
mod rides;
mod roofs;
mod roundies;
mod saynas;
mod scene;
mod schools;
mod seasons;
mod shops;
mod sights;
mod sizes;
mod taverns;
mod textures;
mod told;
mod trades;
mod vista;
mod vraki;
mod ways;
mod works;

pub use air::Air;
pub use bodies::{Bodies, Body, Watching};
pub use camera::{Camera, far};
pub use doorways::{Doorway, FAR as ICONS_FROM, doorways};
pub use extras::{Casting, Extras, LAMP_REACHES, LAMPS, Lit};
pub use light::{Light, Lights, MOON_SIZE, SUN_SIZE, Spread, chance, cobble};
pub use mesh::{Mesh, Vertex, colour_of};
pub use pick::{Hit, Known, known, pick, read};
pub use quality::Quality;
pub use rider::{Myself, Ridden};
pub use rides::{Coach, SEATS};
pub use roofs::Roofs;
pub use scene::{Moving, SQUARE, Scene, Seen, Square};
pub use seasons::Dress;
pub use sights::Stuff;
pub use sizes::{Cover, SIZES, TAPS, sizes};
pub use textures::{GLOWS, HALO, LAYERS, Layer, RAINLIT, TEXELS, textures};
pub use vista::{Afar, Beyond, Corner, Key, Patch, Vista, afar, growth, relief};
pub use ways::read_beside_the_road;

/// How many lines high a picture is, unless somebody wants another ([`Quality`]). The page enlarges it with hard pixels.
pub const LINES: usize = 200;
