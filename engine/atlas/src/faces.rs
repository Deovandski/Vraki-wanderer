//! The faces of the people.
//!
//! The Atlas's light models are for whoever stands across a street, so their heads have no eyes. Its full ones have, with
//! seven times as many triangles as this engine needs. So whoever packs the models takes the eyes, the brows and the
//! mouths out of the full ones, as they are, and whoever paints somebody puts them on the light one.

use crate::models::{Corner, Model};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// How the ids of the parts of a face begin.
const PARTS: [&str; 5] = [
    "head-eye",
    "head-iris",
    "head-pupil",
    "head-brow",
    "head-mouth",
];
/// A part with more triangles than this is no detail.
const MOST: usize = 40;
/// Only what looks to the front counts: nobody sees the back of an eye.
const FRONT: f32 = 0.12;
/// So many metres before the skin of a light head, which isn't quite as round.
const BEFORE: f32 = 0.005;
/// Corners are kept in tenths of a millimetre.
const FINE: f32 = 10_000.0;

/// Many faces, and whose they are.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Faces {
    faces: Vec<Vec<Feature>>,
    /// The number of each model's face, by its id.
    of: BTreeMap<String, usize>,
}

/// An eye, a brow or a mouth.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Feature {
    part: String,
    paint: String,
    colour: [u8; 3],
    /// Its corners, one after the other.
    at: Vec<i16>,
}

impl Faces {
    /// Takes the face of one more model: what its full one has and its light one lacks.
    pub fn take(&mut self, id: &str, full: &Model, light: &Model) {
        let ends = full.parts.iter().skip(1).map(|(_, n)| *n);
        let ends = ends.chain([full.corners.len()]);
        let mut face = vec![];
        for ((part, from), to) in full.parts.iter().zip(ends) {
            let known = light.parts.iter().any(|(p, _)| p == part);
            let ours = PARTS.iter().any(|p| part.starts_with(p));
            if known || !ours || (to - from) / 3 > MOST {
                continue;
            }
            let corners = &full.corners[*from..to];
            let front = corners
                .as_chunks::<3>()
                .0
                .iter()
                .filter(|t| t.iter().map(|c| c.way[2]).sum::<f32>() > FRONT * 3.0);
            let at: Vec<i16> = front
                .flatten()
                .flat_map(|c| c.at.map(|v| (v * FINE).round() as i16))
                .collect();
            let first = corners[0];
            let paint = full.paints.get(usize::from(first.paint));
            face.push(Feature {
                part: part.clone(),
                paint: paint.cloned().unwrap_or_default(),
                colour: first.colour,
                at,
            });
        }
        if face.is_empty() {
            return;
        }
        let known = self.faces.iter().position(|f| *f == face);
        let n = known.unwrap_or_else(|| {
            self.faces.push(face);
            self.faces.len() - 1
        });
        self.of.insert(id.into(), n);
    }

    /// Gives a light model its face.
    pub fn give(&self, id: &str, model: &mut Model) {
        let face = self.of.get(id).and_then(|n| self.faces.get(*n));
        for f in face.into_iter().flatten() {
            let known = model.paints.iter().position(|p| *p == f.paint);
            let paint = known.unwrap_or_else(|| {
                model.paints.push(f.paint.clone());
                model.paints.len() - 1
            });
            model.parts.push((f.part.clone(), model.corners.len()));
            let corners = f.at.as_chunks::<3>().0.iter();
            model.corners.extend(corners.map(|at| Corner {
                at: [
                    f32::from(at[0]) / FINE,
                    f32::from(at[1]) / FINE,
                    f32::from(at[2]) / FINE + BEFORE,
                ],
                way: [0.0, 0.0, 1.0],
                colour: f.colour,
                glows: false,
                paint: paint as u8,
            }));
        }
    }
}
