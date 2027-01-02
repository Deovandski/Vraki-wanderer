//! `drafts/layouts/<id>.json`: where everything in a town stands.

use crate::{Point, Refused, read_format, refuse};
use serde::Deserialize;

/// The shape of a layout this crate reads. The Atlas changes it only with a new number.
const FORMAT: u32 = 1;

/// Where an item is written, and what the Atlas says about how sure it is.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Origin {
    /// Its line in the file. The Atlas keeps one item per line, so a line is an address.
    pub line: u32,
    /// `drawn`, `stated` or `proposed`.
    pub basis: String,
    /// Where the Atlas took it from, in its own words.
    pub source: String,
}

/// The list of a layout an item is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Part {
    /// Water, greens, islands.
    Ground,
    /// Streets, docks, bridges.
    Ways,
    /// Walls and palisades.
    Walls,
    /// Fields, levels, quarters.
    Districts,
    /// Houses and towers.
    Buildings,
    /// Named spots.
    Places,
    /// The ways out.
    Exits,
}

impl Part {
    /// The key of the list in the file.
    pub const fn key(self) -> &'static str {
        match self {
            Part::Ground => "ground",
            Part::Ways => "ways",
            Part::Walls => "walls",
            Part::Districts => "districts",
            Part::Buildings => "buildings",
            Part::Places => "places",
            Part::Exits => "exits",
        }
    }
}

/// What a layout's coordinates are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Space {
    /// Pixels of the 4000 x 2000 world map: every city.
    World,
    /// Metres from the town's middle: every village.
    Local,
    /// Pixels of a picture. No layout uses it since 2026-12-26.
    Picture,
}

/// How a layout's coordinates are to be read.
#[derive(Debug, Clone, Deserialize)]
pub struct Frame {
    /// The units.
    pub space: Space,
    /// `top`, or `front` for a town drawn as a mountainside.
    pub view: String,
    /// `[x0, y0, x1, y1]`.
    pub bounds: [f64; 4],
    /// How many metres one unit is. `None` when the Atlas has nothing to work it out from.
    pub metres_per_unit: Option<f64>,
    /// A village's middle on the world map.
    pub at: Option<Point>,
}

/// What a road is made of: an id of the Atlas's `SURFACES`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Surface {
    /// Large, flat, irregular stones.
    Cobblestone,
    /// Earth.
    Dirt,
    /// A word of the Atlas's that this engine doesn't know yet. Such a road looks like one that says nothing.
    #[serde(other)]
    Other,
}

/// A thing with corners: an area or a line.
#[derive(Debug, Clone, Deserialize)]
pub struct Shape {
    /// Stable: the games and this project point at it.
    pub id: String,
    /// What it is, in the Atlas's words.
    pub kind: String,
    /// Its name, when it has one.
    pub name: Option<String>,
    /// Its corners.
    pub points: Vec<Point>,
    /// True for an area.
    #[serde(default)]
    pub closed: bool,
    /// Metres, on a line.
    pub width: Option<f64>,
    /// How many metres a level of a town lies over the lowest one.
    pub height: Option<f64>,
    /// What a road is made of, when the Atlas says.
    pub surface: Option<Surface>,
    /// What a field grows, when the Atlas says.
    pub crop: Option<String>,
    /// How sure the lamps along a road are, on a road that has any.
    pub lamps_basis: Option<String>,
    #[serde(default)]
    basis: String,
    #[serde(default)]
    source: String,
    /// Where it is written.
    #[serde(skip)]
    pub origin: Origin,
}

/// What the Atlas says about all the roads of a town at once.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Roads {
    /// Where their lamps come from.
    #[serde(default)]
    pub lamps: Told,
}

/// Where a fact comes from.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Told {
    /// In the Atlas's words.
    #[serde(default)]
    pub source: String,
}

/// A thing at one spot.
#[derive(Debug, Clone, Deserialize)]
pub struct Spot {
    /// Stable, like a shape's.
    pub id: String,
    /// What it is.
    pub kind: String,
    /// Its name, when it has one.
    pub name: Option<String>,
    /// The landmark's id on the world map, where its name is kept.
    #[serde(rename = "ref")]
    pub landmark: Option<String>,
    /// Where it stands.
    pub at: Point,
    /// What it stands on where that is over the water: `posts`, or `roots` for a tree.
    #[serde(default)]
    pub over_water: Option<String>,
    #[serde(default)]
    basis: String,
    #[serde(default)]
    source: String,
    /// Where it is written.
    #[serde(skip)]
    pub origin: Origin,
}

/// A way out of the town.
#[derive(Debug, Clone, Deserialize)]
pub struct Exit {
    /// Stable, like a shape's.
    pub id: String,
    /// `road`, `lane`, `trail`, `boat` or `village`.
    pub kind: String,
    /// Where it leaves the town.
    pub at: Point,
    /// The ids of the places it goes to.
    #[serde(default)]
    pub leads: Vec<String>,
    #[serde(default)]
    basis: String,
    #[serde(default)]
    source: String,
    /// Where it is written.
    #[serde(skip)]
    pub origin: Origin,
}

/// Where a road or a boat comes in, and which circles of the world map lead there.
#[derive(Debug, Clone, Deserialize)]
pub struct Gate {
    /// Stable, like a shape's.
    pub id: String,
    /// `road` or `dock`.
    pub kind: String,
    /// Where it is.
    pub at: Point,
    /// The street that leads to it, by its id.
    #[serde(default)]
    pub way: Option<String>,
}

/// One town, as the Atlas has it.
#[derive(Debug, Clone, Deserialize)]
pub struct Layout {
    /// The place's id on the world map.
    pub id: String,
    /// Its name. A village without one yet has `None`.
    pub name: Option<String>,
    /// `city`, `village` or `unnamed`.
    pub kind: String,
    /// `draft` until Deovandski approves it.
    pub status: String,
    /// What the coordinates are.
    pub frame: Frame,
    /// Water, greens and islands.
    #[serde(default)]
    pub ground: Vec<Shape>,
    /// Streets, docks, bridges and canals.
    #[serde(default)]
    pub ways: Vec<Shape>,
    /// What is true of all the ways.
    #[serde(default)]
    pub roads: Roads,
    /// Walls.
    #[serde(default)]
    pub walls: Vec<Shape>,
    /// Fields, levels and quarters.
    #[serde(default)]
    pub districts: Vec<Shape>,
    /// Houses and towers.
    #[serde(default)]
    pub buildings: Vec<Shape>,
    /// Named spots.
    #[serde(default)]
    pub places: Vec<Spot>,
    /// The ways out.
    #[serde(default)]
    pub exits: Vec<Exit>,
    /// Where the roads and the boats of the world map come in.
    #[serde(default)]
    pub gates: Vec<Gate>,
}

impl Layout {
    /// Reads and checks a layout. `file` is only for the words of a refusal.
    pub fn read(file: &str, text: &str) -> Result<Layout, Refused> {
        let mut layout: Layout = read_format(file, text, FORMAT)?;
        layout.check(file)?;
        layout.remember(&Lines::of(text));
        Ok(layout)
    }

    fn check(&self, file: &str) -> Result<(), Refused> {
        let [x0, y0, x1, y1] = self.frame.bounds;
        if !(x1 > x0 && y1 > y0) {
            return refuse(format!("{file}: its bounds are empty"));
        }
        let mut seen = std::collections::BTreeSet::new();
        for (part, id, points) in self.items() {
            if !seen.insert((part, id)) {
                return refuse(format!("{file}: two {} are called {id}", part.key()));
            }
            if points.is_empty() {
                return refuse(format!("{file}: {id} has no points"));
            }
            if points.iter().flatten().any(|v| !v.is_finite()) {
                return refuse(format!("{file}: {id} has a point that is not a number"));
            }
        }
        Ok(())
    }

    /// Everything in it that has a place: which part it is of, its id, and its points.
    pub fn items(&self) -> impl Iterator<Item = (Part, &str, &[Point])> {
        let shapes = [
            (Part::Ground, &self.ground),
            (Part::Ways, &self.ways),
            (Part::Walls, &self.walls),
            (Part::Districts, &self.districts),
            (Part::Buildings, &self.buildings),
        ];
        let spot = std::slice::from_ref::<Point>;
        shapes
            .into_iter()
            .flat_map(|(part, list)| {
                list.iter()
                    .map(move |s| (part, s.id.as_str(), s.points.as_slice()))
            })
            .chain(
                self.places
                    .iter()
                    .map(move |p| (Part::Places, p.id.as_str(), spot(&p.at))),
            )
            .chain(
                self.exits
                    .iter()
                    .map(move |e| (Part::Exits, e.id.as_str(), spot(&e.at))),
            )
    }

    fn remember(&mut self, lines: &Lines<'_>) {
        let origin = |part, id: &str, basis: &mut String, source: &mut String| Origin {
            line: lines.find(part, id),
            basis: std::mem::take(basis),
            source: std::mem::take(source),
        };
        for (part, list) in [
            (Part::Ground, &mut self.ground),
            (Part::Ways, &mut self.ways),
            (Part::Walls, &mut self.walls),
            (Part::Districts, &mut self.districts),
            (Part::Buildings, &mut self.buildings),
        ] {
            for s in list {
                s.origin = origin(part, &s.id, &mut s.basis, &mut s.source);
            }
        }
        for p in &mut self.places {
            p.origin = origin(Part::Places, &p.id, &mut p.basis, &mut p.source);
        }
        for e in &mut self.exits {
            e.origin = origin(Part::Exits, &e.id, &mut e.basis, &mut e.source);
        }
    }
}

/// The line of every item. The Atlas writes one item per line, under the key of its list (`tools/apply.ts` keeps it so).
struct Lines<'a>(std::collections::HashMap<(&'a str, &'a str), u32>);

impl<'a> Lines<'a> {
    fn of(text: &'a str) -> Self {
        let mut found = std::collections::HashMap::new();
        let mut list = "";
        for (n, line) in text.lines().enumerate() {
            let n = n as u32 + 1;
            if let Some(rest) = line.strip_prefix(" \"") {
                list = rest.split('"').next().unwrap_or("");
            } else if let Some(rest) = line.split("\"id\": \"").nth(1) {
                let id = rest.split('"').next().unwrap_or("");
                found.entry((list, id)).or_insert(n);
            }
        }
        Lines(found)
    }

    /// 0 when the file isn't written one item per line any more: the trace then points at the whole file.
    fn find(&self, part: Part, id: &str) -> u32 {
        self.0.get(&(part.key(), id)).copied().unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SMALL: &str = r#"{
 "format": 1,
 "id": "small",
 "name": "Small",
 "kind": "village",
 "status": "draft",
 "frame": {"space": "local", "view": "top", "bounds": [-10, -10, 10, 10], "metres_per_unit": 1, "at": [5, 6]},
 "ways": [
  {"id": "street-1", "kind": "street", "name": null, "points": [[0, 0], [5, 0]], "closed": false, "basis": "proposed", "source": "a test", "width": 4}
 ],
 "buildings": [
  {"id": "house-1", "kind": "house", "name": null, "points": [[1, 1], [2, 1], [2, 2], [1, 2]], "closed": true, "basis": "drawn", "source": "a picture"}
 ]
}"#;

    #[test]
    fn an_item_remembers_its_line_and_basis() {
        let l = Layout::read("small.json", SMALL).unwrap();
        assert_eq!(l.buildings[0].origin.line, 12);
        assert_eq!(l.buildings[0].origin.basis, "drawn");
        assert_eq!(l.ways[0].origin.line, 9);
        assert_eq!(l.ways[0].width, Some(4.0));
    }

    #[test]
    fn another_format_is_refused_by_name() {
        let e = Layout::read(
            "small.json",
            &SMALL.replace("\"format\": 1", "\"format\": 2"),
        )
        .unwrap_err();
        assert!(e.0.contains("small.json: format 2"), "{e}");
    }

    #[test]
    fn two_items_with_one_id_are_refused() {
        let twice = SMALL.replace(
            "\"buildings\": [",
            "\"buildings\": [\n  {\"id\": \"house-1\", \"kind\": \"house\", \"name\": null, \"points\": [[1, 1]]},",
        );
        let e = Layout::read("small.json", &twice).unwrap_err();
        assert!(e.0.contains("two buildings are called house-1"), "{e}");
    }

    #[test]
    fn half_a_file_is_refused() {
        assert!(Layout::read("small.json", &SMALL[..200]).is_err());
    }
}
