//! `models/`: things in three dimensions, and where they stand.
//!
//! `made/<model>.glb` is a glTF file of triangles with one plain colour for each material, and `made/index.json` lists
//! them all. `places/<view>.json` says what stands where. The Atlas asks its readers to leave out what they don't know,
//! so a new word or a new key changes nothing here. A new `format` is refused.

use crate::{Colour, Refused, read_format, refuse};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// `places/<view>.json`: what stands in one view, a town or a floor.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Things {
    #[serde(default)]
    format: u32,
    /// Where: the id of a layout or of a side.
    pub view: String,
    /// The rooms that are finished: whatever isn't in the list isn't in them.
    #[serde(default)]
    pub told: Vec<String>,
    /// What the walls, the floors and the ceilings of its rooms look like. A view without any says nothing about them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub surfaces: Vec<Skin>,
    /// The windows and the doors in those walls. Where there is none, a wall is closed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub openings: Vec<Opening>,
    /// The guards who stand in its rooms.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub posts: Vec<Stood>,
    /// Where its rooms have no floor.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub holes: Vec<Gap>,
    /// The things.
    pub things: Vec<Placed>,
}

/// Where a room has no floor, and the ceiling of the room under it is open.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Gap {
    /// The room that it is in.
    pub room: String,
    /// Its corners, in the units of the view.
    pub area: Vec<[f32; 2]>,
    /// The room under it.
    pub below: Below,
}

/// A room of another view, which has the same frame: a spot has the same numbers in both.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Below {
    /// The view.
    pub view: String,
    /// The room.
    pub room: String,
}

/// What one part of the rooms of a view looks like.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Skin {
    /// Its id in its view.
    pub id: String,
    /// The room, or every room that has no line of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub room: Option<String>,
    /// `walls`, `skirting`, `floor` or `ceiling`.
    pub part: String,
    /// What it is made of: `plaster`, `planks`, `tiles`, `stone`, `wood` or `painted`.
    pub look: String,
    /// Its colour.
    pub colour: Colour,
    /// What is painted on it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pattern: Option<Pattern>,
    /// How high a skirting is, or how far over the floor a ceiling, in metres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub high: Option<f32>,
    /// Its line in the file.
    #[serde(default)]
    pub line: u32,
    /// How sure the Atlas is of it.
    #[serde(default)]
    pub basis: String,
    /// Where the Atlas took it from, in its own words.
    #[serde(default)]
    pub source: String,
}

/// Small pictures all over a surface.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pattern {
    /// Of what: `flowers` or `fish`.
    pub what: String,
    /// In which colour.
    pub colour: Colour,
}

/// A window or a door in a wall.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Opening {
    /// Its id in its view.
    pub id: String,
    /// `window` or `door`.
    pub kind: String,
    /// Its model.
    pub model: String,
    /// The room whose outer wall it is in, or the two rooms that it is between.
    pub rooms: Vec<String>,
    /// Where, in the units of the view: on the inside of an outer wall, or in the middle of the wall between two rooms.
    pub at: [f64; 2],
    /// How far over the floor it begins, in metres.
    #[serde(default)]
    pub up: f32,
    /// How wide, how high and how deep it is, in metres.
    pub size: [f32; 3],
    /// How much of its height is a round top.
    #[serde(default)]
    pub arch: f32,
    /// The way out that a door is, as `drafts/sides.json` calls it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub door: Option<String>,
    /// Does nobody open it, because nothing tells what is behind it?
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub shut: bool,
    /// Which way its front looks: into its room, or the first of the two.
    #[serde(default)]
    pub faces: f32,
    /// Its line in the file.
    #[serde(default)]
    pub line: u32,
    /// How sure the Atlas is of it.
    #[serde(default)]
    pub basis: String,
    /// Where the Atlas took it from, in its own words.
    #[serde(default)]
    pub source: String,
}

/// A guard who stands in a room.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stood {
    /// Which guard, as `folk.json` calls them.
    pub guard: String,
    /// Where, in the units of the view.
    pub at: [f64; 2],
    /// Which way they look: 0 is north, 90 east.
    #[serde(default)]
    pub faces: f32,
}

/// A word for what a thing is: a line of `kinds.json`.
#[derive(Debug, Clone, Deserialize)]
pub struct Word {
    /// The word.
    pub id: String,
    /// `over` for something one walks over, `up` for stairs.
    #[serde(default)]
    pub walk: Option<String>,
}

/// One thing, as far as this engine reads it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Placed {
    /// Its id in its view.
    pub id: String,
    /// What it is, by the words of `kinds.json`.
    pub kind: String,
    /// Its model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// The spot of the view that it stands at.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub point: Option<String>,
    /// Where its front looks: 0 is north, 90 east.
    #[serde(default)]
    pub faces: f32,
    /// Or the room that it stands in, and where, in the units of the view.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub room: Option<String>,
    /// The middle of its foot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<[f64; 2]>,
    /// How far over the floor that is, in metres.
    #[serde(default)]
    pub up: f32,
    /// How wide, how high and how deep it is, in metres.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<[f32; 3]>,
    /// The colour that it mostly has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub colour: Option<Colour>,
    /// Does one walk over it? Its kind says so ([`Things::learn`]).
    #[serde(default)]
    pub over: bool,
    /// Does one walk up it, step by step? The same.
    #[serde(default)]
    pub climbs: bool,
    /// Its line in the file.
    #[serde(default)]
    pub line: u32,
    /// How sure the Atlas is of it.
    #[serde(default)]
    pub basis: String,
    /// Where the Atlas took it from, in its own words.
    #[serde(default)]
    pub source: String,
}

impl Things {
    /// Reads the file.
    pub fn read(file: &str, text: &str) -> Result<Things, Refused> {
        let mut all: Things = read_format(file, text, 1)?;
        // One thing to a line, from the line below the list's key.
        let first = |list: &str| {
            let key = format!(" \"{list}\": [");
            text.lines().position(|l| l == key).map(|n| n as u32 + 2)
        };
        fn number<'a>(from: Option<u32>, lines: impl Iterator<Item = &'a mut u32>) {
            let Some(from) = from else { return };
            lines.zip(from..).for_each(|(line, n)| *line = n);
        }
        number(first("things"), all.things.iter_mut().map(|t| &mut t.line));
        number(
            first("surfaces"),
            all.surfaces.iter_mut().map(|t| &mut t.line),
        );
        number(
            first("openings"),
            all.openings.iter_mut().map(|t| &mut t.line),
        );
        Ok(all)
    }

    /// What one part of a room looks like: by the room's own line, or else by the line about all of them.
    pub fn surface(&self, room: &str, part: &str) -> Option<&Skin> {
        let mut own = self.surfaces.iter().filter(|s| s.part == part);
        let all = own.clone().find(|s| s.room.is_none());
        own.find(|s| s.room.as_deref() == Some(room)).or(all)
    }

    /// Takes from `kinds.json` which things one walks over, or up.
    pub fn learn(&mut self, words: &[Word]) {
        for t in &mut self.things {
            let word = words.iter().find(|w| w.id == t.kind);
            let walk = word.and_then(|w| w.walk.as_deref());
            (t.over, t.climbs) = (walk == Some("over"), walk == Some("up"));
        }
    }

    /// The thing with a model that stands at a spot of the view.
    pub fn at(&self, point: &str) -> Option<&Placed> {
        let here = |t: &&Placed| t.point.as_deref() == Some(point) && t.model.is_some();
        self.things.iter().find(here)
    }
}

/// `made/street-lamps.json`: things that stand in long rows, told by the road.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Rows {
    #[serde(default)]
    format: u32,
    /// The roads of every town that have a row.
    roads: Vec<Row>,
}

/// What stands along one road.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Row {
    /// The town.
    place: String,
    /// The road's id in the layout.
    pub way: String,
    /// What each of them looks like.
    pub model: String,
    /// Where each stands, in the units of the layout, and where its front looks, as in [`Placed::faces`].
    pub at: Vec<[f64; 3]>,
}

impl Rows {
    /// Reads the file.
    pub fn read(file: &str, text: &str) -> Result<Rows, Refused> {
        read_format(file, text, 1)
    }

    /// The rows of one town. Nothing is told about a town that has none.
    pub fn of<'a>(&'a self, town: &'a str) -> impl Iterator<Item = &'a Row> {
        self.roads.iter().filter(move |r| r.place == town)
    }
}

/// `made/index.json`: every model.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Index {
    #[serde(default)]
    format: u32,
    /// The models.
    pub models: Vec<Listed>,
}

/// One line of it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Listed {
    /// The model's id.
    pub id: String,
    /// Its file, beside the list.
    pub file: String,
    /// The same thing with few triangles, for whoever sees it from farther away.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub light: Option<Light>,
    /// What one bumps into. Without it that is the whole model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub solid: Option<Vec<Body>>,
}

/// A light model.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Light {
    /// Its file, beside the list.
    pub file: String,
}

/// A simple body that one bumps into, in the model's own metres.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Body {
    /// `box`, or `round` for an upright drum.
    pub form: String,
    /// The middle of its foot.
    pub at: [f32; 2],
    /// Wide, high and deep.
    pub size: [f32; 3],
    /// Degrees clockwise, seen from above.
    #[serde(default)]
    pub turn: f32,
    /// How far over the model's foot it begins.
    #[serde(default)]
    pub up: f32,
}

impl Index {
    /// Reads the file.
    pub fn read(file: &str, text: &str) -> Result<Index, Refused> {
        read_format(file, text, 1)
    }

    /// The line about a model.
    pub fn of(&self, model: &str) -> Option<&Listed> {
        self.models.iter().find(|m| m.id == model)
    }
}

/// A corner of a model's triangle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Corner {
    /// Where it is, in metres: to the right, up and to the front, as glTF has them.
    pub at: [f32; 3],
    /// Which way the model's skin looks there.
    pub way: [f32; 3],
    /// Its colour as the eye sees it.
    pub colour: [u8; 3],
    /// Does it give light, as the glass of a lamp?
    pub glows: bool,
    /// Which of the model's paints it has.
    pub paint: u8,
}

/// The triangles of a model, three corners each.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Model {
    /// The corners.
    pub corners: Vec<Corner>,
    /// The ids of its parts, and the corner that each begins with.
    pub parts: Vec<(String, usize)>,
    /// The ids of its paints.
    pub paints: Vec<String>,
}

/// More than this in one model is a mistake: the Atlas allows 20,000.
const MOST_TRIANGLES: usize = 40_000;

impl Model {
    /// Reads a `.glb`. It has to be as simple as those that the Atlas makes from its shapes: parts that are already where
    /// they belong, with positions, normals and one colour each. Anything else is refused in words.
    pub fn read(file: &str, bytes: &[u8]) -> Result<Model, Refused> {
        Glb::open(file, bytes)?.model()
    }

    /// The corners of the parts whose ids begin like this.
    pub fn part<'a>(&'a self, id: &'a str) -> impl Iterator<Item = &'a Corner> {
        let ends = self.parts.iter().skip(1).map(|(_, n)| *n);
        let ends = ends.chain([self.corners.len()]);
        let parts = self.parts.iter().zip(ends);
        let these = parts.filter(move |((name, _), _)| name.starts_with(id));
        these.flat_map(|((_, from), to)| &self.corners[*from..to])
    }

    /// The same without the parts whose ids begin like this.
    pub fn without(&self, id: &str) -> Model {
        let ends = self.parts.iter().skip(1).map(|(_, n)| *n);
        let ends = ends.chain([self.corners.len()]);
        let mut left = Model {
            paints: self.paints.clone(),
            ..Model::default()
        };
        for ((name, from), to) in self.parts.iter().zip(ends) {
            if !name.starts_with(id) {
                left.parts.push((name.clone(), left.corners.len()));
                left.corners.extend(&self.corners[*from..to]);
            }
        }
        left
    }

    /// The lowest and the highest corner.
    pub fn bounds(&self) -> [[f32; 3]; 2] {
        let start = [[f32::MAX; 3], [f32::MIN; 3]];
        self.corners.iter().fold(start, |[low, high], c| {
            [
                [0, 1, 2].map(|k| low[k].min(c.at[k])),
                [0, 1, 2].map(|k| high[k].max(c.at[k])),
            ]
        })
    }
}

/// A `.glb` that is being read.
struct Glb<'a> {
    file: &'a str,
    json: Value,
    data: &'a [u8],
}

impl<'a> Glb<'a> {
    fn open(file: &'a str, bytes: &'a [u8]) -> Result<Glb<'a>, Refused> {
        let word = |at: usize| {
            let four = bytes.get(at..at + 4)?.try_into().ok()?;
            Some(u32::from_le_bytes(four) as usize)
        };
        const GLTF: usize = 0x4654_6c67;
        const JSON: usize = 0x4e4f_534a;
        const DATA: usize = 0x004e_4942;
        let chunk = |at: usize, kind: usize| {
            (word(at + 4)? == kind).then_some(())?;
            bytes.get(at + 8..(at + 8).checked_add(word(at)?)?)
        };
        if word(0) != Some(GLTF) || word(4) != Some(2) {
            return refuse(format!("{file}: not a .glb of glTF 2"));
        }
        let parts = chunk(12, JSON).and_then(|j| Some((j, chunk(20 + j.len(), DATA)?)));
        let Some((json, data)) = parts else {
            return refuse(format!("{file}: it ends too early"));
        };
        let json: Value =
            serde_json::from_slice(json).map_err(|e| Refused(format!("{file}: {e}")))?;
        if json["extensionsRequired"].is_array() {
            return refuse(format!("{file}: it needs an extension of glTF"));
        }
        Ok(Glb { file, json, data })
    }

    fn model(&self) -> Result<Model, Refused> {
        for node in list(&self.json["nodes"]) {
            if ["matrix", "translation", "rotation", "scale"]
                .iter()
                .any(|k| !node[k].is_null())
            {
                return refuse(format!(
                    "{}: this engine can't move the parts of a model yet",
                    self.file
                ));
            }
        }
        let mut corners = vec![];
        let mut parts = vec![];
        let meshes = list(&self.json["meshes"]);
        for (mesh, part) in meshes.flat_map(|m| list(&m["primitives"]).map(move |p| (m, p))) {
            parts.push((mesh["name"].as_str().unwrap_or("").into(), corners.len()));
            if part["mode"].as_u64().unwrap_or(4) != 4 {
                return refuse(format!("{}: not only triangles", self.file));
            }
            let at = self.vectors(&part["attributes"]["POSITION"])?;
            let ways = self.vectors(&part["attributes"]["NORMAL"])?;
            let colour = self.colour(&part["material"]);
            let glows = self.glows(&part["material"]);
            let paint = part["material"].as_u64().unwrap_or(0).min(255) as u8;
            for n in self.numbers(&part["indices"])? {
                let (Some(at), Some(way)) = (at.get(n), ways.get(n)) else {
                    return refuse(format!("{}: corner {n} isn't there", self.file));
                };
                corners.push(Corner {
                    at: *at,
                    way: *way,
                    colour,
                    glows,
                    paint,
                });
            }
        }
        if corners.is_empty() || corners.len() % 3 != 0 || corners.len() > MOST_TRIANGLES * 3 {
            let count = corners.len() / 3;
            return refuse(format!("{}: {count} triangles", self.file));
        }
        let names = list(&self.json["materials"]).map(|m| m["name"].as_str().unwrap_or(""));
        Ok(Model {
            corners,
            parts,
            paints: names.map(String::from).collect(),
        })
    }

    /// The bytes of a list of numbers, with the size of each group of them that lie together.
    fn accessor(
        &self,
        n: &Value,
        kind: &str,
        sizes: &[(u64, usize)],
    ) -> Result<Vec<&[u8]>, Refused> {
        let wrong = |what: &str| Refused(format!("{}: {what}", self.file));
        let num = |v: &Value| v.as_u64().unwrap_or(0) as usize;
        let list = &self.json["accessors"][n.as_u64().ok_or(wrong("a list is missing"))? as usize];
        let view = &self.json["bufferViews"][num(&list["bufferView"])];
        let size = sizes
            .iter()
            .find(|(t, _)| list["componentType"].as_u64() == Some(*t));
        let Some((_, size)) = size.filter(|_| list["type"] == kind && !view.is_null()) else {
            return Err(wrong("numbers of a kind that this engine doesn't read"));
        };
        let from = num(&view["byteOffset"]) + num(&list["byteOffset"]);
        let step = view["byteStride"].as_u64().map_or(*size, |s| s as usize);
        (0..num(&list["count"]))
            .map(|k| {
                let at = k.checked_mul(step).and_then(|s| s.checked_add(from));
                at.and_then(|at| self.data.get(at..at.checked_add(*size)?))
                    .ok_or(wrong("it ends too early"))
            })
            .collect()
    }

    fn vectors(&self, n: &Value) -> Result<Vec<[f32; 3]>, Refused> {
        let groups = self.accessor(n, "VEC3", &[(5126, 12)])?;
        let all: Vec<[f32; 3]> = groups
            .into_iter()
            .map(|b| [0, 4, 8].map(|k| f32::from_le_bytes([b[k], b[k + 1], b[k + 2], b[k + 3]])))
            .collect();
        // A kilometre is larger than anything that one could walk around.
        if all
            .iter()
            .flatten()
            .any(|v| !v.is_finite() || v.abs() > 1000.0)
        {
            return refuse(format!("{}: a corner lies nowhere", self.file));
        }
        Ok(all)
    }

    fn numbers(&self, n: &Value) -> Result<Vec<usize>, Refused> {
        let groups = self.accessor(n, "SCALAR", &[(5121, 1), (5123, 2), (5125, 4)])?;
        let whole = |b: &[u8]| b.iter().rev().fold(0, |sum, v| sum << 8 | usize::from(*v));
        Ok(groups.into_iter().map(whole).collect())
    }

    fn material(&self, n: &Value) -> &Value {
        &self.json["materials"][n.as_u64().unwrap_or(u64::MAX) as usize]
    }

    fn glows(&self, n: &Value) -> bool {
        let light = &self.material(n)["emissiveFactor"];
        list(light).any(|v| v.as_f64().is_some_and(|v| v > 0.0))
    }

    /// A material's colour. glTF has it as light, and everything in this engine as the eye sees it.
    fn colour(&self, n: &Value) -> [u8; 3] {
        let light = &self.material(n)["pbrMetallicRoughness"]["baseColorFactor"];
        [0, 1, 2].map(|k| {
            let v = light[k].as_f64().unwrap_or(1.0).clamp(0.0, 1.0);
            let seen = if v <= 0.003_130_8 {
                v * 12.92
            } else {
                1.055 * v.powf(1.0 / 2.4) - 0.055
            };
            (seen * 255.0).round() as u8
        })
    }
}

fn list(v: &Value) -> impl Iterator<Item = &Value> {
    v.as_array().into_iter().flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One triangle, packed the way the Atlas does it.
    fn triangle(nodes: &str) -> Vec<u8> {
        let mut data: Vec<u8> = vec![];
        for v in [0.0f32, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 2.0, 0.0] {
            data.extend(v.to_le_bytes());
        }
        for _ in 0..3 {
            for v in [0.0f32, 0.0, 1.0] {
                data.extend(v.to_le_bytes());
            }
        }
        data.extend([0, 0, 1, 0, 2, 0, 0, 0]);
        let mut json = format!(
            r#"{{"asset":{{"version":"2.0"}},"nodes":{nodes},
            "meshes":[{{"primitives":[{{"attributes":{{"POSITION":0,"NORMAL":1}},"indices":2,"material":0}}]}}],
            "materials":[{{"pbrMetallicRoughness":{{"baseColorFactor":[1,0.2140411,0,1]}}}}],
            "accessors":[{{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3"}},
                {{"bufferView":1,"componentType":5126,"count":3,"type":"VEC3"}},
                {{"bufferView":2,"componentType":5123,"count":3,"type":"SCALAR"}}],
            "bufferViews":[{{"byteLength":36}},{{"byteOffset":36,"byteLength":36}},{{"byteOffset":72,"byteLength":6}}]}}"#
        );
        while json.len() % 4 != 0 {
            json.push(' ');
        }
        let mut out = b"glTF".to_vec();
        let all = 12 + 8 + json.len() + 8 + data.len();
        for v in [2, all, json.len(), 0x4e4f_534a] {
            out.extend((v as u32).to_le_bytes());
        }
        out.extend(json.as_bytes());
        for v in [data.len(), 0x004e_4942] {
            out.extend((v as u32).to_le_bytes());
        }
        out.extend(data);
        out
    }

    #[test]
    fn a_triangle_comes_out_with_its_colour() {
        let model = Model::read("a.glb", &triangle("[{\"mesh\":0}]")).unwrap();
        assert_eq!(model.bounds(), [[0.0; 3], [1.0, 2.0, 0.0]]);
        assert_eq!(model.corners[2].way, [0.0, 0.0, 1.0]);
        assert_eq!(model.corners[0].colour, [255, 127, 0], "not as light");
    }

    #[test]
    fn a_broken_file_is_refused_and_never_stops_the_engine() {
        let whole = triangle("[{\"mesh\":0}]");
        for end in 0..whole.len() - 8 {
            assert!(Model::read("a.glb", &whole[..end]).is_err(), "{end} bytes");
        }
        let turned = triangle("[{\"mesh\":0,\"scale\":[2,2,2]}]");
        let why = Model::read("a.glb", &turned).unwrap_err();
        assert!(why.0.contains("move the parts"), "{why}");
        for n in 0..whole.len() {
            let mut bent = whole.clone();
            bent[n] ^= 0x55;
            let _ = Model::read("a.glb", &bent);
        }
    }
}
