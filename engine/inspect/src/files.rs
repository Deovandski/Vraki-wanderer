//! The Atlas's files on this computer: a clone of the Atlas, or this repository's copy, which has the same folders.

use atlas::{
    Calendar, Ground, Houses, Layout, Look, Looks, Paths, Scenery, Seasons, Sides, Sky,
    TravelRules, View, Weathers, WorldMap, Zones,
};
use std::fs;
use std::path::{Path, PathBuf};
use town::{Country, Town};

pub struct Files {
    folder: PathBuf,
    country: Country,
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
        Ok(Files {
            country: Country {
                scenery: Scenery::read(scenery, &read(scenery)?).map_err(words)?,
                looks: Looks::read(looks, &read(looks)?).map_err(words)?,
                names: WorldMap::read(world, &read(world)?).map_err(words)?.names(),
                sides: Sides::read(sides, &read(sides)?).map_err(words)?,
                houses,
            },
            folder: folder.into(),
        })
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

    /// One of the files, as text.
    pub fn text(&self, file: &str) -> Result<String, String> {
        read(&self.folder.join(file))
    }

    pub fn sides(&self) -> &Sides {
        &self.country.sides
    }

    pub fn houses(&self) -> &Houses {
        &self.country.houses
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

    pub fn travel_rules(&self) -> Result<TravelRules, String> {
        let file = "world/travel.json";
        TravelRules::read(file, &self.text(file)?).map_err(|e| e.0)
    }

    pub fn raise(&self, id: &str) -> Result<Town, String> {
        let file = format!("drafts/layouts/{id}.json");
        let layout = Layout::read(&file, &read(&self.folder.join(&file))?).map_err(|e| e.0)?;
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
