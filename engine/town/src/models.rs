//! Things that the Atlas has a model of (`models/` there), standing where it says.

use crate::geometry::V2;
use crate::raise::Raising;
use crate::solid::Solid;
use crate::steps::pause;
use crate::thing::{SourceId, Stand, Thing};
use crate::wells::Step;
use atlas::{Body, Model, Placed};
use std::sync::Arc;

/// A model with what one bumps into.
#[derive(Debug, Clone)]
pub struct Shape {
    /// Its id.
    pub id: String,
    /// Its triangles.
    pub model: Model,
    /// The same with fewer triangles, where the Atlas has that.
    pub light: Option<Model>,
    /// What one bumps into. Nothing where the Atlas doesn't say: then it is the whole model.
    pub solid: Option<Vec<Body>>,
}

/// A model that stands in a town.
#[derive(Debug, Clone)]
pub struct Standing {
    /// What it is, by the words of the Atlas's `kinds.json`.
    pub kind: String,
    /// The model.
    pub shape: Arc<Shape>,
    /// Do many of it stand in rows along the roads?
    pub row: bool,
}

impl Shape {
    /// The model with few triangles, or the only one there is.
    pub fn light(&self) -> &Model {
        self.light.as_ref().unwrap_or(&self.model)
    }
}

/// A spot of a model on the ground of the town: glTF has its front in the south, and a thing at 0 looks north.
pub fn turned(t: &Thing, [x, z]: V2) -> V2 {
    let (s, c) = t.turn.sin_cos();
    [t.x - x * c + z * s, t.z - x * s - z * c]
}

/// Stands models up in a row, all alike, right where the Atlas has them.
pub(crate) async fn line_up(
    r: &mut Raising<'_>,
    kind: &str,
    shape: &Arc<Shape>,
    at: impl Iterator<Item = (V2, f32)>,
    source: SourceId,
) {
    let model = r.models.len() as u16;
    r.models.push(Standing {
        kind: kind.into(),
        shape: shape.clone(),
        row: true,
    });
    for (n, (at, faces)) in at.enumerate() {
        if n.is_multiple_of(32) {
            pause().await;
        }
        put(r, model, shape, at, faces, source);
    }
}

/// Stands a model up right at the Atlas's spot, on a street too, and says where a visitor stands before it.
pub(crate) fn stand(
    r: &mut Raising<'_>,
    placed: &Placed,
    shape: &Arc<Shape>,
    at: V2,
    source: SourceId,
) -> V2 {
    let model = r.models.len() as u16;
    r.models.push(Standing {
        kind: placed.kind.clone(),
        shape: shape.clone(),
        row: false,
    });
    let deep = put(r, model, shape, at, placed.faces, source);
    [at[0], at[1] + deep / 2.0 + 1.5]
}

/// Puts one there, and says how deep it is.
fn put(
    r: &mut Raising<'_>,
    model: u16,
    shape: &Shape,
    at: V2,
    faces: f32,
    source: SourceId,
) -> f32 {
    let [low, high] = shape.model.bounds();
    let size = [0, 1, 2].map(|k| high[k] - low[k]);
    let t = Thing {
        stand: Stand::Model(model),
        x: at[0],
        z: at[1],
        w: size[0],
        d: size[2],
        turn: faces.to_radians(),
        high: size[1],
        source,
        lot: None,
    };
    // One walks under what is higher than one's head.
    let low = |s: &Step| s.up[0] < crate::furniture::HEAD;
    r.bodies
        .extend(bodies(&t, shape).into_iter().filter(low).map(|s| s.solid));
    r.things.push(t);
    size[2]
}

/// What one bumps into where a model stands, with its bottom and its top.
pub(crate) fn bodies(t: &Thing, shape: &Shape) -> Vec<Step> {
    let [low, high] = shape.model.bounds();
    let whole = [Body {
        form: "box".into(),
        at: [(low[0] + high[0]) / 2.0, (low[2] + high[2]) / 2.0],
        size: [0, 1, 2].map(|k| high[k] - low[k]),
        turn: 0.0,
        up: 0.0,
    }];
    let all = shape.solid.as_deref().unwrap_or(&whole).iter();
    all.map(|b| {
        let at = turned(t, b.at);
        let solid = match b.form.as_str() {
            "round" => Solid::Round {
                at,
                r: b.size[0].max(b.size[2]) / 2.0,
            },
            _ => Solid::Box {
                at,
                half: [b.size[0] / 2.0, b.size[2] / 2.0],
                turn: (t.turn + b.turn.to_radians()).sin_cos().into(),
            },
        };
        Step {
            solid,
            up: [b.up, b.up + b.size[1]],
            thin: b.size[0].min(b.size[2]) < 0.2,
        }
    })
    .collect()
}
