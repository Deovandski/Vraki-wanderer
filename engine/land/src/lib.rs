//! The land between the towns, raised from the world map a square at a time.
//!
//! In: what kind of ground the Atlas has everywhere, how high it is every so many kilometres, the roads with their
//! circles, and a [`Site`] for every town. Out: [`Piece`]s of 256 metres, each made from its place on the map alone, so
//! it doesn't matter from where one comes to it. There are no triangles and no colours here.
//!
//! A metre here is a metre of Sanbi's streets: one pixel of the map is [`SCALE`] of them, and not the 1,500 of the
//! Atlas ("Yes on all of them", Deovandski, 2026-12-31). So the way between two towns takes minutes and hours instead of
//! days, and each circle on a road still costs its day.
//!
//! What the Atlas doesn't have is made up here, and every such rule says so: the shape of the hills, the bends of a road
//! between two circles, and which spot has a tree.

mod around;
mod piece;
mod relief;
mod site;
mod ways;

pub use around::Around;
pub use piece::{GRID, KINDS, PIECE, Piece};
pub use site::{Edge, Gate, Seat, Site};
pub use ways::{Circle, Link, Way};

use atlas::{Ground, Scenery};
use relief::Relief;
use town::{Drift, Kind};

/// Metres in one pixel of the world map: what Deovandski settled for Sanbi (2026-12-27).
pub const SCALE: f64 = 26.9;

/// A spot of the land: metres from the north west corner of the map, to the east and to the south.
pub type Spot = [f64; 2];

/// What the land is made from, besides the Atlas's own scenery and heights. `inspect pack` writes it for the website.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Outline {
    /// Every town.
    pub sites: Vec<Site>,
    /// Every road and trail.
    pub links: Vec<Link>,
    /// The circles on the roads.
    pub circles: Vec<Circle>,
}

/// All of the land, ready to be raised.
pub struct Land {
    seats: Vec<Seat>,
    ways: Vec<Way>,
    circles: Vec<Circle>,
    relief: Relief,
    /// How wide and how high the map is.
    size: Spot,
    /// Where one kind of ground turns into another, and where a town's surroundings do.
    edges: Drift,
}

impl Land {
    /// Puts every town in its place, and joins them by the roads.
    pub fn new(outline: Outline, ground: &Ground, scenery: &Scenery) -> Land {
        let relief = Relief::new(ground);
        let mut seats = site::seat(outline.sites);
        for s in &mut seats {
            s.settle(&relief, scenery);
        }
        let (ways, circles) = ways::lay(&seats, &outline.links, outline.circles);
        Land {
            seats,
            ways,
            circles,
            relief,
            size: scenery.reach().map(|v| v * SCALE),
            edges: Drift::new("land/edges"),
        }
    }

    /// The towns, where they lie.
    pub fn seats(&self) -> &[Seat] {
        &self.seats
    }

    /// One of them, by its id.
    pub fn seat(&self, id: &str) -> Option<&Seat> {
        self.seats.iter().find(|s| s.site.id == id)
    }

    /// Every road and trail.
    pub fn ways(&self) -> &[Way] {
        &self.ways
    }

    /// The circles on the roads.
    pub fn circles(&self) -> &[Circle] {
        &self.circles
    }

    /// Is a spot on the map at all?
    pub fn holds(&self, at: Spot) -> bool {
        at.iter()
            .zip(self.size)
            .all(|(v, most)| *v > 0.0 && *v < most)
    }

    /// The town whose ground is the nearest, and how far away that is: less than nothing inside of it.
    pub fn nearest(&self, at: Spot) -> Option<(&Seat, f64)> {
        let all = self.seats.iter().map(|s| (s, s.off(at)));
        all.min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// The towns whose surroundings this spot belongs to.
    fn about(&self, at: Spot, more: f64) -> impl Iterator<Item = &Seat> {
        self.seats.iter().filter(move |s| s.off(at) < s.ring + more)
    }

    /// What one walks on at a spot, without the roads.
    fn wild(&self, scenery: &Scenery, about: &[&Seat], at: Spot) -> Kind {
        /// How far the borders of the map's cells wander, and how far apart the bends are, in metres.
        const FAR: f64 = 30.0;
        const BENDS: f32 = 51.0;
        let [u, v] = self.edges.at(at[0] as f32, at[1] as f32, BENDS);
        let off = [u, v].map(|n| (f64::from(n) - 0.5) * FAR);
        let seat = about.iter().min_by(|a, b| a.off(at).total_cmp(&b.off(at)));
        if let Some(seat) = seat
            && let Some(kind) = seat.about(at, off, &self.edges)
        {
            return kind;
        }
        let map = [0, 1].map(|i| (at[i] + off[i]) / SCALE);
        Kind::of_letter(scenery.at(map))
    }

    /// What one walks on at a spot.
    pub fn kind(&self, scenery: &Scenery, at: Spot) -> Kind {
        let about: Vec<&Seat> = self.about(at, 0.0).collect();
        let near: Vec<&Way> = self.ways.iter().filter(|w| w.near(at, 40.0)).collect();
        self.paved(self.wild(scenery, &about, at), &near, &about, at)
    }

    /// The same with the roads that come by.
    fn paved(&self, wild: Kind, near: &[&Way], about: &[&Seat], at: Spot) -> Kind {
        let Some((far, way)) = ways::nearest(near, &self.edges, about, at) else {
            return wild;
        };
        if far < way.half {
            if wild.wet() { Kind::Planks } else { way.kind }
        } else if far < way.half + 1.0 && !wild.wet() && way.kind == Kind::Street {
            Kind::Verge
        } else {
            wild
        }
    }

    /// How high the ground is at a spot, in metres over the sea.
    pub fn height(&self, scenery: &Scenery, at: Spot) -> f64 {
        let about: Vec<&Seat> = self.about(at, 0.0).collect();
        self.high(scenery, &about, at)
    }

    fn high(&self, scenery: &Scenery, about: &[&Seat], at: Spot) -> f64 {
        let natural = self.relief.at(scenery, at);
        let seat = about.iter().min_by(|a, b| a.off(at).total_cmp(&b.off(at)));
        seat.map_or(natural, |s| s.level_with(at, natural, &self.relief))
    }
}
