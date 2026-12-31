//! The furniture that the Atlas has: what stands in the rooms of `models/places/<view>.json`, where, how large and in which
//! colour. How a chair or a desk looks is this engine's, because the Atlas only has a word for most of them.

use crate::raise::Raising;
use crate::thing::{Source, Stand, Thing};
use crate::{Chart, V2};
use atlas::{Origin, Placed, Things};

/// Something under this is in the way. One walks under what hangs higher, as the Atlas says.
pub(crate) const HEAD: f32 = 2.0;

macro_rules! kinds {
    ($($name:ident $word:literal $colour:literal,)*) => {
        /// What a piece of furniture is, by the Atlas's word for it.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        #[allow(missing_docs)]
        pub enum Kind { $($name,)* Other }

        impl Kind {
            /// A word that nobody here knows is a box of its size.
            fn of(word: &str) -> Kind {
                match word { $($word => Kind::$name,)* _ => Kind::Other }
            }

            /// The colour it has while the Atlas doesn't say.
            fn colour(self) -> u32 {
                match self { $(Kind::$name => $colour,)* Kind::Other => 0x8a6a4a }
            }

            /// Every kind, for whoever checks them all.
            pub const ALL: &[Kind] = &[$(Kind::$name,)* Kind::Other];
        }
    };
}

kinds! {
    Barrel "barrel" 0x8a5a34,
    Bathtub "bathtub" 0xe8ecec,
    Bed "bed" 0x8f2436,
    Bench "bench" 0x7a4a2c,
    Blackboard "blackboard" 0x27382f,
    Bookshelf "bookshelf" 0x6b4028,
    Cabinet "cabinet" 0x7a4a2c,
    Chair "chair" 0x7a4a2c,
    Chandelier "chandelier" 0xc9a15a,
    Chest "chest" 0x7a4a2c,
    Couch "couch" 0xa8303c,
    Counter "counter" 0x7a4a2c,
    Crate "crate" 0x9a6a3c,
    Dartboard "dartboard" 0x27382f,
    Desk "desk" 0x7a4a2c,
    Door "door" 0x6b4028,
    Fireplace "fireplace" 0x9aa0a8,
    Lamp "lamp" 0x5a4632,
    Mannequin "mannequin" 0x3a5fa8,
    Oven "oven" 0xb98a76,
    Painting "painting" 0xb98a4a,
    Platform "platform" 0x7a4a2c,
    Rack "rack" 0x5a5f66,
    Rug "rug" 0xa8443f,
    Shelf "shelf" 0x7a4a2c,
    Sink "sink" 0xe8ecec,
    Statue "statue" 0xb8bcc0,
    Stool "stool" 0x7a4a2c,
    Table "table" 0x7a4a2c,
    Toilet "toilet" 0xe8ecec,
    Wardrobe "wardrobe" 0x7a4a2c,
    Worktop "worktop" 0x8a5a34,
}

/// A piece of furniture that stands where the Atlas says.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    /// What it is.
    pub kind: Kind,
    /// The colour it mostly has.
    pub colour: [u8; 3],
    /// How far over the floor its foot is, in metres.
    pub up: f32,
    /// Does one walk over it?
    pub over: bool,
}

impl Piece {
    /// Can one bump into it?
    pub(crate) fn blocks(self) -> bool {
        !self.over && self.up < HEAD
    }
}

/// What the Atlas has on one floor.
pub(crate) fn on<'a>(things: Option<&'a Things>, view: &str) -> Vec<&'a Placed> {
    let all = things.filter(|t| t.view == view);
    let all = all.into_iter().flat_map(|t| &t.things);
    all.filter(|t| t.room.is_some()).collect()
}

/// One of them, as it stands in the town.
pub(crate) fn piece(r: &mut Raising<'_>, p: &Placed, chart: &Chart, floor: &str) -> Option<Thing> {
    let ([w, high, d], at) = (p.size?, p.at?);
    let kind = Kind::of(&p.kind);
    let own = kind.colour().to_be_bytes();
    let [x, z]: V2 = chart.spot(at);
    let source = r.add_source(Source {
        part: None,
        item: p.id.clone(),
        label: format!("{}, {floor}", p.kind),
        origin: Origin {
            line: p.line,
            basis: p.basis.clone(),
            source: p.source.clone(),
        },
        rule: Some("what a piece of furniture of its kind looks like"),
        file: Some(format!("models/places/{}.json", chart.view).into()),
    });
    Some(Thing {
        stand: Stand::Piece(Piece {
            kind,
            colour: p.colour.map_or([own[1], own[2], own[3]], |c| c.0),
            up: p.up,
            over: p.over,
        }),
        x,
        z,
        w,
        d,
        turn: chart.turn + p.faces.to_radians(),
        high,
        source,
        lot: None,
    })
}
