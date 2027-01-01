//! The furniture that the Atlas has: what stands in the rooms of `models/places/<view>.json`, where, how large and in which
//! colour. How a chair or a desk looks is this engine's, because the Atlas only has a word for most of them. Where a
//! picture of the novels shows one, it is drawn after that picture ([`Look`]).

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
            pub(crate) fn of(word: &str) -> Kind {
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
    Basket "basket" 0xb98a4a,
    Bathtub "bathtub" 0xe8ecec,
    Bed "bed" 0x8f2436,
    Bench "bench" 0x7a4a2c,
    Blackboard "blackboard" 0x27382f,
    Bookshelf "bookshelf" 0x6b4028,
    Cabinet "cabinet" 0x7a4a2c,
    Cauldron "cauldron" 0x3a3d44,
    Chair "chair" 0x7a4a2c,
    Chandelier "chandelier" 0xc9a15a,
    Chest "chest" 0x7a4a2c,
    Couch "couch" 0xa8303c,
    Counter "counter" 0x7a4a2c,
    Crate "crate" 0x9a6a3c,
    Dartboard "dartboard" 0x27382f,
    Desk "desk" 0x7a4a2c,
    Door "door" 0x6b4028,
    Easel "easel" 0x8a5a34,
    Fireplace "fireplace" 0x9aa0a8,
    Lamp "lamp" 0x5a4632,
    Mannequin "mannequin" 0x3a5fa8,
    Oven "oven" 0xb98a76,
    Painting "painting" 0xb98a4a,
    Paper "paper" 0xf2eee2,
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

/// How something looks that the pictures of volumes 1 to 3 show, by Mitsukiven and Feiourm. The Atlas has a word for the
/// kind and names the picture, and has no words for the look yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Look {
    /// As its kind mostly looks.
    #[default]
    Plain,
    /// Neferteri's cabinet: a grid of small drawers in a dark red frame (Vol1/7_1.png).
    Drawers,
    /// The cabinet behind the bar: bottles in open arches (Vol2/1_2.png).
    Bottles,
    /// Golden, with a red seat (Vol1/4_2.png).
    RedSeat,
    /// A high back in tufted red leather (Vol1/7_1.png).
    Tufted,
    /// Red, with a carved golden rim (Vol1/4_3.png).
    GoldRim,
    /// Metal shelves with binders on one side and papers in boxes on the other (Vol2/5_3.png).
    Binders,
    /// Darts in small bags (Vol2/1_4.png).
    DartBags,
    /// A brick hood over an arch with shelves of food and a fire (Vol2/2_1.png).
    Hood,
    /// The king-maid before Eiri, her mother Coema (Vol2/1_6.png).
    Coema,
    /// The one before her, with a cap.
    CappedKingMaid,
    /// The oldest, in black and white.
    OldKingMaid,
    /// The royal family, in a wide blue frame (Vol2/3_2.png).
    Family,
    /// The mainland, in a dark sea (Vol2/3_1.png).
    WorldMap,
    /// The rod that something hangs on, and nothing else.
    Rod,
    /// A lamp on a longer rod: through a hole in the floor over it, up to the ceiling there. How long, in decimetres.
    LongRod(u8),
}

impl Look {
    /// By its id on the Atlas. Everything else there is about it, its place and its size, is the Atlas's.
    fn of(p: &Placed, all: &[&Placed]) -> Look {
        match p.id.as_str() {
            "contract-cabinet" => Look::Drawers,
            "alcohol-cabinet" => Look::Bottles,
            "neferteris-chair" | "itagibas-chair" => Look::Tufted,
            "royal-couch" => Look::GoldRim,
            "bookshelf-1" | "bookshelf-2" | "bookshelf-3" => Look::Binders,
            "darts" => Look::DartBags,
            "kitchen-hearth" => Look::Hood,
            "family-painting" => Look::Family,
            "world-map" => Look::WorldMap,
            id if id.starts_with("table-") && id.contains("-chair-") => Look::RedSeat,
            id if id.starts_with("portrait-") => Look::above(p, all),
            _ => Look::Plain,
        }
    }

    /// Every king-maid hangs over her own uniform (Vol 1, chapter V), and the oldest uniform is the dark one. The next
    /// one hangs beside it, and Coema last.
    fn above(p: &Placed, all: &[&Placed]) -> Look {
        let uniforms = all.iter().filter(|m| m.kind == "mannequin");
        let light = |m: &Placed| {
            m.colour
                .map_or(765, |c| c.0.iter().map(|v| u32::from(*v)).sum())
        };
        let oldest = uniforms.min_by_key(|m| light(m)).and_then(|m| m.at);
        let (Some(here), Some(oldest)) = (p.at, oldest) else {
            return Look::Coema;
        };
        let far = |at: [f64; 2]| (at[0] - oldest[0]).hypot(at[1] - oldest[1]);
        let portraits = all.iter().filter(|o| o.id.starts_with("portrait-"));
        let nearer = portraits
            .filter_map(|o| o.at)
            .filter(|at| far(*at) < far(here));
        match nearer.count() {
            0 => Look::OldKingMaid,
            1 => Look::CappedKingMaid,
            _ => Look::Coema,
        }
    }
}

/// A piece of furniture that stands where the Atlas says.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    /// What it is.
    pub kind: Kind,
    /// The colour it mostly has.
    pub colour: [u8; 3],
    /// How a picture of the novels shows it.
    pub look: Look,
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
pub(crate) fn piece(
    r: &mut Raising<'_>,
    p: &Placed,
    all: &[&Placed],
    chart: &Chart,
    floor: &str,
) -> Option<Thing> {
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
            // The pictures that these looks come from are of the castle's two floors.
            look: match chart.view.as_str() {
                "sanbi-castle-1" | "sanbi-castle-2" => Look::of(p, all),
                _ => Look::Plain,
            },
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
