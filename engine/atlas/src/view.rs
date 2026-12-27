//! `views/<id>.json`: the Atlas's own picture of a town, and how it lies over the layout.

use crate::{Point, Refused, refuse};
use serde::Deserialize;

const FORMAT: u32 = 1;

#[derive(Deserialize)]
struct FrameOf {
    from: Point,
    scale: f64,
}

#[derive(Deserialize)]
struct File {
    format: u32,
    id: String,
    size: Point,
    frame: FrameOf,
    #[serde(default)]
    lamps: Vec<Point>,
}

/// How a town's picture lies over its layout: picture = (layout - from) x scale.
#[derive(Debug, Clone, PartialEq)]
pub struct View {
    /// The place's id.
    pub id: String,
    /// The picture's units, 640 x 400 as a rule.
    pub size: Point,
    /// The layout point at the picture's top left corner.
    pub from: Point,
    /// Picture units in one layout unit.
    pub scale: f64,
    /// Where light comes from at night, in picture units.
    pub lamps: Vec<Point>,
}

impl View {
    /// Reads and checks the file.
    pub fn read(file: &str, text: &str) -> Result<View, Refused> {
        let raw: File = serde_json::from_str(text).map_err(|e| Refused(format!("{file}: {e}")))?;
        if raw.format != FORMAT {
            return refuse(format!(
                "{file}: format {}, and this engine reads format {FORMAT}",
                raw.format
            ));
        }
        if raw.frame.scale <= 0.0 || raw.size.iter().any(|v| *v <= 0.0) {
            return refuse(format!("{file}: its frame is empty"));
        }
        Ok(View {
            id: raw.id,
            size: raw.size,
            from: raw.frame.from,
            scale: raw.frame.scale,
            lamps: raw.lamps,
        })
    }

    /// Where a layout point is on the picture.
    pub fn picture(&self, [x, y]: Point) -> Point {
        [
            (x - self.from[0]) * self.scale,
            (y - self.from[1]) * self.scale,
        ]
    }

    /// Which layout point a spot of the picture is.
    pub fn layout(&self, [x, y]: Point) -> Point {
        [x / self.scale + self.from[0], y / self.scale + self.from[1]]
    }
}
