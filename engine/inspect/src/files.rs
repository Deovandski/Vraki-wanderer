//! The Atlas's files on this computer: a clone of the Atlas, or this repository's copy, which has the same folders.

use crate::check;
use atlas::{
    Calendar, Creatures, Crowd, End, Faces, Folk, Ground, Heights, Homes, Houses, Index, Layout,
    Life, Listed, Look, Looks, MapPlace, Model, Paths, Roster, Rows, Scenery, Seasons, Shops,
    Sides, Sky, Things, TravelRules, View, Weathers, Word, WorldMap, Zones,
};
use land::{Circle, Land, Link, Outline, Route, Site, Stop};
use look::Bodies;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use town::{BIG_WINGA, Country, Shape, Steed, Town};

pub struct Files {
    folder: PathBuf,
    country: Country,
    index: Index,
}

/// The guards keep to the land, where people travel.
fn patrolled(path: &&atlas::Path) -> bool {
    path.on == "land" && path.who.iter().any(|w| w == "shared")
}

/// Which kinds of guard one can meet on the roads around each place. `places` has where each of them is on the map.
fn guards_around(
    folk: &Folk,
    world: &WorldMap,
    paths: &Paths,
    places: &BTreeMap<String, atlas::Point>,
) -> BTreeMap<String, Vec<String>> {
    let spot = |e: &End| match e {
        End::Circle(n) => {
            let circle = world.circles.iter().find(|c| c.id == *n);
            circle.map(|c| [c.x, c.y])
        }
        End::Place(id) => places.get(id).copied(),
    };
    let mut found: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for path in paths.paths.iter().filter(patrolled) {
        let Some((a, b)) = spot(&path.a).zip(spot(&path.b)) else {
            continue;
        };
        for t in 0..=8 {
            let t = f64::from(t) / 8.0;
            let at = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
            let far = |p: &atlas::Point| (p[0] - at[0]).hypot(p[1] - at[1]);
            // The nearest by its edge may be another one than the nearest by its middle.
            let mut near: Vec<_> = places.iter().collect();
            near.sort_by(|p, q| far(p.1).total_cmp(&far(q.1)));
            for (place, _) in near.into_iter().take(4) {
                let kinds = found.entry(place.clone()).or_default();
                for guard in &folk.guards {
                    let on = guard.patrol.as_ref().is_some_and(|r| r.on(path));
                    if on && !kinds.contains(&guard.id) {
                        kinds.push(guard.id.clone());
                    }
                }
            }
        }
    }
    found
}

impl Files {
    pub fn open(folder: &Path) -> Result<Files, String> {
        let read = |file: &str| read(&folder.join(file));
        let words = |e: atlas::Refused| e.to_string();
        let (scenery, looks) = ("drafts/scenery.json", "drafts/pixel.json");
        let world = "world/world-map.json";
        let sides = "drafts/sides.json";
        // A copy from before the Atlas had this one is still read, to say what a new copy changes.
        let houses = "models/houses.json";
        let houses = if folder.join(houses).exists() {
            Houses::read(houses, &read(houses)?).map_err(words)?
        } else {
            Houses::default()
        };
        // This one is proposed to the Atlas, and used until it is there.
        let homes = "models/homes.json";
        let homes = if folder.join(homes).exists() {
            Homes::read(homes, &read(homes)?).map_err(words)?
        } else {
            Homes::read(homes, include_str!("../../../proposals/models/homes.json"))
                .map_err(words)?
        };
        let shops = "shops/shops.json";
        let shops = if folder.join(shops).exists() {
            Shops::read(shops, &read(shops)?).map_err(words)?
        } else {
            Shops::default()
        };
        let rows = format!("{MADE}/street-lamps.json");
        let rows = if folder.join(&rows).exists() {
            Rows::read(&rows, &read(&rows)?).map_err(words)?
        } else {
            Rows::default()
        };
        let creatures = "models/creatures.json";
        let creatures = if folder.join(creatures).exists() {
            Creatures::read(creatures, &read(creatures)?).map_err(words)?
        } else {
            Creatures::default()
        };
        let folk = format!("{MADE}/folk.json");
        let folk = if folder.join(&folk).exists() {
            Folk::read(&folk, &read(&folk)?).map_err(words)?
        } else {
            Folk::default()
        };
        let roster = format!("{MADE}/roster.json");
        let roster = if folder.join(&roster).exists() {
            Roster::read(&roster, &read(&roster)?).map_err(words)?
        } else {
            Roster::default()
        };
        let map = WorldMap::read(world, &read(world)?).map_err(words)?;
        let things = things(folder)?;
        let index = index(folder)?;
        let mut models = HashMap::new();
        for listed in &index.models {
            models.insert(listed.id.clone(), Arc::new(shape(folder, listed)?));
        }
        let mut files = Files {
            index,
            country: Country {
                scenery: Scenery::read(scenery, &read(scenery)?).map_err(words)?,
                looks: Looks::read(looks, &read(looks)?).map_err(words)?,
                names: map.names(),
                sides: Sides::read(sides, &read(sides)?).map_err(words)?,
                crowd: life(folder)?.town,
                houses,
                homes,
                shops,
                things,
                rows,
                creatures,
                folk,
                roster,
                models,
                steep: BTreeSet::new(),
            },
            folder: folder.into(),
        };
        if folder.join("world/paths.json").exists() {
            files.country.folk.roads = files.guards_around(&map)?;
        }
        if folder.join("elevation/made/elevation.json").exists() {
            files.country.steep = files.on_slopes()?;
        }
        Ok(files)
    }

    /// The towns whose level ground would jut far out of a mountain, if it went as far around them as elsewhere.
    fn on_slopes(&self) -> Result<BTreeSet<String>, String> {
        /// How many metres it may be higher or lower than the land there.
        const MOST: f64 = 50.0;
        /// How far beyond the picture of a town that is looked at, in metres.
        const BEYOND: f64 = 200.0;
        let heights = self.heights()?;
        let mut all = BTreeSet::new();
        for id in self.ids()? {
            let layout = self.layout(&id)?;
            // One with a lake of its own is as level as that.
            if layout.ground.iter().any(|g| g.kind == "water") {
                continue;
            }
            let frame = layout.frame;
            // A village is a dot on the map, and the ponds and woods drawn around it are its own.
            if frame.at.is_some() {
                continue;
            }
            let Some(metres) = frame.metres_per_unit else {
                continue;
            };
            let [x0, y0, x1, y1] = frame.bounds;
            let middle = [(x0 + x1) / 2.0, (y0 + y1) / 2.0];
            let half = [x1 - x0, y1 - y0].map(|v| (v / 2.0 * metres + BEYOND) / land::SCALE);
            let level = heights.place(&id).unwrap_or_else(|| heights.at(middle));
            let round = (-2..=2).flat_map(|i| (-2..=2).map(move |j| [i, j].map(f64::from)));
            let mut round = round.map(|v| [0, 1].map(|n| middle[n] + half[n] * v[n] / 2.0));
            let off = |at| (heights.smooth(at) - level).abs() * town::TALL;
            // A town by a cliff is at two heights anyway, and those inside of a mountain have their own ground.
            let inside = frame.view != "top" || self.look(&id).cave;
            let cliff = round.clone().any(|at| heights.cliff(at).is_some());
            if !cliff && !inside && round.any(|at| off(at) > MOST) {
                all.insert(id);
            }
        }
        Ok(all)
    }

    /// The towns on the side of a mountain.
    pub fn steep(&self) -> &BTreeSet<String> {
        &self.country.steep
    }

    fn guards_around(&self, map: &WorldMap) -> Result<BTreeMap<String, Vec<String>>, String> {
        let towns = map.places.iter();
        let towns = towns.filter(|p| p.kind == "city" || p.kind == "village");
        let mut places: BTreeMap<_, _> = towns.map(|p| (p.id.clone(), [p.x, p.y])).collect();
        // Some villages have no name, and only their layout says where they are.
        for id in self.ids()? {
            if let Some(at) = self.layout(&id)?.frame.at {
                places.insert(id, at);
            }
        }
        Ok(guards_around(
            &self.country.folk,
            map,
            &self.paths()?,
            &places,
        ))
    }

    fn layout(&self, id: &str) -> Result<Layout, String> {
        let file = format!("drafts/layouts/{id}.json");
        Layout::read(&file, &read(&self.folder.join(&file))?).map_err(|e| e.0)
    }

    /// Every place with a layout, in the order of the alphabet.
    pub fn ids(&self) -> Result<Vec<String>, String> {
        let folder = self.folder.join("drafts/layouts");
        let list = fs::read_dir(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        let mut ids: Vec<String> = list
            .filter_map(|f| f.ok()?.file_name().into_string().ok())
            .filter_map(|n| n.strip_suffix(".json").map(String::from))
            .collect();
        ids.sort();
        Ok(ids)
    }

    /// The names of the files of one folder, with the folder. None where there is no such folder.
    pub fn list(&self, folder: &str) -> Vec<String> {
        let list = fs::read_dir(self.folder.join(folder)).into_iter().flatten();
        let names = list.filter_map(|f| f.ok()?.file_name().into_string().ok());
        names.map(|n| format!("{folder}/{n}")).collect()
    }

    /// One of the files, as text.
    pub fn text(&self, file: &str) -> Result<String, String> {
        read(&self.folder.join(file))
    }

    pub fn sides(&self) -> &Sides {
        &self.country.sides
    }

    /// What stands where, and the list of the models.
    pub fn things(&self) -> &HashMap<String, Things> {
        &self.country.things
    }

    /// What stands in rows along the roads.
    pub fn rows(&self) -> &Rows {
        &self.country.rows
    }

    pub fn creatures(&self) -> &Creatures {
        &self.country.creatures
    }

    /// Who lives where, and what they look like.
    pub fn folk(&self) -> &Folk {
        &self.country.folk
    }

    /// Whom one can know by name, and what everybody wears.
    pub fn roster(&self) -> &Roster {
        &self.country.roster
    }

    /// The faces of everybody, out of the full models.
    pub fn faces(&self) -> Faces {
        let mut all = Faces::default();
        for body in &self.country.folk.bodies {
            if let Some(shape) = self.country.models.get(&body.model) {
                all.take(&body.model, &shape.model, shape.light());
            }
        }
        all
    }

    /// The models of people and of what they wear.
    pub fn bodies(&self) -> Bodies {
        let country = &self.country;
        let mut all = Bodies::new(self.faces());
        let bodies = country.folk.bodies.iter().map(|b| &b.model);
        for id in bodies.chain(country.roster.wears.iter().map(|w| &w.model)) {
            if let Some(shape) = country.models.get(id) {
                all.add(id, shape.light().clone(), country.folk.body(id).cloned());
            }
        }
        all
    }

    /// What one rides through the air.
    pub fn steed(&self) -> Result<Steed, String> {
        Steed::of(&self.country, BIG_WINGA)
            .ok_or(format!("the Atlas has no model of a {BIG_WINGA}"))
    }

    pub fn index(&self) -> &Index {
        &self.index
    }

    pub fn homes(&self) -> &Homes {
        &self.country.homes
    }

    pub fn crowd(&self) -> &Crowd {
        &self.country.crowd
    }

    pub fn houses(&self) -> &Houses {
        &self.country.houses
    }

    pub fn shops(&self) -> &Shops {
        &self.country.shops
    }

    pub fn world(&self) -> Result<WorldMap, String> {
        let file = "world/world-map.json";
        WorldMap::read(file, &self.text(file)?).map_err(|e| e.0)
    }

    pub fn sky(&self) -> Result<Sky, String> {
        let file = "daylight/daylight.json";
        Sky::read(file, &self.text(file)?, &self.world()?).map_err(|e| e.0)
    }

    pub fn calendar(&self) -> Result<Calendar, String> {
        let file = "world/calendar.json";
        Calendar::read(file, &self.text(file)?).map_err(|e| e.0)
    }

    /// How the mountains shape the wind.
    pub fn ground(&self) -> Result<Ground, String> {
        let file = "weather/ground.json";
        Ground::read(file, &self.text(file)?).map_err(|e| e.0)
    }

    /// How high the land is, for somebody who walks on it.
    pub fn heights(&self) -> Result<Heights, String> {
        let file = "elevation/made/elevation.json";
        // How rugged a zone is, is proposed to the Atlas, and used until its own file says it.
        let proposal = include_str!("../../../proposals/elevation/rugged.json");
        let all = Heights::read(file, &self.text(file)?, &self.zones()?, proposal);
        all.map(Heights::without_floors).map_err(|e| e.0)
    }

    pub fn weathers(&self) -> Result<Weathers, String> {
        let file = "weather/weather.json";
        Weathers::read(file, &self.text(file)?).map_err(|e| e.0)
    }

    pub fn seasons(&self) -> Result<Seasons, String> {
        let file = "seasons/seasons.json";
        Seasons::read(file, &self.text(file)?).map_err(|e| e.0)
    }

    /// How a place looks.
    pub fn look(&self, id: &str) -> Look {
        self.country.looks.of(id)
    }

    pub fn zones(&self) -> Result<Zones, String> {
        let file = "world/zones.json";
        Zones::read(file, &self.text(file)?).map_err(|e| e.0)
    }

    pub fn paths(&self) -> Result<Paths, String> {
        let file = "world/paths.json";
        Paths::read(file, &self.text(file)?).map_err(|e| e.0)
    }

    /// Raises every town to measure it, and joins them by the roads of the map.
    pub fn outline(&self) -> Result<Outline, String> {
        let sites = check::every(self, |_, r| {
            r.ready().then(|| r.town.as_ref().ok().map(Site::of))
        })?;
        self.outline_of(sites.into_values().flatten().flatten().collect())
    }

    /// The same for somebody who has measured them.
    pub fn outline_of(&self, sites: Vec<Site>) -> Result<Outline, String> {
        let world = self.world()?;
        let paths = self.paths()?;
        let circles = world.circles.iter();
        let circles = circles.map(|c| Circle {
            id: c.id,
            // Some are drawn on the shore, and their boats lie beside them.
            at: paths.berth(c.id).unwrap_or([c.x, c.y]),
        });
        let mut links = Link::all(&world, &paths, &self.travel_rules()?.fares);
        let stops = self.stops(&world)?;
        // The way from its circle to each of them.
        links.extend(stops.iter().map(|s| Link {
            ends: [End::Circle(s.by), End::Place(s.id.clone())],
            over: vec![],
            guess: vec![],
            trail: !s.tower,
            dry: vec![],
            water: false,
            fare: None,
        }));
        let place = |p: &MapPlace| {
            let city = p.kind == "city";
            Some((p.id.clone(), (p.name.clone()?, city)))
        };
        let mut named: BTreeMap<_, _> = (world.places.iter())
            .filter(|p| p.kind == "city" || p.kind == "village")
            .filter_map(place)
            .collect();
        named.extend((stops.iter()).map(|s| (s.id.clone(), (s.name.clone(), false))));
        let roads: Vec<Link> = links.iter().filter(|l| !l.water).cloned().collect();
        let mut outline = Outline {
            sites,
            // A signpost is for whoever walks.
            goals: land::goals(&roads, world.circles.iter().map(|c| c.id), &named),
            links,
            circles: circles.collect(),
            stops,
            laid: None,
            routes: self.routes(&world)?,
        };
        let land = Land::new(outline.clone(), &self.heights()?, &self.country.scenery);
        outline.links = land.courses(&self.country.scenery, &outline.links);
        let land = Land::new(outline.clone(), &self.heights()?, &self.country.scenery);
        outline.laid = Some(land.laid(&self.country.scenery));
        Ok(outline)
    }

    /// Where the traders go, by the Atlas's rules and with its names, and the patrols of the guards.
    fn routes(&self, world: &WorldMap) -> Result<Vec<Route>, String> {
        let trader = life(&self.folder)?.trader;
        let fares = self.travel_rules()?.fares;
        let main = |a: &str, b: &str| {
            let two = |[p, q]: &[String; 2]| p == a && q == b || p == b && q == a;
            fares.main_roads.iter().any(two)
        };
        let mut all = vec![];
        for (n, road) in world.routes.iter().chain(&world.lanes).enumerate() {
            let ends = [&road.from, &road.to];
            if ends.iter().any(|e| trader.never_to.contains(e)) {
                continue;
            }
            let chance = if ends.iter().any(|e| **e == "cruro") {
                trader.cruro
            } else if main(&road.from, &road.to) {
                trader.main
            } else {
                trader.other
            };
            let circles = road.ids.iter().map(|id| End::Circle(*id));
            let mut over = vec![End::Place(road.from.clone())];
            over.extend(circles);
            over.push(End::Place(road.to.clone()));
            for (a, b) in [(&road.from, &road.to), (&road.to, &road.from)] {
                all.push(Route {
                    name: format!("trader {n} {a} {b}"),
                    over: over.clone(),
                    chance,
                    leaves: trader.leaves,
                    patrol: None,
                });
                over.reverse();
            }
        }
        let paths = self.paths()?;
        let name = |e: &End| match e {
            End::Circle(n) => n.to_string(),
            End::Place(id) => id.clone(),
        };
        for p in paths.paths.iter().filter(patrolled) {
            for (n, guard) in self.country.folk.guards.iter().enumerate() {
                let Some(rounds) = guard.patrol.as_ref().filter(|r| r.on(p)) else {
                    continue;
                };
                let mut over = vec![p.a.clone(), p.b.clone()];
                // Two kinds who share a road begin at both ends.
                if n > 0 {
                    over.reverse();
                }
                all.push(Route {
                    name: format!("patrol {} {}~{}", guard.id, name(&p.a), name(&p.b)),
                    over,
                    chance: 1.0 / f64::from(rounds.every),
                    leaves: trader.leaves,
                    patrol: Some(guard.id.clone()),
                });
            }
        }
        Ok(all)
    }

    /// Which kinds of guard one can meet on the roads around a place.
    #[cfg(test)]
    pub fn guards_near(&self, id: &str) -> &[String] {
        self.country.folk.roads.get(id).map_or(&[], Vec::as_slice)
    }

    /// The same for a test.
    #[cfg(test)]
    pub fn outline_stops(&self) -> Result<Vec<Stop>, String> {
        self.stops(&self.world()?)
    }

    /// The inns and the towers that stand beside a road and in no town.
    fn stops(&self, world: &WorldMap) -> Result<Vec<Stop>, String> {
        let rest = self.travel_rules()?.winga_mail.rest_stops;
        let tower = |id: &str| rest.iter().any(|r| r.id == id && r.kind == "tower");
        let inn = |p: &MapPlace| town::ROAD_INNS.contains(&p.name.as_deref().unwrap_or_default());
        let outside = world.places.iter().filter(|p| p.kind == "poi");
        let outside = outside.filter(|p| inn(p) || tower(&p.id));
        let stop = |p: &MapPlace| {
            let told = rest.iter().find(|r| r.id == p.id);
            let told = told.and_then(|r| {
                r.by.iter().find_map(|e| match e {
                    End::Circle(n) => Some(*n),
                    End::Place(_) => None,
                })
            });
            let far = |c: &&atlas::Circle| (c.x - p.x).hypot(c.y - p.y);
            let near = || {
                world
                    .circles
                    .iter()
                    .min_by(|a, b| far(a).total_cmp(&far(b)))
            };
            Some(Stop {
                id: p.id.clone(),
                name: p.name.clone()?,
                at: [p.x, p.y],
                by: told.or_else(|| Some(near()?.id))?,
                tower: tower(&p.id),
            })
        };
        Ok(outside.filter_map(stop).collect())
    }

    /// The land between the towns. It takes some seconds to measure all of them, so OUTLINE may name the file that
    /// [`crate::pack`] wrote of it.
    pub fn land(&self) -> Result<Land, String> {
        let outline = match std::env::var("OUTLINE") {
            Ok(file) => {
                serde_json::from_str(&read(Path::new(&file))?).map_err(|e| e.to_string())?
            }
            Err(_) => self.outline()?,
        };
        Ok(Land::new(outline, &self.heights()?, &self.country.scenery))
    }

    pub fn scenery(&self) -> &Scenery {
        &self.country.scenery
    }

    pub fn travel_rules(&self) -> Result<TravelRules, String> {
        let file = "world/travel.json";
        TravelRules::read(file, &self.text(file)?).map_err(|e| e.0)
    }

    pub fn raise(&self, id: &str) -> Result<Town, String> {
        let layout = self.layout(id)?;
        let file = format!("views/{id}.json");
        let path = self.folder.join(&file);
        let view = if path.exists() {
            Some(View::read(&file, &read(&path)?).map_err(|e| e.0)?)
        } else {
            None
        };
        town::raise(&layout, view.as_ref(), &self.country).map_err(|e| e.0)
    }
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// Where the Atlas has its models.
pub const MADE: &str = "models/made";

/// `models/places/`, by the id of each view. The Atlas had none of it until 2026-12-30.
/// Who is in the streets and on the roads.
fn life(folder: &Path) -> Result<Life, String> {
    let file = "life/life.json";
    Life::read(file, &read(&folder.join(file))?).map_err(|e| e.0)
}

fn things(folder: &Path) -> Result<HashMap<String, Things>, String> {
    let mut all = HashMap::new();
    let words = folder.join("models/kinds.json");
    let words: Vec<Word> = if words.exists() {
        serde_json::from_str(&read(&words)?).map_err(|e| format!("kinds.json: {e}"))?
    } else {
        vec![]
    };
    let list = fs::read_dir(folder.join("models/places"));
    for file in list.into_iter().flatten().filter_map(Result::ok) {
        let path = file.path();
        if path.extension().is_some_and(|e| e == "json") {
            let name = path.display().to_string();
            let mut things = Things::read(&name, &read(&path)?).map_err(|e| e.0)?;
            things.learn(&words);
            all.insert(things.view.clone(), things);
        }
    }
    Ok(all)
}

fn index(folder: &Path) -> Result<Index, String> {
    let file = folder.join(MADE).join("index.json");
    if !file.exists() {
        return Ok(Index::default());
    }
    Index::read(&file.display().to_string(), &read(&file)?).map_err(|e| e.0)
}

fn shape(folder: &Path, listed: &Listed) -> Result<Shape, String> {
    let model = |name: &String| {
        let path = folder.join(MADE).join(name);
        let bytes = fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Model::read(name, &bytes).map_err(|e| e.0)
    };
    Ok(Shape {
        id: listed.id.clone(),
        model: model(&listed.file)?,
        light: listed.light.as_ref().map(|l| model(&l.file)).transpose()?,
        solid: listed.solid.clone(),
    })
}
