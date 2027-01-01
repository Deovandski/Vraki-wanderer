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
mod course;
mod grades;
mod journeys;
mod piece;
mod relief;
mod rivers;
mod site;
mod stops;
mod travellers;
mod trips;
mod ways;

pub use around::Around;
pub use grades::Laid;
pub use journeys::Journey;
pub use piece::{GRID, KINDS, PIECE, Piece};
pub use rivers::River;
pub use site::{Edge, Gate, Seat, Site};
pub use stops::{Board, Built, Goal, Stop, goals};
pub use travellers::{Going, Route, Seen};
pub use trips::{Station, Trip};
pub use ways::{Circle, Link, Way};

use atlas::{Heights, Scenery};
use relief::Relief;
use town::{Drift, Kind};
use ways::Near;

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
    /// The inns and the towers beside the roads.
    #[serde(default)]
    pub stops: Vec<Stop>,
    /// Where the roads that leave each circle lead.
    #[serde(default)]
    pub goals: std::collections::BTreeMap<u32, Vec<Goal>>,
    /// Where the traders and the patrols go.
    #[serde(default)]
    pub routes: Vec<Route>,
    /// What was found out about the roads and the rivers before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub laid: Option<Laid>,
}

/// All of the land, ready to be raised.
pub struct Land {
    seats: Vec<Seat>,
    ways: Vec<Way>,
    /// The lanes of the Shared Boats.
    lanes: Vec<Way>,
    /// The rivers that those go by and the map doesn't show.
    rivers: Vec<Way>,
    circles: Vec<Circle>,
    stops: Vec<Stop>,
    built: Vec<Built>,
    /// The Shared Boats at the docks.
    moored: Vec<(Station, Spot, Spot)>,
    /// Where the traders and the patrols go.
    routes: Vec<travellers::Laid>,
    relief: Relief,
    /// How wide and how high the map is.
    size: Spot,
    /// Where one kind of ground turns into another, and where a town's surroundings do.
    edges: Drift,
}

impl Land {
    /// Puts every town in its place, and joins them by the roads.
    pub fn new(outline: Outline, heights: &Heights, scenery: &Scenery) -> Land {
        let mut relief = Relief::new(heights);
        let mut seats = site::seat(outline.sites);
        // The Atlas's own cliff goes around both halves of Waterfall. Here it runs between them, as its city has it.
        for s in &mut seats {
            if let Some(area) = s.above() {
                s.settle(&relief, scenery);
                relief.lift(
                    &area,
                    s.level + s.site.cliff.as_ref().map_or(0.0, |c| c.high),
                );
            }
        }
        for s in seats.iter_mut().filter(|s| s.site.cliff.is_none()) {
            s.settle(&relief, scenery);
        }
        let circles = ways::circles(&seats, outline.circles);
        let mut land = Land {
            seats,
            ways: vec![],
            lanes: vec![],
            rivers: vec![],
            circles,
            stops: vec![],
            built: vec![],
            moored: vec![],
            routes: vec![],
            relief,
            size: scenery.reach().map(|v| v * SCALE),
            edges: Drift::new("land/edges"),
        };
        let (lanes, roads): (Vec<Link>, Vec<Link>) =
            outline.links.into_iter().partition(|l| l.water);
        let lay = |land: &Land, l: &[Link]| {
            let courses = ways::courses(&land.seats, l, &land.circles, &land.stops);
            ways::lay(courses)
        };
        land.lanes = lay(&land, &lanes);
        let laid = outline.laid.as_ref();
        let found = laid.map_or_else(|| land.find_rivers(scenery), |l| l.rivers.clone());
        land.rivers = land.flow(scenery, &found);
        land.stops = land.settle(scenery, outline.stops);
        land.ways = lay(&land, &roads);
        land.ways.extend(land.ashore());
        if !laid.is_some_and(|l| land.lay_as(l)) {
            land.bridge(scenery);
            land.grade(scenery);
        }
        land.built = land.build(scenery, outline.goals);
        land.moored = land.moor();
        land.routes = land.routes(outline.routes);
        land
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

    /// Every lane of the Shared Boats.
    pub fn lanes(&self) -> &[Way] {
        &self.lanes
    }

    /// Every river that the map doesn't show.
    pub fn rivers_found(&self) -> &[Way] {
        &self.rivers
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
        let rivers = Near::new(&self.rivers, at, 24.0);
        let kind = self.watered(self.plain(scenery, about, at), &rivers, at);
        if !kind.wet() {
            return kind;
        }
        let ways = Near::new(&self.ways, at, grades::HEAP);
        self.heaped(kind, &ways, at, || self.uncut(scenery, about, at))
    }

    /// The same without the rivers.
    fn plain(&self, scenery: &Scenery, about: &[&Seat], at: Spot) -> Kind {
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

    /// Finds out where the roads go over water.
    fn bridge(&mut self, scenery: &Scenery) {
        /// How far apart two looks at the ground are, how far a bridge reaches over the shore, and how much dry land there
        /// has to be between two of them, in metres.
        const LOOK: f64 = 4.0;
        const OVER: f64 = 7.0;
        const DRY: f64 = 30.0;
        let mut ways = std::mem::take(&mut self.ways);
        for way in &mut ways {
            let mut found: Vec<[f64; 2]> = vec![];
            for n in 1..way.line.len() {
                let from = way.far[n - 1];
                // Most of them are far from any water.
                let map = way.line[n].map(|v| (v / SCALE / 2.0) as i64);
                let near = |(x, y)| atlas::is_wet(scenery.cell(map[0] + x, map[1] + y));
                let seats: Vec<&Seat> = self.about(way.line[n], 0.0).collect();
                let mut cells = (-2..=2).flat_map(|x| (-2..=2).map(move |y| (x, y)));
                let river = || self.rivers.iter().any(|r| r.near(way.line[n], 40.0));
                if seats.is_empty() && !cells.any(near) && !river() {
                    continue;
                }
                let many = ((way.far[n] - from) / LOOK).ceil() as usize;
                for k in 0..many {
                    let far = from + k as f64 * LOOK;
                    let (at, along) = way.at(far);
                    let wet = |side: f64| {
                        let at = [at[0] - along[1] * side, at[1] + along[0] * side];
                        self.wild(scenery, &seats, at).wet()
                    };
                    if ![-way.half, 0.0, way.half].into_iter().any(wet) {
                        continue;
                    }
                    let one = [far - OVER, far + LOOK + OVER].map(|v| v.clamp(0.0, way.long()));
                    match found.last_mut() {
                        Some(last) if one[0] - last[1] < DRY => last[1] = one[1],
                        _ => found.push(one),
                    }
                }
            }
            // In whole decimetres they take less room in an outline.
            let short = |v: f64| (v * 10.0).round() / 10.0;
            way.bridges = found.into_iter().map(|b| b.map(short)).collect();
        }
        self.ways = ways;
    }

    /// What one walks on at a spot.
    pub fn kind(&self, scenery: &Scenery, at: Spot) -> Kind {
        let about: Vec<&Seat> = self.about(at, 0.0).collect();
        let near = Near::new(&self.ways, at, 12.0);
        let wild = self.wild(scenery, &about, at);
        let wild = (self.built(at, 12.0)).fold(wild, |k, b| stops::trodden(b, at, k));
        self.paved(wild, &near, at).0
    }

    /// The same with the roads that come by, and whether that is a bridge.
    fn paved(&self, wild: Kind, near: &Near, at: Spot) -> (Kind, bool) {
        let Some((off, far, way)) = near.nearest(at) else {
            return (wild, false);
        };
        if off < way.half {
            let bridge = way.bridges.iter().any(|b| (b[0]..=b[1]).contains(&far));
            if bridge || wild.wet() {
                (Kind::Planks, bridge)
            } else {
                (way.kind, false)
            }
        } else if off < way.half + 1.0 && !wild.wet() && way.kind == Kind::Street {
            (Kind::Verge, false)
        } else {
            (wild, false)
        }
    }

    /// How high the ground is at a spot, in metres over the sea.
    pub fn height(&self, scenery: &Scenery, at: Spot) -> f64 {
        let about: Vec<&Seat> = self.about(at, 0.0).collect();
        let high = self.high(scenery, &about, at);
        (self.built(at, Built::REACH)).fold(high, |high, b| b.levels(at, high))
    }

    fn high(&self, scenery: &Scenery, about: &[&Seat], at: Spot) -> f64 {
        let ways = Near::new(&self.ways, at, grades::REACH);
        self.levelled(self.uncut(scenery, about, at), &ways, at)
    }

    /// How high it would be without any road.
    fn unpaved(&self, scenery: &Scenery, at: Spot) -> f64 {
        let about: Vec<&Seat> = self.about(at, 0.0).collect();
        self.uncut(scenery, &about, at)
    }

    fn uncut(&self, scenery: &Scenery, about: &[&Seat], at: Spot) -> f64 {
        let natural = self.relief.at(scenery, at);
        let seat = about.iter().min_by(|a, b| a.off(at).total_cmp(&b.off(at)));
        let high = seat.map_or(natural, |s| s.level_with(at, natural, &self.relief));
        self.valley(high, &Near::new(&self.rivers, at, rivers::REACH), at)
    }
}
