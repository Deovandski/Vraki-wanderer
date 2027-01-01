//! `drafts/sides.json`: the second views of a place. This engine reads the insides of buildings in it: which floors there
//! are, the rooms of each, and where one goes from one to the next. It also reads the public ways through a closed town.

use crate::{Refused, refuse};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A second view: a building cut open, or one floor of a building seen from above.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Side {
    /// Its id.
    pub id: String,
    /// What it shows: `floor`, `tower`, `embassy`, `grounds`, `outside` and others.
    pub side: String,
    /// The floor's name.
    #[serde(default)]
    pub name: Option<String>,
    /// Its line in the file.
    #[serde(default)]
    pub line: u32,
    /// Where the Atlas took it from, in its own words.
    #[serde(default)]
    pub source: String,
}

/// A named spot of a view, in the pixels of its picture.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dot {
    /// The view it is in.
    #[serde(alias = "side")]
    pub view: String,
    /// Its id.
    pub id: String,
    /// `gate`, `stairs` or `landmark`.
    pub kind: String,
    /// Its name.
    pub name: Option<String>,
    /// Where it is. On a building that is cut open the second number is the floor one stands on.
    pub at: [f32; 2],
}

/// One side of a door between two views, or between a town and a view.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Door {
    /// The view or the town it is in.
    pub view: String,
    /// Its id.
    pub id: String,
    /// The place or the spot it is at.
    #[serde(default)]
    pub point: Option<String>,
    /// Or where it is.
    #[serde(default)]
    pub at: Option<[f32; 2]>,
    /// Its name.
    #[serde(default)]
    pub name: Option<String>,
    /// The view it leads to.
    pub to: String,
}

/// A level of a building that is cut open.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Floor {
    /// The view it is in.
    pub view: String,
    /// Its id.
    #[serde(default)]
    pub id: String,
    /// Its number: 1 is at the ground.
    pub n: i32,
    /// Its name.
    pub name: String,
    /// Where feet stand.
    pub y: f32,
    /// Where it begins and ends.
    pub x: [f32; 2],
    /// Who it is for: everybody when it isn't said.
    #[serde(default)]
    pub access: Option<String>,
    /// Its line in the file.
    #[serde(default)]
    pub line: u32,
    /// Where the Atlas took it from, in its own words.
    #[serde(default)]
    pub source: String,
}

/// A room of a floor seen from above.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Chamber {
    /// The view it is in.
    pub view: String,
    /// Its id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// What it is for: `kitchen`, `office` and others.
    pub kind: String,
    /// Its outline.
    pub area: Vec<[f32; 2]>,
}

/// Where two rooms of a view open into each other.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Join {
    /// The view.
    pub view: String,
    /// Where.
    pub at: [f32; 2],
}

/// A public way through a town that is closed to visitors, in the numbers of the town's layout.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Path {
    /// The town.
    pub view: String,
    /// Its id.
    pub id: String,
    /// Its name.
    #[serde(default)]
    pub name: Option<String>,
    /// Its line.
    pub points: Vec<crate::Point>,
    /// How sure the Atlas is of it.
    #[serde(default)]
    pub basis: String,
    /// Where the Atlas took it from, in its own words.
    #[serde(default)]
    pub source: String,
    /// Its line in the file.
    #[serde(default)]
    pub line: u32,
}

/// A length in metres, and where it begins and ends on every view that shows it. It gives those views their scale.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Measure {
    /// Its id.
    pub id: String,
    /// How long, or how high.
    pub metres: f32,
    /// How sure the Atlas is of it.
    #[serde(default)]
    pub basis: String,
    /// Where the Atlas took it from, in its own words.
    #[serde(default)]
    pub source: String,
    /// The two ends, for each view.
    #[serde(default)]
    pub spans: BTreeMap<String, [[f32; 2]; 2]>,
    /// The views that are one floor of this height, up to the next.
    #[serde(default)]
    pub storey_of: Vec<String>,
}

/// All of them.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[allow(missing_docs)]
pub struct Sides {
    pub sides: Vec<Side>,
    pub points: Vec<Dot>,
    pub doors: Vec<Door>,
    pub floors: Vec<Floor>,
    pub rooms: Vec<Chamber>,
    pub joins: Vec<Join>,
    #[serde(default)]
    pub ways: Vec<Path>,
    #[serde(default)]
    pub measures: Vec<Measure>,
}

impl Sides {
    /// Reads the file, and keeps what is inside of a building or before a town's mountain.
    pub fn read(file: &str, text: &str) -> Result<Sides, Refused> {
        let mut all: Sides = match serde_json::from_str(text) {
            Ok(all) => all,
            Err(e) => return refuse(format!("{file}: {e}")),
        };
        // The Atlas writes one item per line, so the first item of a list is one line below the list's key.
        let first = |list: &str| {
            let key = format!(" \"{list}\": [");
            text.lines().position(|l| l == key).map_or(0, |n| n + 2)
        };
        let (sides, floors, ways) = (first("sides"), first("floors"), first("ways"));
        let line = |first: usize, n: usize| if first == 0 { 0 } else { (first + n) as u32 };
        for (n, s) in all.sides.iter_mut().enumerate() {
            s.line = line(sides, n);
        }
        for (n, f) in all.floors.iter_mut().enumerate() {
            f.line = line(floors, n);
        }
        for (n, w) in all.ways.iter_mut().enumerate() {
            w.line = line(ways, n);
        }
        let kept = |id: &str| {
            let side = all.sides.iter().find(|s| s.id == id);
            side.is_some_and(|s| {
                ["floor", "tower", "embassy", "grounds", "outside"].contains(&s.side.as_str())
            })
        };
        let views: Vec<String> = all.sides.iter().map(|s| s.id.clone()).collect();
        let views: Vec<String> = views.into_iter().filter(|id| kept(id)).collect();
        let is = |id: &String| views.contains(id);
        all.points.retain(|p| is(&p.view));
        all.doors
            .retain(|d| is(&d.view) || is(&d.to) || d.at.is_some());
        all.floors.retain(|f| is(&f.view));
        all.rooms.retain(|r| is(&r.view));
        all.joins.retain(|j| is(&j.view));
        all.sides.retain(|s| is(&s.id));
        Ok(all)
    }

    /// The view with this id.
    pub fn side(&self, id: &str) -> Option<&Side> {
        self.sides.iter().find(|s| s.id == id)
    }

    /// How many metres one unit of a view is, when a length on it is known.
    pub fn metres_per_unit(&self, view: &str) -> Option<f32> {
        self.measures.iter().find_map(|m| {
            let [a, b] = m.spans.get(view)?;
            let long = (b[0] - a[0]).hypot(b[1] - a[1]);
            (long > 0.0 && m.metres > 0.0).then_some(m.metres / long)
        })
    }

    /// How many metres it is from one end of a view to the other, when the Atlas has measured that.
    pub fn across(&self, view: &str) -> Option<f32> {
        let of = self.measures.iter().find(|m| m.spans.contains_key(view))?;
        (of.metres > 0.0).then_some(of.metres)
    }

    /// How high a floor is, up to the next one.
    pub fn storey(&self, view: &str) -> Option<f32> {
        let mut all = self.measures.iter();
        let of = all.find(|m| m.storey_of.iter().any(|v| v == view))?;
        (of.metres > 0.0).then_some(of.metres)
    }

    /// The view that a place of a town opens into.
    pub fn behind(&self, town: &str, place: &str) -> Option<&Side> {
        let door = |d: &&Door| d.view == town && d.point.as_deref() == Some(place);
        self.side(&self.doors.iter().find(door)?.to)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_insides_are_read_with_their_lines() {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../atlas/drafts/sides.json");
        let text = std::fs::read_to_string(file).unwrap();
        let all = Sides::read("sides.json", &text).unwrap();
        let embassy = all.behind("sanbi", "sanbi-sanbi-embassy").unwrap();
        assert_eq!(embassy.id, "embassy");
        let lines: Vec<&str> = text.lines().collect();
        for s in &all.sides {
            assert!(lines[s.line as usize - 1].contains(&format!("\"id\": \"{}\"", s.id)));
        }
        for f in &all.floors {
            let line = lines[f.line as usize - 1];
            assert!(line.contains(&f.view) && line.contains(&format!("\"n\": {},", f.n)));
        }
        for w in &all.ways {
            assert!(lines[w.line as usize - 1].contains(&format!("\"id\": \"{}\"", w.id)));
        }
        assert!(all.ways.iter().any(|w| w.view == "sundeath"));
        assert!(all.rooms.iter().any(|r| r.id == "parlor"));
        assert!(all.side("triangle-lighthouse").is_none());
        // "Sanbi Castle's house is 40 metres long" (Deovandski, 2026-12-30), and 340 units on the plan of its grounds.
        let unit = all.metres_per_unit("sanbi-castle-grounds").unwrap();
        assert!((unit * 340.0 - 40.0).abs() < 0.01, "{unit}");
        assert!(all.storey("sanbi-castle-1").is_some());
        assert!(all.metres_per_unit("embassy").is_none());
    }
}
