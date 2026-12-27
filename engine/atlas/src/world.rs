//! `world/world-map.json`: which places there are, and where.

use crate::{Point, Refused};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
struct Scale {
    km_per_px: f64,
}

/// A place on the world map.
#[derive(Debug, Clone, Deserialize)]
pub struct MapPlace {
    /// Stable, and the name of its layout.
    pub id: String,
    /// `None` for a village marker without a name yet.
    pub name: Option<String>,
    /// `city`, `village`, `poi` or `landmark`. Markers without a name have none.
    #[serde(default)]
    pub kind: String,
    /// Map pixels from the west edge.
    pub x: f64,
    /// Map pixels from the north edge.
    pub y: f64,
}

/// A circle on a road: a stop, or the end of a day's stage.
#[derive(Debug, Clone, Deserialize)]
pub struct Circle {
    /// Its number, which the roads go by.
    pub id: u32,
    /// Map pixels from the west edge.
    pub x: f64,
    /// Map pixels from the north edge.
    pub y: f64,
}

/// The part of the world map this engine reads.
#[derive(Debug, Clone, Deserialize)]
pub struct WorldMap {
    /// The map's size in its own pixels.
    pub size: Point,
    scale: Scale,
    /// Places with a name.
    pub places: Vec<MapPlace>,
    /// Village markers without one.
    #[serde(default)]
    pub unnamed: Vec<MapPlace>,
    /// The circles on the roads.
    #[serde(default)]
    pub circles: Vec<Circle>,
}

impl WorldMap {
    /// Metres in one pixel of the map.
    pub fn metres_per_pixel(&self) -> f64 {
        self.scale.km_per_px * 1000.0
    }

    /// Reads the file.
    pub fn read(file: &str, text: &str) -> Result<WorldMap, Refused> {
        serde_json::from_str(text).map_err(|e| Refused(format!("{file}: {e}")))
    }

    /// The name of everything on the map that has one, landmarks inside of towns included, by its id.
    pub fn names(&self) -> std::collections::HashMap<String, String> {
        let named = |p: &MapPlace| Some((p.id.clone(), p.name.clone()?));
        self.places.iter().filter_map(named).collect()
    }

    /// A town, or a village with or without a name, by its id.
    pub fn place(&self, id: &str) -> Option<&MapPlace> {
        self.places
            .iter()
            .chain(&self.unnamed)
            .find(|p| p.id == id && p.kind != "landmark" && p.kind != "poi")
    }
}
