//! A try at reading the shape of a thing from data, for docs/PIPELINE.md. Only `inspect` has it, so the walk is not
//! any larger for it, and its format is a proposal until the Atlas has one.
//!
//! Four shapes are enough for most of what stands in a town: boxes, rings (a wall, a cone, a disc), balls and tubes.
//! A file with a word or a shape that this doesn't know is refused, as everywhere in this engine.

use look::{Mesh, TEXELS, Vertex};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::f32::consts::TAU;
use std::path::Path;
use town::Thing;

/// The most corners one thing may have: a town shows hundreds of things at once.
const MOST: usize = 9000;
/// The most materials.
const MOST_MATERIALS: usize = 8;

/// A thing, in metres around the middle of its foot.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shape {
    #[serde(rename = "_about")]
    _about: Vec<String>,
    format: u8,
    #[serde(rename = "id")]
    _id: String,
    /// The Atlas's id of the place it stands at.
    pub place: String,
    #[serde(rename = "name")]
    _name: String,
    basis: Basis,
    source: String,
    #[serde(rename = "size_basis")]
    _size_basis: Basis,
    size_source: String,
    #[serde(rename = "not_shown")]
    _not_shown: Vec<String>,
    materials: BTreeMap<String, Material>,
    parts: Vec<Part>,
}

/// Where a fact is from, in the Atlas's own words.
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Basis {
    Drawn,
    Stated,
    Proposed,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Material {
    colour: String,
    grain: Grain,
}

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
enum Grain {
    Plain,
    Blocks,
    Ripples,
}

#[derive(Deserialize)]
#[serde(tag = "shape", rename_all = "lowercase", deny_unknown_fields)]
enum Part {
    Box {
        #[serde(rename = "is")]
        _is: String,
        at: [f32; 3],
        size: [f32; 3],
        material: String,
    },
    Ring {
        #[serde(rename = "is")]
        _is: String,
        radius: [f32; 2],
        y: [f32; 2],
        sides: u8,
        material: String,
    },
    Ball {
        #[serde(rename = "is")]
        _is: String,
        at: [f32; 3],
        size: [f32; 3],
        material: String,
    },
    Tube {
        #[serde(rename = "is")]
        _is: String,
        points: Vec<[f32; 3]>,
        radius: [f32; 2],
        material: String,
    },
}

/// The corners of a thing in its own metres, each with the number of its material.
struct Draft {
    corners: Vec<([f32; 3], [f32; 2], f32, u8)>,
    material: u8,
}

impl Draft {
    /// Four corners in a row around a face. Its light comes from which way it looks.
    fn face(&mut self, q: [[f32; 3]; 4], uv: [[f32; 2]; 4]) {
        let [a, b, c, d] = q;
        let (u, v) = (minus(c, a), minus(d, b));
        let n = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        let long = n[0].hypot(n[1]).hypot(n[2]).max(1e-6);
        let shade = 0.78 + 0.14 * (n[1] / long).abs() + 0.08 * (n[0] / long).abs();
        for k in [0, 1, 2, 0, 2, 3] {
            self.corners.push((q[k], uv[k], shade, self.material));
        }
    }

    /// Between two loops of as many corners.
    fn band(&mut self, low: &[[f32; 3]], high: &[[f32; 3]], times: [f32; 2]) {
        let n = low.len();
        for k in 0..n {
            let next = (k + 1) % n;
            let (u0, u1) = (
                k as f32 / n as f32 * times[0],
                (k + 1) as f32 / n as f32 * times[0],
            );
            self.face(
                [low[k], low[next], high[next], high[k]],
                [[u0, times[1]], [u1, times[1]], [u1, 0.0], [u0, 0.0]],
            );
        }
    }

    fn part(&mut self, part: &Part) -> Result<(), String> {
        const AROUND: usize = 12;
        const STEPS: usize = 7;
        let circle = |r: [f32; 2], y: f32, n: usize| -> Vec<[f32; 3]> {
            (0..n)
                .map(|k| {
                    let (s, c) = (k as f32 / n as f32 * TAU).sin_cos();
                    [c * r[0], y, s * r[1]]
                })
                .collect()
        };
        match part {
            Part::Box { at, size, .. } => {
                let [w, h, d] = size.map(|v| v / 2.0);
                let level = |y: f32| {
                    [(-w, -d), (w, -d), (w, d), (-w, d)].map(|(x, z)| plus(*at, [x, y, z]))
                };
                let (low, high) = (level(-h), level(h));
                self.band(&low, &high, [4.0, 1.0]);
                self.face(high, [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]);
            }
            Part::Ring {
                radius, y, sides, ..
            } => {
                let sides = usize::from(*sides);
                if !(3..=32).contains(&sides) {
                    return Err(format!("a ring has 3 to 32 sides, not {sides}"));
                }
                let [low, high] = [0, 1].map(|k| circle([radius[k]; 2], y[k], sides));
                let long = (radius[0] - radius[1]).abs().max((y[1] - y[0]).abs());
                self.band(&low, &high, [(radius[0] * 2.0).round(), long.max(0.4)]);
            }
            Part::Ball { at, size, .. } => {
                let [w, h, d] = size.map(|v| v / 2.0);
                let level = |k: usize| {
                    let (s, c) = ((k as f32 / STEPS as f32 - 0.5) * TAU / 2.0).sin_cos();
                    let mut loop_ = circle([w * c, d * c], h * s, AROUND);
                    loop_.iter_mut().for_each(|p| *p = plus(*p, *at));
                    loop_
                };
                for k in 0..STEPS {
                    self.band(&level(k), &level(k + 1), [4.0, 1.0]);
                }
            }
            Part::Tube { points, radius, .. } => {
                let last = points.len().checked_sub(1).filter(|n| *n > 0);
                let last = last.ok_or("a tube has two points or more")?;
                let level = |k: usize| {
                    let r = radius[0] + (radius[1] - radius[0]) * k as f32 / last as f32;
                    // Across the way it goes, which is good enough for one that doesn't turn sharply.
                    let way = minus(points[(k + 1).min(last)], points[k.saturating_sub(1)]);
                    let flat = way[1].abs() < way[0].hypot(way[2]);
                    let mut loop_ = circle([r; 2], 0.0, 6);
                    for p in &mut loop_ {
                        if flat {
                            *p = [p[0], p[2], 0.0];
                        }
                        *p = plus(*p, points[k]);
                    }
                    loop_
                };
                for k in 0..last {
                    self.band(&level(k), &level(k + 1), [1.0, 1.0]);
                }
            }
        }
        Ok(())
    }
}

fn plus(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn minus(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

impl Part {
    fn material(&self) -> &str {
        match self {
            Part::Box { material, .. }
            | Part::Ring { material, .. }
            | Part::Ball { material, .. }
            | Part::Tube { material, .. } => material,
        }
    }
}

impl Shape {
    /// Reads one, and refuses it when anything in it is unknown, missing or too much.
    pub fn read(file: &Path) -> Result<Shape, String> {
        let say = |e: &dyn std::fmt::Display| format!("{}: {e}", file.display());
        let text = std::fs::read_to_string(file).map_err(|e| say(&e))?;
        let shape: Shape = serde_json::from_str(&text).map_err(|e| say(&e))?;
        if shape.format != 1 {
            return Err(say(&format!("format {} is not known here", shape.format)));
        }
        let lore = !matches!(shape.basis, Basis::Proposed);
        if (lore && shape.source.is_empty()) || shape.size_source.is_empty() {
            return Err(say(&"it doesn't say where it is from"));
        }
        if shape.materials.len() > MOST_MATERIALS {
            return Err(say(&format!("more than {MOST_MATERIALS} materials")));
        }
        shape.draft().map_err(|e| say(&e))?;
        Ok(shape)
    }

    fn draft(&self) -> Result<Draft, String> {
        let mut draft = Draft {
            corners: Vec::new(),
            material: 0,
        };
        for part in &self.parts {
            let name = part.material();
            let n = self.materials.keys().position(|k| k == name);
            draft.material = n.ok_or(format!("there is no material called {name}"))? as u8;
            draft.part(part)?;
            if draft.corners.len() > MOST {
                return Err(format!("more than {MOST} corners"));
            }
        }
        let whole = |c: &([f32; 3], [f32; 2], f32, u8)| c.0.iter().all(|v| v.is_finite());
        if !draft.corners.iter().all(whole) {
            return Err("a number in it is too large".into());
        }
        Ok(draft)
    }

    /// Adds it to a mesh, where a thing stands. Its materials are the textures from `first` on.
    pub fn stand(&self, mesh: &mut Mesh, t: &Thing, first: u8) -> Result<(), String> {
        let (s, c) = t.turn.sin_cos();
        for ([x, y, z], uv, shade, material) in self.draft()?.corners {
            mesh.corners.push(Vertex {
                at: [t.x + x * c - z * s, y, t.z + x * s + z * c],
                uv,
                side: 0.0,
                layer: first + material,
                shade,
            });
        }
        Ok(())
    }

    /// Paints its materials over the textures from `first` on.
    pub fn colour(&self, textures: &mut [u8], first: u8) -> Result<(), String> {
        let page = TEXELS * TEXELS * 4;
        for (n, (name, m)) in self.materials.iter().enumerate() {
            let hex = m.colour.strip_prefix('#').filter(|h| h.len() == 6);
            let rgb = hex.and_then(|h| u32::from_str_radix(h, 16).ok());
            let rgb = rgb.ok_or(format!("{name}: {} is no colour", m.colour))?;
            let at = (usize::from(first) + n) * page;
            for (k, texel) in textures[at..at + page]
                .as_chunks_mut::<4>()
                .0
                .iter_mut()
                .enumerate()
            {
                let light = m.grain.light(k % TEXELS, k / TEXELS);
                for (shift, v) in [16, 8, 0].into_iter().zip(texel.iter_mut()) {
                    *v = (f32::from((rgb >> shift) as u8) * light).min(255.0) as u8;
                }
                texel[3] = 255;
            }
        }
        Ok(())
    }
}

impl Grain {
    /// How light one texel is.
    fn light(self, x: usize, y: usize) -> f32 {
        match self {
            Grain::Plain => 1.0,
            Grain::Blocks => {
                let row = y / 8;
                let joint = y.is_multiple_of(8) || (x + row % 2 * 8).is_multiple_of(16);
                if joint {
                    0.75
                } else {
                    0.96 + (row * 5 + x / 16) as f32 % 3.0 * 0.03
                }
            }
            Grain::Ripples => {
                if (x / 3 + y / 2 * 5).is_multiple_of(7) {
                    1.2
                } else {
                    1.0
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> String {
        let file = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../docs/atlas/examples/sanbi-fountain.json");
        std::fs::read_to_string(file).expect("the example is there")
    }

    #[test]
    fn the_example_is_whole() {
        let shape: Shape = serde_json::from_str(&example()).expect("it reads");
        let corners = shape.draft().expect("it can be built").corners;
        assert!((300..MOST).contains(&corners.len()), "{}", corners.len());
        let lowest = corners.iter().map(|c| c.0[1]).fold(f32::MAX, f32::min);
        assert!(lowest >= 0.0, "{lowest}");
    }

    #[test]
    fn a_word_nobody_knows_is_refused() {
        for (old, new) in [
            ("\"shape\": \"ball\"", "\"shape\": \"blob\""),
            ("\"grain\": \"blocks\"", "\"grain\": \"https\""),
            ("\"format\": 1,", "\"format\": 1, \"script\": \"\","),
        ] {
            let text = example().replacen(old, new, 1);
            assert!(serde_json::from_str::<Shape>(&text).is_err(), "{new}");
        }
        let text = example().replacen("\"material\": \"skin\"", "\"material\": \"fur\"", 1);
        let shape: Shape = serde_json::from_str(&text).expect("it reads");
        assert!(shape.draft().is_err());
    }
}
