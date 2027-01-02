//! Raises a town: lays its ground, stands its buildings up, and remembers where each came from.

use crate::animals::Herd;
use crate::arena::{Guest, STADIUM, TRIAL_CENTER};
use crate::chart::Chart;
use crate::crossings::Route;
use crate::dice::Drift;
use crate::doors::{self, Door};
use crate::falls;
use crate::folk::{Outfit, Populace};
use crate::geometry::{V2, gap, inside, middle, nearest_on, walk};
use crate::ground::{Ground, Kind, distances};
use crate::guards::{self, Patrol};
use crate::line::{self, Line};
use crate::models::{self, Shape, Standing};
use crate::outside::Outside;
use crate::passage::Passage;
use crate::people::{Path, Person};
use crate::plan::Plan;
use crate::rooms::{self, Room};
use crate::roundies::{self, Beach};
use crate::solid::{Solid, Solids};
use crate::steps::{at_once, pause};
use crate::style::Style;
use crate::thing::{Building, Roof, Source, SourceId, Sprite, Stand, Thing, Wall};
use crate::{
    Dice, boats, cavern, city, insides, lamps, lookouts, outside, plants, quarters, schools,
    stings, terraces,
};
use atlas::{
    Creatures, Crowd, Folk, Front, Homes, Houses, Layout, Look, Looks, Origin, Part, Refused,
    Roster, Rows, Scenery, Shops, Sides, Surface, Things, View,
};
use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

/// What the Atlas says about the whole world, which every town is raised in.
#[derive(Debug, Clone)]
pub struct Country {
    /// What the ground is everywhere.
    pub scenery: Scenery,
    /// How each town looks.
    pub looks: Looks,
    /// The names of places and landmarks by their ids, for a layout that only has the id.
    pub names: HashMap<String, String>,
    /// What is inside of the great buildings.
    pub sides: Sides,
    /// How many walk and drive through a town.
    pub crowd: Crowd,
    /// How the towns build their houses.
    pub houses: Houses,
    /// What is inside of those without a name.
    pub homes: Homes,
    /// The kinds of shop.
    pub shops: Shops,
    /// What the Atlas stands where, by the id of the town or the floor.
    pub things: HashMap<String, Things>,
    /// What stands in rows along the roads.
    pub rows: Rows,
    /// The creatures that have a model.
    pub creatures: Creatures,
    /// Who lives where, and what they look like.
    pub folk: Folk,
    /// Whom one can know by name, and what everybody wears.
    pub roster: Roster,
    /// The models that are loaded, by their ids.
    pub models: HashMap<String, Arc<Shape>>,
    /// The towns on the side of a mountain, by their ids. Their level ground ends right behind what is built.
    pub steep: BTreeSet<String>,
}

/// A way out of a town, or a named spot in it.
#[derive(Debug, Clone, PartialEq)]
pub struct Mark {
    /// Its id in the layout.
    pub id: String,
    /// Its name, or its kind when it has none.
    pub name: String,
    /// Its kind.
    pub kind: String,
    /// Where one stands to be at it: always a spot one can walk to, when [`crate::check`] found nothing.
    pub at: V2,
    /// Where one begins who comes out of it, and what one looks at from there, when that isn't simply the way out.
    pub begin: Option<(V2, V2)>,
    /// Where it leads, for a way out: ids of places.
    pub leads: Vec<String>,
    /// Where it comes from.
    pub source: SourceId,
}

/// A piece of ground an item of the Atlas laid, kept so that a spot can say which item it belongs to.
#[derive(Debug, Clone)]
struct Laid {
    source: SourceId,
    kinds: [Kind; 3],
    points: Vec<V2>,
    /// Half the width of a line; an area has none.
    half: Option<f32>,
}

/// A raised town.
#[derive(Debug, Clone)]
pub struct Town {
    /// The place's id.
    pub id: String,
    /// Its name; a village without one yet has `None`.
    pub name: Option<String>,
    /// How its metres relate to the Atlas's numbers.
    pub plan: Plan,
    /// Is it inside a mountain, with a roof of rock over it?
    pub cave: bool,
    /// What one walks on.
    pub ground: Ground,
    /// Its hills. Most towns have none.
    pub hills: Vec<crate::Hill>,
    /// The cliff that it lies above and below.
    pub cliff: Option<crate::Cliff>,
    /// What stands on it.
    pub things: Vec<Thing>,
    /// The Atlas's models that stand in it, by the number in [`Stand::Model`].
    pub models: Vec<Standing>,
    /// What each kind of shop in it looks like, with the kind's id, by the number in [`Stand::Shop`].
    pub fronts: Vec<(String, Front)>,
    /// What one bumps into.
    pub solids: Solids,
    /// Named spots.
    pub spots: Vec<Mark>,
    /// The ways out.
    pub exits: Vec<Mark>,
    /// The ways between parts of the town that no street joins.
    pub passages: Vec<Passage>,
    /// The doors that one opens by hand.
    pub doors: Vec<Door>,
    /// The houses on a cliff that no way leads to on the map: the path to them is this engine's.
    pub led: Vec<SourceId>,
    /// What is behind the doors of the named houses.
    pub rooms: Vec<Room>,
    /// Is whoever walks here out on the land around it? Whoever moves them says so.
    pub out: bool,
    /// How the Atlas's plan of a castle's grounds lies in it.
    pub grounds: Option<Chart>,
    /// Where a visitor starts, and which way they look (0 is north, clockwise, in radians).
    pub start: (V2, f32),
    pub(crate) sources: Vec<Source>,
    laid: Vec<Laid>,
    country: SourceId,
    /// Where its people walk.
    pub(crate) paths: Vec<Path>,
    /// Around what its Sweet Stings fly.
    pub(crate) swarms: Vec<stings::Swarm>,
    /// The Woolies in its pastures.
    pub(crate) herds: Vec<Herd>,
    /// Its families of Bentis.
    pub(crate) bentis: Vec<crate::bentis::Family>,
    /// Where its big boats go.
    pub(crate) routes: Vec<Route>,
    /// Who stands in the water at its bar.
    pub(crate) bathers: Vec<Person>,
    /// Who stands somewhere by day, instead of walking.
    pub(crate) visitors: Vec<Person>,
    /// Who is at a tavern.
    pub(crate) regulars: Vec<crate::taverns::Regular>,
    /// The guards who stand somewhere at every hour.
    pub(crate) posts: Vec<Person>,
    /// The groups of them that walk the streets.
    pub(crate) patrols: Vec<Patrol>,
    /// Whom one can know by name.
    pub named: Vec<crate::Named>,
    /// Who lives here.
    pub(crate) folk: Populace,
    /// What is inside of its homes. Nothing where that isn't told, and then none of them opens.
    pub(crate) homes: Option<Arc<atlas::homes::Home>>,
    /// What they look like, by the number in [`crate::Guise::body`].
    pub outfits: Vec<Outfit>,
    /// The year, the month from 0, and the date, for those who are somewhere only for some days.
    pub date: [i32; 3],
    /// Which day it is. Patrols come by on one day and not on another.
    pub today: i64,
    /// Dice for whoever stands somewhere.
    pub(crate) names: Dice,
    /// Who comes to an arena.
    pub(crate) crowd: Vec<Guest>,
    /// Are they there in every season, and not only in summer?
    pub(crate) bathes_all_year: bool,
    /// Where White Roundies lie in winter.
    pub(crate) beaches: Vec<Beach>,
    /// The trees that nobody sees from a street.
    pub(crate) wood: Option<plants::Wood>,
    /// What is before the mountain that it lies in.
    pub(crate) outside: Option<Outside>,
    /// Its zip line.
    pub(crate) line: Option<Line>,
}

impl Town {
    /// Where a thing comes from.
    pub fn source(&self, id: SourceId) -> &Source {
        &self.sources[id as usize]
    }

    /// Which item of the Atlas laid the ground at a spot.
    pub fn laid_by(&self, p: V2) -> SourceId {
        let kind = self.ground.at(p[0], p[1]);
        let slack = self.ground.cell;
        self.laid
            .iter()
            .rev()
            .find(|l| {
                l.kinds.contains(&kind)
                    && match l.half {
                        None => inside(&l.points, p),
                        Some(r) => nearest_on(&l.points, p).is_some_and(|n| n.1 <= r + slack),
                    }
            })
            .map_or(self.country, |l| l.source)
    }

    /// Where one of its ways out comes to the edge of its ground.
    pub fn gate(&self, exit: &Mark) -> V2 {
        let g = &self.ground;
        let out = self.laid.iter().find(|l| {
            let source = self.source(l.source);
            source.rule == Some(ROAD_OUT) && source.item == exit.id
        });
        let high = [g.x0 + g.w as f32 * g.cell, g.z0 + g.h as f32 * g.cell];
        out.and_then(|l| l.points.last().copied())
            .unwrap_or_else(|| crate::geometry::over_the_edge(exit.at, [g.x0, g.z0], high))
    }

    /// Where one stands, and which way one looks, who comes here through `door`: from a place, by the road it lies on,
    /// or out of one of the town's own buildings, by the id of its spot.
    pub fn arrive(&self, door: &str) -> Option<(V2, f32)> {
        let facing = |from: V2, to: V2| (to[0] - from[0]).atan2(from[1] - to[1]);
        if let Some(e) = self
            .exits
            .iter()
            .find(|e| e.leads.iter().any(|l| l == door))
        {
            return Some((e.at, facing(e.at, self.start.0)));
        }
        let spot = self.spots.iter().find(|s| s.id == door)?;
        let house = self.things.iter().find(|t| t.source == spot.source);
        if let Some((from, sight)) = spot.begin {
            return Some((from, facing(from, sight)));
        }
        let yaw = house.map_or(self.start.1, |t| facing([t.x, t.z], spot.at));
        Some((spot.at, yaw))
    }

    /// Where one stands to look at one of the town's own spots, and which way: as far before it as the way is free, up
    /// to where all of it is in sight. A spot in the water is looked at from the nearest dry ground.
    pub fn visit(&self, id: &str) -> Option<(V2, f32)> {
        let spot = self.spots.iter().find(|s| s.id == id)?;
        let house = self.things.iter().find(|t| t.source == spot.source);
        if spot.begin.is_some() {
            return self.arrive(id);
        }
        let Some(house) = house else {
            // Nothing stands there to look at, so one looks at the town.
            let door = self.dry_near(spot.at);
            let start = self.start.0;
            let yaw = (start[0] - door[0]).atan2(door[1] - start[1]);
            return if door == spot.at {
                self.arrive(id)
            } else {
                Some((door, yaw))
            };
        };
        self.before(spot.at, house)
    }

    /// Where one stands to look at the building that comes from a source, whether it is one of the town's spots or not.
    pub fn see(&self, source: SourceId) -> Option<(V2, f32)> {
        if let Some(spot) = self.spots.iter().find(|s| s.source == source) {
            return self.visit(&spot.id);
        }
        let house = self.things.iter().find(|t| t.source == source)?;
        self.before([house.x, house.z], house)
    }

    /// Can one stand there?
    fn free(&self, p: V2) -> bool {
        self.ground.at(p[0], p[1]).walkable() && self.solids.clear(p, BODY)
    }

    /// As far before a house as the way is free, starting `from` its door or the dry ground nearest to that.
    fn before(&self, from: V2, house: &Thing) -> Option<(V2, f32)> {
        const LEAST: f32 = 12.0;
        const MOST: f32 = 45.0;
        /// How far to either side of straight ahead, in degrees: the straightest first.
        const FAN: [f32; 9] = [0.0, 15.0, -15.0, 30.0, -30.0, 45.0, -45.0, 60.0, -60.0];
        let door = self.dry_near(from);
        let straight = (door[0] - house.x).atan2(house.z - door[1]);
        let want = (house.w.max(house.d) * 0.8 + house.high).clamp(LEAST, MOST);
        let walk = |turn: f32| {
            let (sin, cos) = (straight + turn.to_radians()).sin_cos();
            let mut far = 0.0;
            while far < want
                && self.free([door[0] + sin * (far + 1.0), door[1] - cos * (far + 1.0)])
            {
                far += 1.0;
            }
            (far, [door[0] + sin * far, door[1] - cos * far])
        };
        // Going aside has to be worth it: two metres farther for every step of the fan.
        let (_, at) = FAN
            .iter()
            .map(|turn| {
                let (far, at) = walk(*turn);
                (far - turn.abs() / 15.0 * 2.0, at)
            })
            .reduce(|best, next| if next.0 > best.0 { next } else { best })?;
        Some((at, (house.x - at[0]).atan2(at[1] - house.z)))
    }

    /// The nearest place to `p` that one can stand on, looking outwards in rings: `p` itself, when that will do.
    fn dry_near(&self, p: V2) -> V2 {
        self.near(p, |q| self.free(q))
    }

    /// The nearest place under the open sky where something that flies can set somebody down.
    pub fn landing(&self, p: V2) -> V2 {
        self.near(p, |q| {
            self.open_sky(q) && self.room_at(q).is_none() && self.free(q)
        })
    }

    fn near(&self, p: V2, good: impl Fn(V2) -> bool) -> V2 {
        const RINGS: u16 = 300;
        if good(p) {
            return p;
        }
        let near = (1..=RINGS).find_map(|ring| {
            let far = f32::from(ring) * 1.5;
            (0..32u16)
                .map(|n| f32::from(n) * std::f32::consts::TAU / 32.0)
                .map(|a| [p[0] + a.sin() * far, p[1] - a.cos() * far])
                .find(|q| good(*q))
        });
        near.unwrap_or(p)
    }

    /// The file a source is in.
    pub fn file(&self, id: SourceId) -> String {
        if let Some(file) = &self.source(id).file {
            return file.to_string();
        }
        match self.source(id).part {
            Some(_) => format!("drafts/layouts/{}.json", self.id),
            None => "drafts/scenery.json".into(),
        }
    }
}

/// What a town is raised with, while it is being raised.
pub(crate) struct Raising<'a> {
    pub layout: &'a Layout,
    pub look: Look,
    pub looks: &'a Looks,
    pub names: &'a HashMap<String, String>,
    pub sides: &'a Sides,
    pub(crate) habits: Style,
    pub plan: Plan,
    pub ground: Ground,
    pub things: Vec<Thing>,
    pub(crate) country: &'a Country,
    pub(crate) models: Vec<Standing>,
    pub(crate) fronts: Vec<(String, Front)>,
    /// What one bumps into in them.
    pub(crate) bodies: Vec<Solid>,
    pub roofs: Vec<Roof>,
    pub(crate) sources: Vec<Source>,
    laid: Vec<Laid>,
    /// Every street, dock and lane: its id, its line and half its width.
    pub streets: Vec<Street>,
    pub passages: Vec<Passage>,
    pub doors: Vec<Door>,
    pub(crate) led: Vec<SourceId>,
    /// The Woolies in its pastures.
    pub(crate) herds: Vec<Herd>,
    pub(crate) routes: Vec<Route>,
    pub(crate) bathers: Vec<Person>,
    pub(crate) visitors: Vec<Person>,
    pub(crate) regulars: Vec<crate::taverns::Regular>,
    pub(crate) posts: Vec<Person>,
    pub(crate) crowd: Vec<Guest>,
    /// Are they there in every season, and not only in summer?
    pub(crate) bathes_all_year: bool,
    pub(crate) outside: Option<Outside>,
    pub(crate) line: Option<Line>,
    pub(crate) hills: Vec<crate::Hill>,
    /// Its cliff: `falls.rs`.
    pub(crate) cliff: Option<crate::Cliff>,
    /// Ground that no house may take, and how far around it.
    pub(crate) kept: Vec<(V2, f32)>,
}

/// A street in metres.
#[derive(Debug, Clone)]
pub(crate) struct Street {
    pub id: String,
    pub kind: String,
    pub line: Vec<V2>,
    pub half: f32,
    pub surface: Option<Surface>,
    /// How far to either side of its middle something stands there all the way, like the lamps of Sanbi. Mostly 0.
    pub middle: f32,
    pub source: SourceId,
}

/// How far from the middle of Forway's palace its yard ends, in metres.
const PALACE_YARD: f32 = 54.0;
/// How far around its layout a town's ground is laid.
const AROUND_VILLAGE: f32 = 130.0;
const AROUND_CITY: f32 = 260.0;
/// How far around what is built in a town on the side of a mountain. Whatever is level there juts out of the slope.
const AROUND_ON_A_SLOPE: f32 = 60.0;
/// No side of a ground raster is longer: a texture of 4096 is the most every phone can hold.
const MOST_CELLS: f32 = 4096.0;
/// A large city has larger cells, so that it takes little memory and a phone raises it quickly. They grow until its ground
/// is this many cells long, but not past the size where a street is no longer a street.
const ENOUGH_CELLS: f32 = 2560.0;
const LARGEST_CELL: f32 = 2.0;

/// How many rows of a ground raster are gone through before a pause.
pub(crate) const AT_A_TIME: usize = 32;

/// Why a road reaches farther than the Atlas draws it.
const ROAD_OUT: &str = "a road goes on to the edge of the ground";

/// Raises a town.
pub fn raise(layout: &Layout, view: Option<&View>, country: &Country) -> Result<Town, Refused> {
    at_once(in_steps(layout, view, country))
}

/// The same, with a pause now and then: [`crate::Rising`].
pub(crate) async fn in_steps(
    layout: &Layout,
    view: Option<&View>,
    country: &Country,
) -> Result<Town, Refused> {
    let plan = Plan::new(layout, view)?;
    let village = plan.is_village();
    let [x0, y0, x1, y1] = layout.frame.bounds;
    let (low, high) = (plan.ground([x0, y0]), plan.ground([x1, y1]));
    let around = if village { AROUND_VILLAGE } else { AROUND_CITY };
    let mut low = [low[0] - around, low[1] - around];
    let mut high = [high[0] + around, high[1] + around];
    if country.steep.contains(&layout.id) {
        let mut built = layout.items().flat_map(|i| i.2).map(|p| plan.ground(*p));
        if let Some(first) = built.next() {
            let (least, most) = built.fold((first, first), |(a, b), p| {
                (
                    [0, 1].map(|i| a[i].min(p[i])),
                    [0, 1].map(|i| b[i].max(p[i])),
                )
            });
            low = [0, 1].map(|i| low[i].max(least[i] - AROUND_ON_A_SLOPE));
            high = [0, 1].map(|i| high[i].min(most[i] + AROUND_ON_A_SLOPE));
        }
    }
    if let Some(t) = &plan.terraces {
        let far = t.reach() + 12.0;
        (low, high) = ([-far, -far], [far, far]);
    }
    let look = country.looks.of(&layout.id);
    if look.cave
        && let Some(gate) = cavern::door(&country.sides, &layout.id, &plan)
    {
        // Before the mountain one can go farther.
        let into = cavern::inward(gate);
        for i in 0..2 {
            low[i] -= outside::FARTHER * into[i].max(0.0);
            high[i] += outside::FARTHER * (-into[i]).max(0.0);
        }
    }
    let long = (high[0] - low[0]).max(high[1] - low[1]);
    let cell = (if village { 0.75 } else { 1.0f32 })
        .max((long / (ENOUGH_CELLS - 1.0)).min(LARGEST_CELL))
        .max(long / (MOST_CELLS - 1.0));

    let mut roofs: Vec<Roof> = look.roofs.iter().filter_map(|r| Roof::named(r)).collect();
    if roofs.is_empty() {
        roofs = vec![Roof::Blue, Roof::Brown, Roof::Slate];
    }
    let habits = Style::of(&country.houses, layout, &plan);
    // How a town builds comes before how its picture on the map is painted.
    if !habits.roofs.is_empty() {
        roofs = habits.roofs.clone();
    }
    let mut r = Raising {
        layout,
        look,
        looks: &country.looks,
        names: &country.names,
        sides: &country.sides,
        habits,
        plan,
        ground: Ground::new(low, high, cell),
        things: Vec::new(),
        country,
        models: Vec::new(),
        fronts: Vec::new(),
        bodies: Vec::new(),
        roofs,
        sources: Vec::new(),
        laid: Vec::new(),
        streets: Vec::new(),
        passages: Vec::new(),
        doors: Vec::new(),
        led: Vec::new(),
        herds: Vec::new(),
        kept: Vec::new(),
        routes: Vec::new(),
        bathers: Vec::new(),
        visitors: Vec::new(),
        regulars: Vec::new(),
        posts: Vec::new(),
        crowd: Vec::new(),
        bathes_all_year: false,
        outside: None,
        line: None,
        hills: Vec::new(),
        cliff: None,
    };
    let from_map = r.rule(
        None,
        "country",
        "the country around the town",
        "read off the world map",
    );
    let mut spots = vec![];
    if let Some(t) = &plan.terraces {
        spots = terraces::cut(&mut r, t);
        r.pave_streets().await;
    } else {
        r.lay_country(&country.scenery).await;
        r.lay_water().await;
        r.lay_streets().await;
        pause().await;
        r.roads_out();
        r.stand_buildings();
    }
    pause().await;
    spots.extend(r.stand_places());
    pause().await;
    r.level_yards();
    falls::raise(&mut r, &mut spots);
    pause().await;
    if plan.terraces.is_none() {
        let landings = boats::join(&mut r, &mut spots).await;
        spots.extend(landings);
    }
    line::hang(&mut r);
    if !village {
        city::fill(&mut r).await;
        quarters::pave(&mut r);
        pause().await;
        lamps::light(&mut r, &mut spots).await;
    }
    pause().await;
    stings::grow(&mut r);
    pause().await;
    let mut wood = None;
    if r.look.cave {
        cavern::close(&mut r, &mut spots);
    } else {
        wood = Some(plants::plant(&mut r, &spots).await);
    }
    if let Some(t) = &plan.terraces {
        terraces::crown(&mut r, t);
    }
    pause().await;
    let mut town = r.finish(spots, from_map).await;
    town.wood = wood;
    pause().await;
    town.acquaint(country);
    Ok(town)
}

impl Raising<'_> {
    pub(crate) fn village(&self) -> bool {
        self.plan.is_village()
    }

    fn metres(&self, points: &[atlas::Point]) -> Vec<V2> {
        points.iter().map(|p| self.plan.ground(*p)).collect()
    }

    pub(crate) fn dice(&self, item: &str) -> Dice {
        Dice::new(&format!("{}/{item}", self.layout.id))
    }

    pub(crate) fn add_source(&mut self, source: Source) -> SourceId {
        self.sources.push(source);
        self.sources.len() as SourceId - 1
    }

    /// A source for something this engine makes by a rule of its own.
    pub(crate) fn rule(
        &mut self,
        part: Option<Part>,
        item: &str,
        label: &str,
        rule: &'static str,
    ) -> SourceId {
        self.add_source(Source {
            part,
            item: item.into(),
            label: label.into(),
            origin: Origin::default(),
            rule: Some(rule),
            file: None,
        })
    }

    pub(crate) fn source_of(&self, id: SourceId) -> Source {
        self.sources[id as usize].clone()
    }

    /// A source for what the Atlas shows on a second view of the place.
    pub(crate) fn item_of_side(&mut self, view: &str, label: &str) -> SourceId {
        let side = self.sides.side(view);
        self.add_source(Source {
            part: None,
            item: view.into(),
            label: label.into(),
            origin: Origin {
                line: side.map_or(0, |s| s.line),
                basis: String::new(),
                source: side.map(|s| s.source.clone()).unwrap_or_default(),
            },
            rule: Some("how large it is, and how far apart things stand"),
            file: Some("drafts/sides.json".into()),
        })
    }

    pub(crate) fn item(
        &mut self,
        part: Part,
        id: &str,
        kind: &str,
        name: Option<&str>,
        o: &Origin,
    ) -> SourceId {
        self.add_source(Source {
            part: Some(part),
            item: id.into(),
            label: name.map_or_else(|| kind.into(), |n| format!("{n} ({kind})")),
            origin: o.clone(),
            rule: None,
            file: None,
        })
    }

    /// The dry ground of this place, for where the map has water and the layout has houses.
    fn home_ground(&self) -> Kind {
        if let Some(l) = self.look.ground.as_deref().and_then(|g| g.bytes().next()) {
            return Kind::of_letter(l);
        }
        match self.look.land.as_deref().unwrap_or("forest") {
            "plains" | "highland" | "mountain" => Kind::Grass,
            "desert" => Kind::Desert,
            "snow" => Kind::Snow,
            "ash" => Kind::Ash,
            _ => Kind::Forest,
        }
    }

    async fn lay_country(&mut self, scenery: &Scenery) {
        let mut swapped: Vec<u8> = (0..=255).collect();
        for (from, to) in &self.look.swap {
            if let (Some(from), Some(to)) = (from.bytes().next(), to.bytes().next()) {
                swapped[usize::from(from)] = to;
            }
        }
        let swap = |letter: u8| swapped[usize::from(letter)];
        // The map's cells are many metres wide here, so their borders wander a little instead of running straight.
        let far = if self.village() { 16.0 } else { 30.0 };
        let wander = Drift::new(&format!("{}/edges", self.layout.id));
        let g = &mut self.ground;
        let (x0, z0, cell) = (g.x0, g.z0, g.cell);
        let kind = |i: usize, j: usize| {
            let x = x0 + (i as f32 + 0.5) * cell;
            let z = z0 + (j as f32 + 0.5) * cell;
            let [u, v] = wander.at(x, z, far * 1.7);
            let spot = [x + (u - 0.5) * far, z + (v - 0.5) * far];
            Kind::of_letter(swap(scenery.at(self.plan.country(spot))))
        };
        // Most of a country is the same for many metres. Only a block whose corners differ is looked at cell by cell.
        const BLOCK: usize = 6;
        let (across, down) = (g.w.div_ceil(BLOCK) + 1, g.h.div_ceil(BLOCK) + 1);
        let mut corners: Vec<Kind> = Vec::with_capacity(across * down);
        for j in 0..down {
            if j.is_multiple_of(AT_A_TIME) {
                pause().await;
            }
            corners.extend((0..across).map(|i| kind(i * BLOCK, j * BLOCK)));
        }
        for j in 0..g.h {
            if j.is_multiple_of(AT_A_TIME) {
                pause().await;
            }
            for i in 0..g.w {
                let n = j / BLOCK * across + i / BLOCK;
                let k = corners[n];
                let same = [n + 1, n + across, n + across + 1]
                    .iter()
                    .all(|m| corners[*m] == k);
                g.kinds[j * g.w + i] = if same { k } else { kind(i, j) };
            }
        }
    }

    /// The water a layout draws, where the world map is too coarse to have it, and dry ground where people live.
    async fn lay_water(&mut self) {
        let layout = self.layout;
        let home = self.home_ground();
        let kinds = |k: &'static [&'static str]| {
            layout
                .ground
                .iter()
                .filter(move |s| k.contains(&s.kind.as_str()))
        };
        let is_line = |s: &atlas::Shape| !s.closed || s.points.len() < 3;
        let lakes: Vec<_> = kinds(&["water"]).filter(|s| !is_line(s)).collect();
        let own_sea = match self.look.sea.as_deref() {
            Some(s) => s == "layout",
            None => self.village() && !lakes.is_empty(),
        };
        if own_sea && !lakes.is_empty() {
            self.join_seas(&lakes).await;
        }
        for s in kinds(&["water", "river"]) {
            let source = self.item(Part::Ground, &s.id, &s.kind, s.name.as_deref(), &s.origin);
            let points = self.metres(&s.points);
            if is_line(s) || s.kind == "river" && s.width.is_some() {
                let half = s.width.map_or(5.0, |w| w as f32 / 2.0).max(1.5);
                self.lay_line(source, &points, half, Kind::Water, &|_| true);
            } else {
                if !own_sea {
                    self.lay_area(source, &points, Kind::Water, &|k| !k.wet());
                }
                let foul = self.looks.drawn_as(&layout.id, &s.id) == Some("sewage");
                let kind = if foul { Kind::Sewage } else { Kind::Water };
                self.keep(source, points, None, kind);
            }
        }
        for s in layout.ways.iter().filter(|w| w.kind == "canal") {
            let source = self.item(Part::Ways, &s.id, &s.kind, s.name.as_deref(), &s.origin);
            let half = s.width.map_or(4.0, |w| w as f32 / 2.0).max(1.5);
            let points = self.metres(&s.points);
            self.lay_line(source, &points, half, Kind::Water, &|_| true);
        }
        for s in kinds(&["island"]) {
            let source = self.item(Part::Ground, &s.id, &s.kind, s.name.as_deref(), &s.origin);
            let points = self.metres(&s.points);
            self.lay_area(source, &points, home, &|k| k.wet());
        }
        self.dry_where_people_live(home);
        self.lay_shore().await;
        for s in lakes {
            if self.looks.drawn_as(&layout.id, &s.id) == Some("sewage") {
                self.foul(&self.metres(&s.points));
            }
        }
    }

    /// Inside its border a village's own shoreline counts, outside it the world map's, and in between one turns into
    /// the other, so no straight edge shows where the layout ends.
    async fn join_seas(&mut self, lakes: &[&atlas::Shape]) {
        const CAP: f32 = 32.0;
        const BLEND: f32 = 56.0;
        let g = &self.ground;
        let mut own = Ground {
            kinds: vec![Kind::Grass; g.kinds.len()],
            ..g.clone()
        };
        for s in lakes {
            own.area(&self.metres(&s.points), &|_| Some(Kind::Water));
            pause().await;
        }
        // How deep inside the water a spot is; outside it, how far from the water, below zero. Only the band where the two
        // seas turn into each other asks for it, so in a large city every fourth cell each way is enough.
        let step = if g.kinds.len() > 2_000_000 { 4 } else { 1 };
        let (across, down) = (g.w.div_ceil(step), g.h.div_ceil(step));
        let depth = async |of: &Ground| -> Vec<f32> {
            let at = |n: usize| {
                let (x, y) = (n % across * step + step / 2, n / across * step + step / 2);
                of.kinds[y.min(of.h - 1) * of.w + x.min(of.w - 1)].wet()
            };
            let cell = of.cell * step as f32;
            let to_dry = distances(|n| !at(n), across, down, cell).await;
            let to_wet = distances(at, across, down, cell).await;
            pause().await;
            to_dry
                .iter()
                .zip(&to_wet)
                .map(|(a, b)| a.min(CAP) - b.min(CAP))
                .collect()
        };
        let (drawn, mapped) = (depth(&own).await, depth(g).await);
        let sample = |of: &[f32], x: usize, y: usize| {
            let part = |v: usize, most: usize| {
                let v = ((v as f32 + 0.5) / step as f32 - 0.5).clamp(0.0, most as f32 - 1.0);
                (v as usize, (v as usize + 1).min(most - 1), v.fract())
            };
            let ((x0, x1, u), (y0, y1, v)) = (part(x, across), part(y, down));
            let row =
                |y: usize| of[y * across + x0] + (of[y * across + x1] - of[y * across + x0]) * u;
            row(y0) + (row(y1) - row(y0)) * v
        };
        let [x0, y0, x1, y1] = self.layout.frame.bounds;
        let (low, high) = (self.plan.ground([x0, y0]), self.plan.ground([x1, y1]));
        let home = self.home_ground();
        for i in 0..self.ground.kinds.len() {
            if i.is_multiple_of(self.ground.w * AT_A_TIME) {
                pause().await;
            }
            let [x, z] = self.ground.spot(i);
            let deep = (x - low[0])
                .min(high[0] - x)
                .min(z - low[1])
                .min(high[1] - z);
            let k = ((deep - 3.0) / BLEND).clamp(0.0, 1.0);
            let wet = if k <= 0.0 {
                continue;
            } else if k >= 1.0 {
                own.kinds[i].wet()
            } else {
                let (u, v) = (i % self.ground.w, i / self.ground.w);
                sample(&drawn, u, v) * k + sample(&mapped, u, v) * (1.0 - k) > 0.0
            };
            let kind = &mut self.ground.kinds[i];
            if wet != kind.wet() {
                *kind = if wet { Kind::Water } else { home };
            }
        }
    }

    fn dry_where_people_live(&mut self, home: Kind) {
        if !self.village() {
            return;
        }
        let dry = |k: Kind| k.wet().then_some(home);
        for b in &self.layout.buildings {
            if b.kind != "stilt-house" {
                let m = middle(&self.metres(&b.points));
                self.ground.round(m, 11.0, &dry);
            }
        }
        for w in &self.layout.ways {
            if matches!(w.kind.as_str(), "street" | "main-road" | "quay" | "lane") {
                let line = self.metres(&w.points);
                self.ground
                    .line(&line, w.width.map_or(3.0, |v| v as f32 / 2.0) + 4.0, &dry);
            }
        }
    }

    /// A strip of sand, reeds or ice where the land meets the water.
    async fn lay_shore(&mut self) {
        let wide: f32 = if self.village() { 3.0 } else { 5.0 };
        let g = &mut self.ground;
        let (w, h) = (g.w, g.h);
        let reach = (wide / g.cell) as usize;
        let near = |a: usize, b: usize| (a.abs_diff(b) as f32 * g.cell).powi(2);
        // Only the water's edge matters, and that is a small part of a large city.
        let wet: Vec<bool> = g.kinds.iter().map(|k| k.wet()).collect();
        for y in 0..h {
            if y.is_multiple_of(AT_A_TIME) {
                pause().await;
            }
            let row = &wet[y * w..(y + 1) * w];
            for x in 0..w {
                if !row[x]
                    || (x == 0 || row[x - 1])
                        && (x + 1 == w || row[x + 1])
                        && (y == 0 || wet[(y - 1) * w + x])
                        && (y + 1 == h || wet[(y + 1) * w + x])
                {
                    continue;
                }
                for v in y.saturating_sub(reach)..=(y + reach).min(h - 1) {
                    for u in x.saturating_sub(reach)..=(x + reach).min(w - 1) {
                        let i = v * w + u;
                        if !wet[i]
                            && g.kinds[i].walkable()
                            && near(u, x) + near(v, y) <= wide * wide
                        {
                            g.kinds[i] = Kind::Shore;
                        }
                    }
                }
            }
        }
    }

    fn keep(&mut self, source: SourceId, points: Vec<V2>, half: Option<f32>, kind: Kind) {
        let kinds = match kind {
            Kind::Street | Kind::Cobble | Kind::Lane | Kind::Planks => {
                [kind, Kind::Planks, Kind::Verge]
            }
            _ => [kind; 3],
        };
        self.laid.push(Laid {
            source,
            kinds,
            points,
            half,
        });
    }

    pub(crate) fn lay_area(
        &mut self,
        source: SourceId,
        area: &[V2],
        kind: Kind,
        on: &impl Fn(Kind) -> bool,
    ) {
        self.ground.area(area, &|k| on(k).then_some(kind));
        self.keep(source, area.to_vec(), None, kind);
    }

    pub(crate) fn lay_line(
        &mut self,
        source: SourceId,
        line: &[V2],
        half: f32,
        kind: Kind,
        on: &impl Fn(Kind) -> bool,
    ) {
        self.ground.line(line, half, &|k| on(k).then_some(kind));
        self.keep(source, line.to_vec(), Some(half), kind);
    }

    /// The same, where not everything becomes the same kind.
    fn lay_line_as(
        &mut self,
        source: SourceId,
        line: &[V2],
        half: f32,
        kind: Kind,
        change: &impl Fn(Kind) -> Option<Kind>,
    ) {
        self.ground.line(line, half, change);
        self.keep(source, line.to_vec(), Some(half), kind);
    }

    /// The world map draws a cliff with a broad brush, and a village can lie right on one. Its houses stand on level
    /// ground, so there the rock is flat enough to walk on. A house that is farther from the walkable ground than that
    /// gets a path to it, and is noted, because the map doesn't say how one gets there.
    fn level_yards(&mut self) {
        /// How far around a house, in metres: as far as the street before it.
        const YARD: f32 = 12.0;
        /// Half the width of a path.
        const PATH: f32 = 2.0;
        const MOST: u16 = 200;
        let half = |t: &Thing| t.w.hypot(t.d) / 2.0 + YARD;
        let on_cliff = |t: &&Thing| match t.stand {
            Stand::Building(_) | Stand::Lighthouse => self.ground.at(t.x, t.z) == Kind::Cliff,
            // The bathhouses lay their own ground, and a way to it.
            Stand::Sight(s) if s.in_baths() => false,
            // A name over a door has no ground of its own.
            Stand::Sight(crate::sights::Sight::Board { .. }) => false,
            // A geyser has its own pond under it, so what counts is the ground around that.
            Stand::Sight(_) => (0..16u8).any(|n| {
                let (s, c) = (f32::from(n) / 16.0 * std::f32::consts::TAU).sin_cos();
                let far = half(t);
                self.ground.at(t.x + s * far, t.z + c * far) == Kind::Cliff
            }),
            _ => false,
        };
        let near = |at: V2, least: u16| {
            (least..=MOST).map(f32::from).find_map(|far| {
                let mut around = (0..64u16).map(|n| f32::from(n) * std::f32::consts::TAU / 64.0);
                around.find_map(|a| {
                    let p = [at[0] + a.sin() * far, at[1] - a.cos() * far];
                    self.ground.at(p[0], p[1]).walkable().then_some((far, p))
                })
            })
        };
        let yards: Vec<_> = self
            .things
            .iter()
            .filter(on_cliff)
            .map(|t| {
                let at = [t.x, t.z];
                let sight = matches!(t.stand, Stand::Sight(_));
                let least = if sight { half(t) as u16 + 1 } else { 1 };
                (t.source, at, half(t), near(at, least))
            })
            .collect();
        if yards.is_empty() {
            return;
        }
        let source = self.rule(
            None,
            "yard",
            "the ground around a house on a cliff",
            "level rock, because a house stands on it",
        );
        let cliff = |k| k == Kind::Cliff;
        for (house, at, half, near) in yards {
            let spot = [at, [at[0] + 0.1, at[1]]];
            self.lay_line(source, &spot, half, Kind::Rock, &cliff);
            if let Some((far, to)) = near
                && far > half
            {
                self.lay_line(source, &[at, to], PATH, Kind::Rock, &cliff);
                self.led.push(house);
            }
        }
    }

    async fn lay_streets(&mut self) {
        let layout = self.layout;
        for s in &layout.districts {
            if s.kind == "field" {
                pause().await;
                let source = self.item(
                    Part::Districts,
                    &s.id,
                    &s.kind,
                    s.name.as_deref(),
                    &s.origin,
                );
                let area = self.metres(&s.points);
                self.lay_area(source, &area, Kind::Field, &|k| !k.wet());
            }
        }
        for s in layout.districts.iter().filter(|s| s.kind == "level") {
            // Waterfall lies on bare rock, above and below a cliff. Where the Atlas draws the city, one can walk.
            let name = s.name.as_deref();
            pause().await;
            let source = self.item(Part::Districts, &s.id, &s.kind, name, &s.origin);
            let area = self.metres(&s.points);
            self.lay_area(source, &area, Kind::Rock, &|k| k == Kind::Cliff);
        }
        for s in &layout.ground {
            let kind = match s.kind.as_str() {
                "green" => Kind::Green,
                "courtyard" => Kind::Paving,
                _ => continue,
            };
            pause().await;
            let source = self.item(Part::Ground, &s.id, &s.kind, s.name.as_deref(), &s.origin);
            let area = self.metres(&s.points);
            self.lay_area(source, &area, kind, &|k| !k.wet());
        }
        for w in &layout.ways {
            if matches!(w.kind.as_str(), "canal" | "elevator") {
                continue;
            }
            pause().await;
            let source = self.item(Part::Ways, &w.id, &w.kind, w.name.as_deref(), &w.origin);
            let usual = match w.kind.as_str() {
                "main-street" | "main-road" => 4.5,
                "ring-road" => 4.0,
                "street" | "quay" => 3.0,
                "dock" | "bridge" | "boardwalk" => 2.0,
                _ => 1.4,
            };
            let mut line = self.metres(&w.points);
            if w.closed && line.len() > 2 {
                line.push(line[0]);
            }
            self.streets.push(Street {
                id: w.id.clone(),
                kind: w.kind.clone(),
                line,
                half: w.width.map_or(usual, |v| (v as f32 / 2.0).max(1.2)),
                surface: w.surface,
                middle: 0.0,
                source,
            });
        }
        pause().await;
        self.streets_to_the_palace();
        cavern::pathways(self);
        self.pave_streets().await;
    }

    async fn pave_streets(&mut self) {
        // Edges first, then the lanes, then the streets, so the wider road always runs through.
        let mut streets = self.streets.clone();
        let edge = if self.village() { 1.0 } else { 3.0 };
        let beside = if self.village() {
            Kind::Verge
        } else {
            Kind::Floor
        };
        for s in streets.iter().filter(|s| s.is_street()) {
            pause().await;
            self.ground
                .line(&s.line, s.half + edge, &|k| (!k.wet()).then_some(beside));
        }
        streets.sort_by(|a, b| a.half.total_cmp(&b.half).then_with(|| a.id.cmp(&b.id)));
        let bridges = self.look.bridges != Some(false);
        for s in &streets {
            pause().await;
            let deck = matches!(s.kind.as_str(), "dock" | "bridge" | "boardwalk");
            let kind = if s.surface == Some(Surface::Cobblestone) {
                Kind::Cobble
            } else if s.is_street() {
                Kind::Street
            } else {
                Kind::Lane
            };
            self.ground.line(&s.line, s.half, &|k| {
                if deck || k == Kind::Planks {
                    Some(Kind::Planks)
                } else if !k.wet() {
                    Some(kind)
                } else {
                    bridges.then_some(Kind::Planks)
                }
            });
            let kind = if deck { Kind::Planks } else { kind };
            self.keep(s.source, s.line.clone(), Some(s.half + edge), kind);
        }
    }

    /// A road doesn't end where its layout does: it goes on, straight ahead, to the edge of the ground, and from there the
    /// land has it.
    fn roads_out(&mut self) {
        let g = &self.ground;
        let [low, high] = [
            [g.x0, g.z0],
            [g.x0 + g.w as f32 * g.cell, g.z0 + g.h as f32 * g.cell],
        ];
        let layout = self.layout;
        for e in &layout.exits {
            let half = match e.kind.as_str() {
                "road" => 3.0,
                "trail" | "lane" => 1.4,
                _ => continue,
            };
            if self.look.cave {
                continue;
            }
            let at = self.plan.ground(e.at);
            let to = crate::geometry::over_the_edge(at, low, high);
            let source = self.item(Part::Exits, &e.id, &e.kind, None, &e.origin);
            let mut source = self.source_of(source);
            source.rule = Some(ROAD_OUT);
            let source = self.add_source(source);
            let kind = if e.kind == "road" {
                Kind::Street
            } else {
                Kind::Lane
            };
            // Also where the Atlas's picture of the town has no bridges: one has to get away from here.
            let over = |k: Kind| match k {
                Kind::Street | Kind::Cobble | Kind::Planks => None,
                k if k.wet() => Some(Kind::Planks),
                _ => Some(kind),
            };
            if kind == Kind::Street {
                let beside = |k: Kind| (k.country() && !k.wet()).then_some(Kind::Verge);
                self.ground.line(&[at, to], half + 1.0, &beside);
            }
            self.lay_line_as(source, &[at, to], half, kind, &over);
        }
    }

    /// On the Atlas's picture Forway's streets run up to the yard of its palace. The palace there is drawn many times too
    /// large, so in metres they would end in an empty field around it. Here they go on until they meet the yard.
    fn streets_to_the_palace(&mut self) {
        const REACH: f32 = 700.0;
        let id = &self.layout.id;
        let drawn = |p: &&atlas::Spot| self.looks.drawn_as(id, &p.id) == Some("palace");
        let Some(palace) = self.layout.places.iter().find(drawn) else {
            return;
        };
        let palace = self.plan.ground(palace.at);
        for s in self.streets.iter_mut().filter(|s| s.kind != "ring-road") {
            let (Some(first), Some(last)) = (s.line.first().copied(), s.line.last().copied())
            else {
                continue;
            };
            let end = if gap(first, palace) < gap(last, palace) {
                first
            } else {
                last
            };
            let far = gap(end, palace);
            if !(PALACE_YARD..REACH).contains(&far) {
                continue;
            }
            let meets = [0, 1].map(|i| palace[i] + (end[i] - palace[i]) / far * PALACE_YARD);
            if end == first {
                s.line.insert(0, meets);
            } else {
                s.line.push(meets);
            }
        }
    }

    /// The nearest spot of a street, and the way it runs there.
    pub(crate) fn nearest_street(&self, p: V2) -> Option<(V2, f32, V2)> {
        self.streets
            .iter()
            .filter(|s| s.is_street() || self.village())
            .filter_map(|s| nearest_on(&s.line, p).map(|n| (n.0, n.1 - s.half, n.2)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// Where the boats of the world map land in a town without a street, like Cruro. In every other town they leave from
    /// the end of a street.
    pub(crate) fn landings(&self) -> impl Iterator<Item = V2> {
        let gates = self.layout.gates.iter();
        let docks = gates.filter(|g| self.streets.is_empty() && g.kind == "dock");
        docks.map(|g| self.plan.ground(g.at))
    }

    /// The nearest of them.
    fn nearest_landing(&self, p: V2) -> Option<V2> {
        self.landings()
            .min_by(|a, b| gap(*a, p).total_cmp(&gap(*b, p)))
    }

    /// Has a house of this town a fost lamp beside its door?
    pub(crate) fn door_lamps(&self) -> bool {
        !self.habits.fire
    }

    pub(crate) fn wall(&self, dice: &mut Dice) -> Wall {
        if !self.habits.walls.is_empty() {
            return *dice.pick(&self.habits.walls);
        }
        if self.look.walls.is_empty() {
            return if dice.chance(0.7) {
                Wall::White
            } else {
                Wall::Cream
            };
        }
        Wall::near(dice.pick(&self.look.walls))
    }

    /// Which of a building's sides faces a spot: 0 its north side, then clockwise, before it is turned.
    pub(crate) fn side_facing(at: V2, [w, d]: V2, turn: f32, to: V2) -> u8 {
        let (s, c) = turn.sin_cos();
        let v = [to[0] - at[0], to[1] - at[1]];
        let own = [(v[0] * c + v[1] * s) / w, (v[1] * c - v[0] * s) / d];
        if own[1].abs() >= own[0].abs() {
            if own[1] < 0.0 { 0 } else { 2 }
        } else if own[0] > 0.0 {
            1
        } else {
            3
        }
    }

    fn stand_buildings(&mut self) {
        let layout = self.layout;
        for b in &layout.buildings {
            let source = self.item(
                Part::Buildings,
                &b.id,
                &b.kind,
                b.name.as_deref(),
                &b.origin,
            );
            let p = self.metres(&b.points);
            let m = middle(&p);
            let mut dice = self.dice(&b.id);
            // A village's houses are drawn in metres. In a city a drawn house is only a mark, larger than life.
            let (mut w, mut d, turn) = if p.len() == 4 {
                (
                    gap(p[0], p[1]),
                    gap(p[1], p[2]),
                    (p[1][1] - p[0][1]).atan2(p[1][0] - p[0][0]),
                )
            } else {
                (9.0, 8.0, 0.0)
            };
            if !self.village() {
                let [least, most] = self.habits.wide.unwrap_or([8.0, 14.0]);
                w = w.clamp(least, most);
                let [least, most] = self.habits.deep.unwrap_or([7.0, 10.0]);
                d = d.clamp(least, most);
            }
            let thing = |stand, w, d, high| Thing {
                stand,
                x: m[0],
                z: m[1],
                w,
                d,
                turn,
                high,
                source,
                lot: None,
            };
            let house = |floors, stilts, dice: &mut Dice| {
                let to = self.nearest_street(m).map_or(m, |n| n.0);
                Stand::Building(Building {
                    roof: *dice.pick(&self.roofs),
                    wall: self.wall(dice),
                    door: Self::side_facing(m, [w, d], turn, to),
                    floors,
                    stilts,
                    lamp: self.door_lamps(),
                    gothic: None,
                })
            };
            let t = match b.kind.as_str() {
                "lighthouse" => thing(Stand::Lighthouse, 10.0, 10.0, 27.0),
                "watchtower" => thing(Stand::Tower(self.roofs[0]), 6.0, 6.0, 12.0),
                "castle" => thing(Stand::Tower(self.roofs[0]), 34.0, 34.0, 40.0),
                "gateway" => thing(Stand::Tower(self.roofs[0]), 9.0, 9.0, 11.0),
                "ruin" | "ruined-house" => thing(Stand::Ruin, w, d, 2.2),
                "sting-nest" => thing(
                    Stand::Nest,
                    stings::NEST[0],
                    stings::NEST[0],
                    stings::NEST[1],
                ),
                "stilt-house" => thing(house(1, true, &mut dice), w, d, 3.0),
                _ => {
                    // Sanbi's villages have one floor, and the second is the room under the roof.
                    let gable = self.habits.walls.contains(&Wall::Village);
                    let mut own = self.dice(&b.id).numbered([1, 0, 0]);
                    let told = self.habits.storeys(m, &mut own).filter(|_| !gable);
                    let floors = told.unwrap_or(1);
                    let high = self.habits.high(floors, &mut own);
                    thing(house(floors, false, &mut dice), w, d, high)
                }
            };
            self.things.push(t);
        }
        for w in &layout.walls {
            let source = self.item(Part::Walls, &w.id, &w.kind, w.name.as_deref(), &w.origin);
            let mut line = self.metres(&w.points);
            if w.closed && line.len() > 2 {
                line.push(line[0]);
            }
            const STRETCH: f32 = 4.0;
            let mut stretches = vec![];
            walk(&line, STRETCH, |p, way, _| stretches.push((p, way)));
            for (p, way) in stretches {
                // A gate wherever a street goes through.
                let k = self.ground.at(p[0], p[1]);
                if k.street() || matches!(k, Kind::Lane | Kind::Planks | Kind::Verge) || k.wet() {
                    continue;
                }
                self.things.push(Thing {
                    stand: Stand::Rampart,
                    x: p[0],
                    z: p[1],
                    w: STRETCH + 0.2,
                    d: 1.2,
                    turn: way[1].atan2(way[0]),
                    high: if w.kind.contains("wall") { 6.0 } else { 3.0 },
                    source,
                    lot: None,
                });
            }
        }
    }

    /// Stands up what the layout only marks with a spot: the inn, the market, a city's landmarks.
    fn stand_places(&mut self) -> Vec<Mark> {
        let layout = self.layout;
        let mut marks = vec![];
        for p in &layout.places {
            let name = p
                .name
                .as_ref()
                .or_else(|| self.names.get(p.landmark.as_ref()?));
            let name = name.map(String::as_str);
            let source = self.item(Part::Places, &p.id, &p.kind, name, &p.origin);
            let at = self.plan.ground(p.at);
            let drawn = self.looks.drawn_as(&layout.id, &p.id);
            let roof = self.looks.roof_of(&layout.id, &p.id).and_then(Roof::named);
            // A town's own name says nothing about its places: not everything in Sweetlake is a lake.
            let own = p.id.strip_prefix(&format!("{}-", layout.id));
            let what = match name.unwrap_or_default() {
                // The Atlas has no id for it, only its name.
                "Triangle Central" => Place::TriangleHall,
                "Central Hut" => Place::CentralHut,
                _ => Place::of(drawn, &p.kind, own.unwrap_or(&p.id)),
            };
            let shop = self.country.shops.of(&p.kind).filter(|s| s.front.is_some());
            // A restaurant and a tailor had houses of their own before the Atlas had its shops.
            let what = match (what, shop) {
                (Place::ANY, Some(_)) => {
                    let (size, floors) = crate::shops::HOUSE;
                    Place::House { size, floors }
                }
                (what, _) => what,
            };
            if let (Place::House { size, .. }, Some("posts")) = (&what, p.over_water.as_deref()) {
                self.deck(at, size[0].hypot(size[1]) / 2.0, source);
            }
            let placed = self.country.things.get(&layout.id);
            let placed = placed.and_then(|t| t.at(&p.id)).and_then(|t| {
                let shape = self.country.models.get(t.model.as_ref()?)?;
                Some((t, shape))
            });
            let (at, begin) = match what {
                // What the Atlas has a model of comes before anything that this engine knows.
                // Gandew's ballista stands at the edge of its terrace: `sights.rs`.
                _ if let Some((t, shape)) = placed
                    && !matches!(what, Place::Ballista) =>
                {
                    (models::stand(self, t, shape, at, source), None)
                }
                Place::SanbiCastle => {
                    let front = crate::castle::build(self, at, source);
                    (front.gate, front.begin)
                }
                Place::GrandHall => {
                    let front = self.stand_place(what, at, source, roof, &p.id);
                    let hall = self.things.last().map_or(at, |t| [t.x, t.z]);
                    let edge = self.plan.terraces.as_ref().map(|t| t.edge(at));
                    (front, edge.map(|from| (from, hall)))
                }
                Place::Castle => {
                    let (door, from, seen) = self.castle(at, source, roof.unwrap_or(self.roofs[0]));
                    (door, Some((from, seen)))
                }
                Place::EndLake => (at, self.end_lake(at, source)),
                Place::Market if let Some(seen) = self.market(at, source) => (seen.0, Some(seen)),
                Place::Trade(crate::trades::Trade::AlcoholDistrict) => {
                    let seen = self.breweries(at, source, roof.unwrap_or(self.roofs[0]));
                    (seen.0, Some(seen))
                }
                Place::Freeish(farm) => {
                    let roof = roof.unwrap_or(self.roofs[0]);
                    let (from, house) = self.freeish(farm, at, source, roof);
                    (from, Some((from, house)))
                }
                Place::Tavern(tavern) => {
                    let roof = roof.unwrap_or(self.roofs[0]);
                    let (from, house) = self.tavern(tavern, at, source, roof);
                    (from, Some((from, house)))
                }
                Place::CentralHut => {
                    let seen = self.central_hut(at, source);
                    (seen.0, Some(seen))
                }
                Place::Dockyard => {
                    let roof = roof.unwrap_or(self.roofs[0]);
                    let seen = self.dockyard(at, source, roof);
                    (seen.map_or(at, |s| s.0), seen)
                }
                Place::OldWharf => {
                    let seen = self.old_wharf(at, source);
                    (seen.map_or(at, |s| s.0), seen)
                }
                Place::Bath { inner } => {
                    let roof = roof.unwrap_or(self.roofs[0]);
                    let (gate, from, seen) = self.bath(at, inner, source, roof);
                    (gate, Some((from, seen)))
                }
                Place::Arena | Place::Stadium => {
                    let grand = matches!(what, Place::Stadium);
                    let arena = if grand { &STADIUM } else { &TRIAL_CENTER };
                    let (door, from, seen) = self.arena(arena, at, source);
                    (door, Some((from, seen)))
                }
                Place::Resort => {
                    let front = self.stand_place(what, at, source, roof, &p.id);
                    let house = self.things.iter().find(|t| t.source == source);
                    // From the gate one sees the pool, and not only roofs.
                    (front, house.map(|t| (front, [t.x, t.z])))
                }
                Place::ForwayPalace
                | Place::ToleridemeCastle
                | Place::TastyleafTree
                | Place::GreatTree => {
                    let front = self.stand_place(what, at, source, roof, &p.id);
                    let seen = self.things.last().map_or(at, |t| [t.x, t.z]);
                    (front, self.before(seen).map(|from| (from, seen)))
                }
                _ => (self.stand_place(what, at, source, roof, &p.id), None),
            };
            if let Some(says) = name.and_then(crate::inns::named) {
                self.name_inn(says, source);
            }
            if let Some(shop) = shop {
                self.shop_front(shop, source);
            }
            if p.id.ends_with("-fost-eye-inn") {
                self.mud_protectors(source);
            }
            if p.id.ends_with("-lonllow-guild") {
                self.lonllows(at, source);
            }
            marks.push(Mark {
                id: p.id.clone(),
                name: name.map_or_else(|| p.kind.replace('-', " "), String::from),
                kind: p.kind.clone(),
                at,
                begin,
                leads: vec![],
                source,
            });
        }
        marks
    }

    /// A deck on posts for a house that the Atlas has over the water, with a jetty to the nearest land.
    fn deck(&mut self, at: V2, house: f32, source: SourceId) {
        const ROUND: f32 = 2.5;
        if !self.ground.at(at[0], at[1]).wet() {
            return;
        }
        let far = house + ROUND;
        let land = self.dry_around(at, far);
        let deck = [1.0, 3.0, 5.0, 7.0, 9.0, 11.0, 13.0, 15.0].map(|n: f32| {
            let (s, c) = (n / 16.0 * std::f32::consts::TAU).sin_cos();
            [at[0] + c * far * 1.09, at[1] + s * far * 1.09]
        });
        self.lay_area(source, &deck, Kind::Planks, &|k| k.wet());
        if let Some(land) = land {
            self.lay_line(source, &[at, land], 1.4, Kind::Planks, &|k| k.wet());
        }
    }

    fn stand_place(
        &mut self,
        what: Place,
        at: V2,
        source: SourceId,
        roof: Option<Roof>,
        id: &str,
    ) -> V2 {
        let mut dice = self.dice(id);
        let push = |r: &mut Self, stand, at: V2, w, d, turn, high| {
            r.things.push(Thing {
                stand,
                x: at[0],
                z: at[1],
                w,
                d,
                turn,
                high,
                source,
                lot: None,
            });
        };
        match what {
            Place::Nothing
            | Place::Dockyard
            | Place::OldWharf
            | Place::EndLake
            | Place::Arena
            | Place::Stadium
            | Place::Bath { .. } => at,
            Place::SanbiCastle => at,
            Place::Market => {
                const STALLS: [V2; 5] = [
                    [-7.0, 2.0],
                    [-2.5, -3.0],
                    [2.5, 3.0],
                    [7.0, -2.0],
                    [0.0, 8.0],
                ];
                for s in STALLS {
                    let spot = [at[0] + s[0], at[1] + s[1]];
                    push(self, Stand::Sprite(Sprite::Stall), spot, 3.0, 0.0, 0.0, 3.0);
                }
                [at[0], at[1] + 1.0]
            }
            Place::Round { wide, high } => {
                let at = self.settle(at, wide / 2.0);
                let roof = roof.unwrap_or(self.roofs[0]);
                push(self, Stand::Tower(roof), at, wide, wide, 0.0, high);
                [at[0], at[1] + wide / 2.0 + 1.5]
            }
            Place::Fountain => {
                const WIDE: f32 = 5.0;
                let at = self.settle(at, WIDE / 2.0);
                push(self, Stand::Fountain, at, WIDE, WIDE, 0.0, 0.9);
                [at[0], at[1] + WIDE / 2.0 + 1.5]
            }
            Place::Fireplaces => self.fireplaces(at, source),
            Place::Geyser => self.geyser(at, source, id.contains("skin-peeler")),
            Place::Quarry => self.quarry(at, source),
            Place::Mine => self.mine(at, source),
            Place::HouseOfBruntos => {
                let roof = roof.unwrap_or(self.roofs[0]);
                self.house_of_bruntos(at, source, roof)
            }
            Place::Resort => {
                let roof = roof.unwrap_or(self.roofs[0]);
                self.resort(at, source, roof)
            }
            Place::TriangleHall => self.triangle_hall(at, source),
            Place::WhiteBell => {
                let roof = roof.unwrap_or(self.roofs[0]);
                self.white_bell(at, source, roof)
            }
            Place::School(n) => self.school(at, source, roof, n),
            Place::Mansion => {
                let roof = roof.unwrap_or(self.roofs[0]);
                self.mansion(at, source, roof)
            }
            Place::CakeFactory => {
                let roof = roof.unwrap_or(self.roofs[0]);
                self.cake_factory(at, source, roof)
            }
            Place::Freeish(farm) => {
                let roof = roof.unwrap_or(self.roofs[0]);
                self.freeish(farm, at, source, roof).0
            }
            Place::Tavern(tavern) => {
                let roof = roof.unwrap_or(self.roofs[0]);
                self.tavern(tavern, at, source, roof).0
            }
            Place::CentralHut => self.central_hut(at, source).0,
            Place::Trade(trade) => {
                let roof = roof.unwrap_or(self.roofs[0]);
                self.trade(trade, at, source, roof)
            }
            Place::FishDrier => {
                let roof = roof.unwrap_or(self.roofs[0]);
                self.fish_drier(at, source, roof)
            }
            Place::FishOil => {
                let roof = roof.unwrap_or(self.roofs[0]);
                self.fish_oil(at, source, roof)
            }
            Place::BombFactory => {
                let roof = roof.unwrap_or(self.roofs[0]);
                self.bomb_factory(at, source, roof)
            }
            Place::HeavyClub => {
                let roof = roof.unwrap_or(self.roofs[0]);
                self.heavy_club(at, source, roof)
            }
            Place::Camp => self.camp(at, source),
            Place::Line => self.spur(at, source),
            Place::DeltaBar => self.delta_bar(at, source),
            Place::Farm => self.farm(at, source),
            Place::Herd => self.herd(at, source),
            Place::Ruin => {
                let at = self.settle(at, 6.0);
                let (turn, v) = self.facing(at);
                push(self, Stand::Ruin, at, 9.0, 7.0, turn, 2.6);
                [at[0] + v[0] * 6.0, at[1] + v[1] * 6.0]
            }
            Place::Embassy => {
                const WIDE: f32 = 18.0;
                let at = self.settle(at, WIDE * 0.8);
                let (turn, v) = self.facing(at);
                push(self, Stand::Embassy, at, WIDE, WIDE, turn, 21.0);
                [at[0] + v[0] * 12.0, at[1] + v[1] * 12.0]
            }
            Place::ForwayPalace => self.palace(at, source),
            Place::TastyleafTree => {
                // "104 meters tall and a diameter of about 45 meters" (the World Lore, Flora.md). It keeps the spot the
                // Atlas gives it, in the water, because its docks are laid around that.
                push(self, Stand::TastyleafTree, at, 45.0, 45.0, 0.0, 104.0);
                // One looks up at it from the nearest of those docks that goes on past its roots.
                self.dry_around(at, 32.0).unwrap_or(at)
            }
            Place::GreatTree => {
                // The Atlas draws it five times as high as a house. In metres it is this engine's.
                let at = self.settle(at, 6.0);
                push(self, Stand::GreatTree, at, 8.0, 8.0, 0.0, 42.0);
                let (_, v) = self.facing(at);
                [at[0] + v[0] * 7.0, at[1] + v[1] * 7.0]
            }
            Place::Castle => at,
            Place::GrandHall => {
                // "It uses the last bit of the mountain on top as part of its construction" (the World Lore,
                // Kingdoms.md), so its back is against the rock.
                const SIZE: V2 = [40.0, 24.0];
                let at = match &self.plan.terraces {
                    Some(t) => {
                        let (hall, edge) = (t.wall(at, SIZE[1] / 2.0), t.edge(at));
                        self.lay_line(source, &[hall, edge], 17.0, Kind::Paving, &|k| !k.wet());
                        hall
                    }
                    None => self.settle(at, SIZE[0] * 0.6),
                };
                let (turn, v) = self.facing(at);
                push(self, Stand::GrandHall, at, SIZE[0], SIZE[1], turn, 46.0);
                let out = SIZE[1] / 2.0 + 2.0;
                [at[0] + v[0] * out, at[1] + v[1] * out]
            }
            Place::Pit => {
                // A ring of stones around the sand, open towards the street.
                const FAR: f32 = 11.0;
                const STONES: u16 = 14;
                let at = self.settle(at, FAR + 2.0);
                let sand = if self.ground.at(at[0], at[1]) == Kind::Snow {
                    Kind::Snow
                } else {
                    Kind::Desert
                };
                let (_, v) = self.facing(at);
                let ring: Vec<V2> = (0..40)
                    .map(|n| (n as f32 / 40.0 * std::f32::consts::TAU).sin_cos())
                    .map(|(s, c)| [at[0] + c * FAR, at[1] + s * FAR])
                    .collect();
                self.lay_area(source, &ring, Kind::Floor, &|k| !k.wet());
                self.lay_area(source, &ring, sand, &|k| !k.wet());
                for n in 0..STONES {
                    let a = f32::from(n) / f32::from(STONES) * std::f32::consts::TAU;
                    let (s, c) = a.sin_cos();
                    if c * v[0] + s * v[1] > 0.9 {
                        continue;
                    }
                    let stone = [at[0] + c * FAR, at[1] + s * FAR];
                    let along = c.atan2(-s);
                    push(self, Stand::Rampart, stone, 5.2, 1.0, along, 1.2);
                }
                [at[0] + v[0] * (FAR + 1.0), at[1] + v[1] * (FAR + 1.0)]
            }
            Place::Hive => {
                // "Located in the center of the lake, this is the biggest known Hive" (the World Lore, City.md), so it
                // keeps its spot in the water. Its height is this engine's.
                push(self, Stand::Hive, at, 15.0, 15.0, 0.0, 26.0);
                [at[0], at[1] + 10.0]
            }
            Place::Pyramid => {
                const WIDE: f32 = 46.0;
                let at = self.settle(at, WIDE * 0.72);
                let (turn, v) = self.facing(at);
                push(self, Stand::Pyramid, at, WIDE, WIDE, turn, 29.0);
                let out = WIDE / 2.0 + 4.0;
                [at[0] + v[0] * out, at[1] + v[1] * out]
            }
            Place::SmartLadies => {
                let at = self.settle(at, 6.0);
                let (turn, v) = self.facing(at);
                push(self, Stand::SmartLadies, at, 10.0, 4.4, turn, 7.0);
                [at[0] + v[0] * 5.0, at[1] + v[1] * 5.0]
            }
            Place::Ballista => self.ballista(at, source, id).unwrap_or(at),
            Place::Arch => {
                let (turn, v) = self.facing(at);
                push(self, Stand::Arch, at, 9.0, 1.8, turn, 7.0);
                [at[0] + v[0] * 4.0, at[1] + v[1] * 4.0]
            }
            Place::Mill => {
                const SIZE: V2 = [12.0, 9.0];
                let house = Place::House {
                    size: SIZE,
                    floors: 2,
                };
                let door = self.stand_place(house, at, source, roof, id);
                let Some(t) = self.things.last().copied() else {
                    return door;
                };
                let (s, c) = t.turn.sin_cos();
                let out = SIZE[0] / 2.0 + 0.8;
                let side = [t.x + c * out, t.z + s * out];
                push(self, Stand::MillWheel, side, 1.2, 6.4, t.turn, 6.4);
                door
            }
            Place::ToleridemeCastle => {
                const SIZE: V2 = [42.0, 18.0];
                let at = self.settle(at, 27.0);
                let (turn, v) = self.facing(at);
                push(self, Stand::BrickCastle, at, SIZE[0], SIZE[1], turn, 20.0);
                let front = |out: f32| [at[0] + v[0] * out, at[1] + v[1] * out];
                let tower = front(SIZE[1] / 2.0 - 1.0);
                push(self, Stand::BrickTower, tower, 11.0, 11.0, turn, 28.0);
                front(SIZE[1] / 2.0 + 7.5)
            }
            Place::House {
                size: [w, d],
                floors,
            } => {
                let at = self.settle(at, w.hypot(d) / 2.0);
                let (turn, v) = self.facing(at);
                // As tall as its neighbours, where the Atlas tells how tall they are.
                let mut own = self
                    .dice("floors")
                    .numbered([at[0] as i64, at[1] as i64, 0]);
                let told = self.habits.storeys(at, &mut own).unwrap_or(floors);
                let stand = Stand::Building(Building {
                    roof: roof.unwrap_or(*dice.pick(&self.roofs)),
                    wall: if floors > 4 {
                        Wall::Grey
                    } else {
                        self.wall(&mut dice)
                    },
                    door: 0,
                    floors: told,
                    stilts: false,
                    lamp: self.door_lamps(),
                    gothic: None,
                });
                let high = self.habits.high(told, &mut own);
                push(self, stand, at, w, d, turn, high);
                let out = d / 2.0 + 1.5;
                [at[0] + v[0] * out, at[1] + v[1] * out]
            }
        }
    }

    /// A spot on a street from where one sees a great building whole.
    fn before(&self, at: V2) -> Option<V2> {
        let (high, wide) = self.things.last().map_or((0.0, 1.9), |t| {
            // The crown of the Tastyleaf Tree is much wider than its trunk, so one steps back farther.
            let tree = matches!(t.stand, Stand::TastyleafTree | Stand::GreatTree);
            (t.high, if tree { 2.4 } else { 1.9 })
        });
        let far = (high * wide).max(74.0);
        let mut best: Option<(f32, V2)> = None;
        for s in self.streets.iter().filter(|s| s.is_street()) {
            walk(&s.line, 2.0, |p, way, _| {
                let to = [at[0] - p[0], at[1] - p[1]];
                let gone = to[0].hypot(to[1]);
                if !(far * 0.8..far * 1.4).contains(&gone) {
                    return;
                }
                // Best where the street itself runs towards it, so that no house stands in between.
                let along = ((to[0] * way[0] + to[1] * way[1]) / gone).abs();
                let score = along - (gone - far).abs() / far * 0.3;
                if best.is_none_or(|b| score > b.0) {
                    best = Some((score, p));
                }
            });
        }
        best.map(|b| b.1)
    }

    /// How something here turns so that its door looks at the nearest street, and the way to that street.
    pub(crate) fn facing(&self, at: V2) -> (f32, V2) {
        let to = self
            .nearest_street(at)
            .map_or([at[0], at[1] - 1.0], |n| n.0);
        let v = [to[0] - at[0], to[1] - at[1]];
        let far = v[0].hypot(v[1]).max(1e-3);
        (v[0].atan2(-v[1]), [v[0] / far, v[1] / far])
    }

    /// A castle as the Atlas draws one (`castle` in its `sprites.ts`): white walls, three towers, and the gate in the
    /// middle one. It says where its door is, from where one sees it whole, and where it stands. Where it stands in the water, it gets the quay that the Atlas's picture has around it. Two metres a
    /// pixel is this engine's.
    fn castle(&mut self, at: V2, source: SourceId, roof: Roof) -> (V2, V2, V2) {
        const SIZE: V2 = [66.0, 34.0];
        const QUAY: f32 = 9.0;
        /// How far the quay reaches in front of the gate, and the pier beyond that.
        const LANDING: f32 = 22.0;
        const PIER: f32 = 84.0;
        let wet = self.ground.at(at[0], at[1]).wet();
        let at = if wet { at } else { self.settle(at, 40.0) };
        let turn = self.facing(at).0;
        let (s, c) = turn.sin_cos();
        let own = |u: f32, v: f32| [at[0] + u * c - v * s, at[1] + u * s + v * c];
        if wet {
            let (w, d) = (SIZE[0] / 2.0 + QUAY, SIZE[1] / 2.0);
            let quay = [
                own(-w, -d - LANDING),
                own(w, -d - LANDING),
                own(w, d + QUAY),
                own(-w, d + QUAY),
            ];
            self.lay_area(source, &quay, Kind::Paving, &|_| true);
            let edge = [quay[0], quay[1], quay[2], quay[3], quay[0]];
            self.lay_line(source, &edge, 1.5, Kind::Planks, &|_| true);
            let pier = [own(0.0, -d - LANDING), own(0.0, -d - LANDING - PIER)];
            self.lay_line(source, &pier, 5.0, Kind::Planks, &|_| true);
        }
        self.things.push(Thing {
            stand: Stand::Castle(roof),
            x: at[0],
            z: at[1],
            w: SIZE[0],
            d: SIZE[1],
            turn,
            high: 18.0,
            source,
            lot: None,
        });
        let front = |out: f32| own(0.0, -SIZE[1] / 2.0 - out);
        // On land one sees it whole from as far as the land goes.
        let far = LANDING + PIER - 3.0;
        let dry = |out: &f32| {
            let p = front(*out);
            let near = [[0.0, 0.0], [3.0, 0.0], [-3.0, 0.0], [0.0, 3.0], [0.0, -3.0]];
            let mut near = near.iter().map(|q| [p[0] + q[0], p[1] + q[1]]);
            near.all(|p| self.ground.at(p[0], p[1]).walkable())
        };
        let steps = (0..45).map(|n| far - 2.0 * n as f32);
        let from = if wet {
            None
        } else {
            steps.into_iter().find(dry)
        };
        (front(3.0), front(from.unwrap_or(far)), at)
    }

    /// Forway's palace, the Black Tower, on its yard: "white pavement, four quarters, the moat, and four bridges" (the
    /// Atlas's `landmarks.ts`). It is about triple the height of an embassy (the World Lore, City.md). Its other sizes in
    /// metres are this engine's.
    fn palace(&mut self, at: V2, source: SourceId) -> V2 {
        const WIDE: f32 = 34.0;
        const PAVEMENT: f32 = 29.0;
        const QUARTERS: f32 = 38.0;
        const MOAT: f32 = PALACE_YARD - 6.0;
        let ring = |r: f32| -> Vec<V2> {
            (0..64)
                .map(|n| (n as f32 / 64.0 * std::f32::consts::TAU).sin_cos())
                .map(|(s, c)| [at[0] + c * r, at[1] + s * r])
                .collect()
        };
        self.lay_area(source, &ring(PALACE_YARD + 1.0), Kind::Paving, &|k| {
            !k.wet()
        });
        self.lay_area(source, &ring(MOAT), Kind::Water, &|_| true);
        for (n, kind) in Kind::QUARTERS.into_iter().enumerate() {
            let quarter = quarters::part(&ring(QUARTERS), at, n);
            self.lay_area(source, &quarter, kind, &|_| true);
        }
        self.lay_area(source, &ring(PAVEMENT), Kind::Paving, &|_| true);
        for [x, z] in [[0.0, -1.0], [1.0, 0.0], [0.0, 1.0], [-1.0, 0.0]] {
            let out = |r: f32| [at[0] + x * r, at[1] + z * r];
            let bridge = [out(20.0), out(MOAT + 4.0)];
            self.lay_line(source, &bridge, 4.5, Kind::Paving, &|_| true);
        }
        self.things.push(Thing {
            stand: Stand::Palace,
            x: at[0],
            z: at[1],
            w: WIDE,
            d: WIDE,
            turn: 0.0,
            high: 63.0,
            source,
            lot: None,
        });
        [at[0], at[1] - WIDE / 2.0 - 4.0]
    }

    /// The nearest spot with room for something this big: off the streets, off the water, clear of its neighbours.
    /// The nearest spot around another that is this far away at least and not in the water.
    fn dry_around(&self, at: V2, least: f32) -> Option<V2> {
        (0..40u8)
            .flat_map(|ring| {
                let far = least + f32::from(ring) * 1.5;
                (0..48u8).map(move |n| {
                    let (s, c) = (f32::from(n) / 48.0 * std::f32::consts::TAU).sin_cos();
                    [at[0] + s * far, at[1] + c * far]
                })
            })
            .find(|p| self.ground.at(p[0], p[1]).walkable())
    }

    /// What one bumps into so far.
    pub(crate) fn solids(&self) -> Solids {
        Solids::with(&self.things, &self.bodies)
    }

    pub(crate) fn settle(&self, at: V2, r: f32) -> V2 {
        self.room_for(at, r).unwrap_or(at)
    }

    /// The same, or nothing where there is no such spot.
    pub(crate) fn room_for(&self, at: V2, r: f32) -> Option<V2> {
        let free = |p: V2| {
            let built = self
                .things
                .iter()
                .any(|t| gap([t.x, t.z], p) < r + t.w.hypot(t.d) / 2.0);
            // Ground that is kept for a pasture or a field.
            let kept = self.kept.iter().any(|(at, far)| gap(*at, p) < r + far);
            !built
                && !kept
                && self.nearest_street(p).is_none_or(|n| n.1 > r + 0.5)
                && (0..12).all(|n| {
                    let a = n as f32 * std::f32::consts::TAU / 12.0;
                    !self.ground.at(p[0] + a.cos() * r, p[1] + a.sin() * r).wet()
                })
        };
        (0..60)
            .flat_map(|ring| {
                let far = ring as f32 * 2.0;
                (0..16).map(move |n| {
                    let a = n as f32 * std::f32::consts::TAU / 16.0;
                    [at[0] + a.cos() * far, at[1] + a.sin() * far]
                })
            })
            .find(|p| free(*p))
    }

    fn houses_near(&self, p: V2) -> usize {
        let near = |t: &&Thing| gap([t.x, t.z], p) < 45.0;
        let house = |t: &&Thing| matches!(t.stand, Stand::Building(_));
        self.things.iter().filter(near).filter(house).count()
    }

    /// The spot with the most houses around it, nearer to `middle` when two have as many, and the way its street goes.
    fn busiest_street(&self, middle: V2, solids: &Solids) -> Option<(V2, f32)> {
        let mut best: Option<(f32, V2, f32)> = None;
        for s in self.streets.iter().filter(|s| s.is_street()) {
            walk(&s.line, 40.0, |p, way, _| {
                if !self.ground.at(p[0], p[1]).walkable() || !solids.clear(p, 1.5) {
                    return;
                }
                let score = self.houses_near(p) as f32 - gap(p, middle) / 150.0;
                if best.is_none_or(|b| score > b.0) {
                    best = Some((score, p, way[0].atan2(-way[1])));
                }
            });
        }
        best.map(|(_, p, yaw)| (p, yaw))
    }

    /// A visitor to a capital starts in front of its castle. Everywhere else one starts on a street, a few steps from where
    /// people meet, and looks at it: the market, the inn, or the middle of the town.
    fn start(&self, spots: &[Mark], solids: &Solids) -> (V2, f32) {
        const STEPS_AWAY: std::ops::Range<f32> = 11.0..18.0;
        if let Some(view) = falls::view(self, solids) {
            return view;
        }
        // Many places have a spot of their own to look at them from. A town only begins at one that it is known for.
        let known = |s: &&Mark| {
            self.things.iter().any(|t| {
                let great = matches!(
                    t.stand,
                    Stand::CastleHouse
                        | Stand::Castle(_)
                        | Stand::GrandHall
                        | Stand::Palace
                        | Stand::BrickCastle
                        | Stand::TastyleafTree
                        | Stand::GreatTree
                        | Stand::Sight(crate::Sight::HallRoof)
                );
                great && t.source == s.source
            }) || s.kind == "level"
        };
        let sights = spots.iter().filter(known);
        if let Some((from, sight)) = sights.into_iter().find_map(|s| s.begin) {
            return (from, (sight[0] - from[0]).atan2(from[1] - sight[1]));
        }
        let sight = ["market", "inn"]
            .iter()
            .find_map(|k| spots.iter().find(|s| s.kind == *k))
            .map(|s| s.at)
            .or_else(|| self.nearest_street([0.0, 0.0]).map(|n| n.0))
            .unwrap_or([0.0, 0.0]);
        let mut from = None;
        for s in &self.streets {
            walk(&s.line, 1.0, |p, _, _| {
                let free = STEPS_AWAY.contains(&gap(p, sight)) && solids.clear(p, 1.5);
                if from.is_none() && free && self.ground.at(p[0], p[1]).walkable() {
                    from = Some(p);
                }
            });
        }
        // A city's market can lie in a field, far from every street. Then one starts where the most houses are.
        if !self.village()
            && from.is_none_or(|p| self.houses_near(p) < 4)
            && let Some(start) = self.busiest_street(sight, solids)
        {
            return start;
        }
        // Where no street leads anywhere, a landmark is what there is to see.
        if from.is_none()
            && let Some(start) = spots.iter().find_map(|s| self.off_the_road(s, solids))
        {
            return start;
        }
        let from = from.unwrap_or_else(|| standing_room(&self.ground, solids, sight));
        let v = [sight[0] - from[0], sight[1] - from[1]];
        let yaw = if v[0].hypot(v[1]) > 1.0 {
            v[0].atan2(-v[1])
        } else {
            0.0
        };
        (from, yaw)
    }

    /// A few steps from the door of a landmark, with a look at all of it.
    fn off_the_road(&self, spot: &Mark, solids: &Solids) -> Option<(V2, f32)> {
        const BACK: f32 = 13.0;
        if !["landmark", "tribe-hut"].contains(&spot.kind.as_str()) {
            return None;
        }
        let house = self.things.iter().find(|t| t.source == spot.source)?;
        let [x, z] = [spot.at[0] - house.x, spot.at[1] - house.z];
        let long = x.hypot(z).max(0.1);
        let from = [spot.at[0] + x / long * BACK, spot.at[1] + z / long * BACK];
        let from = standing_room(&self.ground, solids, from);
        Some((from, (house.x - from[0]).atan2(from[1] - house.z)))
    }

    async fn finish(mut self, mut spots: Vec<Mark>, country: SourceId) -> Town {
        let layout = self.layout;
        let mut rooms = rooms::open(&mut self, &spots);
        let before = rooms.len();
        let houses = self.doors.len();
        pause().await;
        let mut inside = insides::open(&mut self, &spots);
        pause().await;
        self.doors[houses..]
            .iter_mut()
            .for_each(|d| d.room += before);
        // The floors know each other by their number among these.
        let wells = inside.iter_mut().flat_map(|r| &mut r.wells);
        wells.for_each(|w| w.other += before);
        rooms.extend(inside);
        let lookouts = lookouts::open(&mut self, &mut spots);
        rooms.extend(line::open(&mut self, lookouts.len()));
        rooms.extend(lookouts);
        pause().await;
        let solids = self.solids();
        let ground = &self.ground;
        let stand = |at: V2| standing_room(ground, &solids, at);
        let spots: Vec<Mark> = spots
            .into_iter()
            .map(|m| Mark {
                at: stand(m.at),
                begin: m.begin.map(|(from, sight)| (stand(from), sight)),
                ..m
            })
            .collect();
        let exits: Vec<(V2, &atlas::Exit)> = layout
            .exits
            .iter()
            .filter(|e| e.kind != "village")
            .map(|e| {
                let mut at = self.plan.ground(e.at);
                // Every road to Gandew ends inside its mountain, and those to Sundeath before it.
                if let Some(t) = &self.plan.terraces {
                    at = t.door(at);
                }
                if let Some(end) = self.outside.as_ref().and_then(|o| o.end(&e.id)) {
                    at = end;
                }
                // A boat leaves from the end of the nearest street, not from the water the layout marks. So does a road
                // that crosses a lake, like the one from Sweetlake to Blood.
                let leaves = e.kind == "boat" || self.ground.at(at[0], at[1]).wet();
                let shore = leaves.then(|| self.nearest_street(at)).flatten();
                // Cruro has no street at all. Its boats leave from the landings of the Atlas.
                let shore = match shore {
                    Some(n) => Some(n.0),
                    None if leaves => self.nearest_landing(at),
                    None => None,
                };
                (stand(shore.unwrap_or(at)), e)
            })
            .collect();
        pause().await;
        let start = self.start(&spots, &solids);
        pause().await;
        let crowd = &self.country.crowd;
        let streets = self.streets.iter().map(|s| {
            let times = crowd.times(&layout.id, &s.id);
            let family = self.dice(&format!("{}/people", s.id));
            Path {
                // No wagon fills the first thing that somebody sees whose walk begins on a street.
                carts: s.is_street() && nearest_on(&s.line, start.0).is_none_or(|n| n.1 > 8.0),
                middle: s.middle,
                apart: crowd.person_every / times,
                wagons: crowd.wagon_every / times,
                ..Path::street(s.line.clone(), s.half, family)
            }
        });
        // People gather where there is something to see or to buy.
        let squares = spots.iter().filter_map(|m| {
            let family = self.dice(&format!("{}/people", m.id));
            if m.kind == "market"
                && self
                    .things
                    .iter()
                    .any(|t| matches!(t.stand, Stand::Stall(_)))
            {
                // Along the stalls, on the inside of their ring.
                let (from, middle) = m.begin?;
                return Some(Path::around(middle, gap(from, middle) - 2.0, family));
            }
            let what = self.things.iter().find(|t| t.source == m.source)?;
            match what.stand {
                Stand::Fountain => Some(Path::around([what.x, what.z], 13.0, family)),
                Stand::Model(n) if self.models[usize::from(n)].kind == "fountain" => {
                    Some(Path::around([what.x, what.z], 13.0, family))
                }
                Stand::Sprite(Sprite::Stall) => Some(Path::around(m.at, 11.0, family)),
                Stand::Atrium => Some(Path::around([what.x, what.z], 25.0, family)),
                _ => None,
            }
        });
        let paths = streets.chain(squares).collect();
        let mut paths: Vec<Path> = paths;
        let folk = Populace::of(self.country, &layout.id);
        let kingdoms = self.country.houses.kingdoms(&layout.id);
        let homes = self.country.homes.of(&layout.id, &kingdoms);
        if paths.is_empty() && folk.lives {
            // A place without a street: its people go around their houses.
            let homes = spots
                .iter()
                .filter(|m| ["landmark", "tribe-hut"].contains(&m.kind.as_str()));
            paths.extend(homes.filter_map(|m| {
                let house = self.things.iter().find(|t| t.source == m.source)?;
                let far = house.w.hypot(house.d) / 2.0 + 4.0;
                let family = self.dice(&format!("{}/people", m.id));
                Some(Path {
                    apart: 12.0,
                    ..Path::around([house.x, house.z], far, family)
                })
            }));
        }
        let mut posts = std::mem::take(&mut self.posts);
        // Forway's guards before the pipe of its sewer.
        if let Some(watch) = folk.watches.first() {
            let mut dice = self.dice("guards/end-lake");
            for p in &mut posts {
                p.build = folk.guard(watch, &mut dice);
            }
        }
        for (who, p) in rooms.iter_mut().flat_map(|r| &mut r.inner.posts) {
            if let Some(watch) = folk.watches.iter().find(|w| w.id == *who) {
                let [x, z] = p.at.map(|v| (v * 10.0) as i64);
                p.build = folk.guard(watch, &mut self.dice("guards/rooms").numbered([x, z, 0]));
            }
        }
        posts.extend(guards::posted(&self, &folk, &spots, &exits, &solids));
        pause().await;
        let names = self.dice("folk");
        let patrols = guards::patrols(&self, &folk, &paths, posts.len());
        let swarms = stings::swarms(&self);
        let beaches = roundies::beaches(&self, &spots, &solids);
        let exits = exits
            .into_iter()
            .map(|(at, e)| {
                let source = self.item(Part::Exits, &e.id, &e.kind, None, &e.origin);
                Mark {
                    id: e.id.clone(),
                    name: e.kind.clone(),
                    kind: e.kind.clone(),
                    at,
                    begin: None,
                    leads: e.leads.clone(),
                    source,
                }
            })
            .collect();
        let grounds = crate::castle::chart(&self.things, self.sides);
        self.doors.extend(doors::between(&rooms));
        let mut town = Town {
            id: layout.id.clone(),
            name: layout.name.clone(),
            plan: self.plan,
            cave: self.look.cave,
            ground: self.ground,
            things: self.things,
            models: self.models,
            fronts: self.fronts,
            solids,
            spots,
            exits,
            passages: self.passages,
            doors: self.doors,
            led: self.led,
            rooms,
            out: false,
            grounds,
            start,
            sources: self.sources,
            laid: self.laid,
            country,
            paths,
            swarms,
            herds: self.herds,
            bentis: vec![],
            routes: self.routes,
            hills: self.hills,
            cliff: self.cliff,
            bathers: self.bathers,
            visitors: self.visitors,
            regulars: self.regulars,
            posts,
            patrols,
            outfits: folk.outfits.clone(),
            date: [0, 0, 1],
            homes: homes.map(Arc::new),
            folk,
            named: vec![],
            names,
            today: 0,
            crowd: self.crowd,
            bathes_all_year: self.bathes_all_year,
            beaches,
            wood: None,
            outside: self.outside,
            line: self.line,
        };
        // Where everybody walks is worked out while there is time for it, and not when somebody comes near a street.
        for path in &town.paths {
            town.work_out(path);
            pause().await;
        }
        town.settle_bentis().await;
        town
    }
}

impl Street {
    /// Wide enough for a wagon, with houses along it.
    pub(crate) fn is_street(&self) -> bool {
        matches!(
            self.kind.as_str(),
            "main-street" | "main-road" | "ring-road" | "street" | "quay"
        )
    }
}

/// How wide a walker is: half their shoulders, and a little room.
pub(crate) const BODY: f32 = 0.35;

/// The nearest spot one can stand on.
fn standing_room(ground: &Ground, solids: &Solids, at: V2) -> V2 {
    (0..200)
        .flat_map(|ring| {
            let far = ring as f32;
            let n = 1 + ring * 6;
            (0..n).map(move |i| {
                let a = i as f32 / n as f32 * std::f32::consts::TAU;
                [at[0] + a.cos() * far, at[1] + a.sin() * far]
            })
        })
        .find(|p| ground.at(p[0], p[1]).walkable() && solids.clear(*p, BODY + 0.1))
        .unwrap_or(at)
}

/// What a named spot stands up as.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Place {
    /// Forway's sewer, and the lake that it runs into.
    EndLake,
    /// Lonida Stadium.
    Stadium,
    /// OutBalls, or InBalls.
    Bath {
        inner: bool,
    },
    Nothing,
    Market,
    Round {
        wide: f32,
        high: f32,
    },
    House {
        size: V2,
        floors: u8,
    },
    Fountain,
    /// `castle.rs`.
    SanbiCastle,
    Embassy,
    ForwayPalace,
    ToleridemeCastle,
    TastyleafTree,
    GreatTree,
    Castle,
    GrandHall,
    Pit,
    Hive,
    Pyramid,
    SmartLadies,
    Arch,
    Ballista,
    Mill,
    /// Rows of seats around a floor.
    Arena,
    /// `sights.rs`, from here on.
    Fireplaces,
    Geyser,
    Quarry,
    Mine,
    Camp,
    Farm,
    Herd,
    /// `bruntos.rs`.
    HouseOfBruntos,
    /// `resort.rs`.
    Resort,
    /// `monuments.rs`.
    TriangleHall,
    WhiteBell,
    /// `schools.rs`: one of Forway's, and that of a guild in Triangle.
    School(u8),
    Mansion,
    /// `works.rs`.
    CakeFactory,
    /// A village or a guild of `farms.rs`.
    Freeish(crate::farms::Farm),
    /// A house of `taverns.rs`.
    Tavern(crate::taverns::Tavern),
    /// Ganyrami's.
    CentralHut,
    /// A house of `trades.rs`.
    Trade(crate::trades::Trade),
    /// Sanbi's dockyard.
    Dockyard,
    /// Its Old Wharf.
    OldWharf,
    /// Its factory that dries fish.
    FishDrier,
    /// The one that extracts their oil.
    FishOil,
    /// Ungandy's, that makes nari bombs.
    BombFactory,
    HeavyClub,
    /// `crossings.rs`.
    DeltaBar,
    /// `line.rs`.
    Line,
    Ruin,
}

impl Place {
    /// By what the Atlas draws it as, then by its kind, then by a word in its id: the order the Atlas itself uses.
    /// What has no look of its own.
    const ANY: Place = Place::House {
        size: [14.0, 11.0],
        floors: 2,
    };

    fn of(drawn: Option<&str>, kind: &str, id: &str) -> Place {
        let house = |w, d, floors| Place::House {
            size: [w, d],
            floors,
        };
        // The Atlas draws these as halls, factories and markets, and the World Lore says what they are.
        if let Some(trade) = crate::trades::of(id) {
            return Place::Trade(trade);
        }
        if let Some(tavern) = crate::taverns::of(id) {
            return Place::Tavern(tavern);
        }
        if let Some(farm) = crate::farms::of(id) {
            return Place::Freeish(farm);
        }
        let named = |word: &str| -> Option<Place> {
            Some(match word {
                "tree" if drawn == Some("tree") => Place::GreatTree,
                // The Atlas draws nothing there but the lake.
                "none" if id == "end-lake" => Place::EndLake,
                "none" | "dock" if id == "sanbi-dockyard" => Place::Dockyard,
                "none" | "dock" if id == "old-wharf" => Place::OldWharf,
                "none" | "dock" | "pier" | "sewage" | "tree" => Place::Nothing,
                "camp" | "tent" => Place::Camp,
                "ruin" => Place::Ruin,
                "mine" => Place::Mine,
                "quarry" => Place::Quarry,
                "geyser" => Place::Geyser,
                // The Atlas's fountain here is a stand-in: "The main fireplaces on the city center".
                "fountain" if id.contains("fireplaces") => Place::Fireplaces,
                // The Atlas draws its stalls, and the World Lore says what it is.
                "market" if id.contains("sorefaries-line") => Place::Line,
                "market" => Place::Market,
                "inn" if id.ends_with("oasis-resort") => Place::Resort,
                "inn" | "hostel" | "hotel" => house(14.0, 10.0, 2),
                "delta-bar" => Place::DeltaBar,
                "house-of-bruntos" => Place::HouseOfBruntos,
                "central-farm" => Place::Farm,
                "central-herd" => Place::Herd,
                // However the Atlas draws it.
                _ if let Some(n) = schools::number(id) => Place::School(n),
                "embassy" => Place::Embassy,
                "sanbi-castle" => Place::SanbiCastle,
                "palace" => Place::ForwayPalace,
                "tastyleaf-tree" => Place::TastyleafTree,
                "tolerideme-castle" => Place::ToleridemeCastle,
                "castle" if drawn == Some("castle") => Place::Castle,
                "grand-hall" => Place::GrandHall,
                "hot-pit" | "warm-pit" | "snow-pit" | "pit" => Place::Pit,
                "castle" | "moody" => house(56.0, 30.0, 5),
                // The Atlas draws both as halls, and the World Lore says what they are.
                "hall" if id == "finger-cake-factory" => Place::CakeFactory,
                "hall" if id == "the-300kg-club" => Place::HeavyClub,
                "hall" if ["ronaldo-lazyeye", "purple-magina", "angry-jin"].contains(&id) => {
                    Place::Mansion
                }
                "workshop" | "lender" | "restaurant" | "scientist" | "tailor" | "hall" => {
                    house(13.0, 10.0, 2)
                }
                "home" | "house" | "trader" | "food-stall" | "stall" | "tribe-hut" | "hut"
                | "farm" => house(9.0, 8.0, 1),
                "factory" if id == "sanbi-fish-drier-factory" => Place::FishDrier,
                "factory" | "extractor" if id == "sanbi-fish-oil-extractor" => Place::FishOil,
                "factory" if id == "ungandys-factory" => Place::BombFactory,
                "factory" | "extractor" => house(26.0, 14.0, 1),
                "stadium" if id == "lonida-stadium" => Place::Stadium,
                "stadium" => Place::Arena,
                // The homestead of the White Bell. Gandew's Tower Training is drawn as a bell too, and is a tower.
                "bell" if id.starts_with("white-bell") => Place::WhiteBell,
                "bell" | "lighthouse" => Place::Round {
                    wide: 8.0,
                    high: 16.0,
                },
                "fountain" => Place::Fountain,
                "well" => Place::Round {
                    wide: 5.0,
                    high: 1.6,
                },
                "sting-nest" | "hive" => Place::Hive,
                "pyramid" => Place::Pyramid,
                "smart-ladies" => Place::SmartLadies,
                "arch" => Place::Arch,
                "ballista" => Place::Ballista,
                "mill" => Place::Mill,
                "statue" => Place::Round {
                    wide: 3.0,
                    high: 7.0,
                },
                "gate" => Place::Nothing,
                // The Atlas draws InBalls from behind.
                "bathhouse" | "bathhouse-behind" => Place::Bath {
                    inner: id.contains("inballs"),
                },
                _ => return None,
            })
        };
        drawn
            .and_then(named)
            .or_else(|| named(kind))
            .or_else(|| {
                // Whoever sleeps by a geyser doesn't sleep in it.
                ["hostel", "inn", "hotel", "resort"]
                    .into_iter()
                    .find(|w| id.ends_with(w))
                    .map(|_| Place::ANY)
            })
            .or_else(|| {
                // The Atlas's own words (`BY_WORD` in its `view.ts`), and what each stands for.
                [
                    ("embassy", "embassy"),
                    ("castle", "castle"),
                    ("palace", "palace"),
                    ("market", "market"),
                    ("fountain", "fountain"),
                    ("geyser", "geyser"),
                    ("quarry", "quarry"),
                    ("mining", "mine"),
                    ("mine", "mine"),
                    ("stadium", "stadium"),
                    ("outballs", "bathhouse"),
                    ("inballs", "bathhouse"),
                    ("factory", "factory"),
                    ("extract", "factory"),
                    ("processing", "factory"),
                    ("statue", "statue"),
                    ("bell", "bell"),
                    ("ruin", "ruin"),
                    ("mill", "mill"),
                    // Endlessfog's own.
                    ("house-of-bruntos", "house-of-bruntos"),
                    // The two of Gandew.
                    ("central-farm", "central-farm"),
                    // Deltacross's own: `crossings.rs` builds the first, once it knows where the water is.
                    ("crossing-bd", "none"),
                    ("delta-bar", "delta-bar"),
                    ("central-herd", "central-herd"),
                    // Two of Sanbi's. All other docks are water and planks alone.
                    ("sanbi-dockyard", "dock"),
                    ("old-wharf", "dock"),
                ]
                .into_iter()
                .find(|(word, _)| id.contains(word))
                .and_then(|(_, what)| named(what))
            })
            .or_else(|| {
                ["dock", "wharf", "port", "pier", "field", "lake", "district"]
                    .iter()
                    .any(|w| id.contains(w))
                    .then_some(Place::Nothing)
            })
            .unwrap_or(Place::ANY)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_atlas_and_the_engine_agree_on_what_is_wet() {
        assert!(
            b"wblftgsdmikceha"
                .iter()
                .all(|l| atlas::is_wet(*l) == Kind::of_letter(*l).wet())
        );
    }

    #[test]
    fn the_door_faces_the_street() {
        let side = |to| Raising::side_facing([0.0, 0.0], [10.0, 6.0], 0.0, to);
        assert_eq!(
            [
                side([0.0, -9.0]),
                side([9.0, 0.0]),
                side([0.0, 9.0]),
                side([-9.0, 0.0])
            ],
            [0, 1, 2, 3]
        );
    }
}
