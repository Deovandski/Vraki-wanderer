//! Things that the Atlas has a model of (`models/` there), standing where it says.

use crate::geometry::V2;
use crate::raise::Raising;
use crate::solid::Solid;
use crate::thing::{SourceId, Stand, Thing};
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
}

/// A spot of a model on the ground of the town: glTF has its front in the south, and a thing at 0 looks north.
pub fn turned(t: &Thing, [x, z]: V2) -> V2 {
    let (s, c) = t.turn.sin_cos();
    [t.x - x * c + z * s, t.z - x * s - z * c]
}

/// Stands a model up at a spot, and says where a visitor stands before it.
pub(crate) fn stand(
    r: &mut Raising<'_>,
    placed: &Placed,
    shape: &Arc<Shape>,
    at: V2,
    source: SourceId,
) -> V2 {
    let [low, high] = shape.model.bounds();
    let size = [0, 1, 2].map(|k| high[k] - low[k]);
    let at = r.settle(at, size[0].max(size[2]) / 2.0);
    let t = Thing {
        stand: Stand::Model(r.models.len() as u16),
        x: at[0],
        z: at[1],
        w: size[0],
        d: size[2],
        turn: placed.faces.to_radians(),
        high: size[1],
        source,
        lot: None,
    };
    r.models.push(Standing {
        kind: placed.kind.clone(),
        shape: shape.clone(),
    });
    let whole = [Body {
        form: "box".into(),
        at: [(low[0] + high[0]) / 2.0, (low[2] + high[2]) / 2.0],
        size,
        turn: 0.0,
    }];
    for b in shape.solid.as_deref().unwrap_or(&whole) {
        let at = turned(&t, b.at);
        r.bodies.push(match b.form.as_str() {
            "round" => Solid::Round {
                at,
                r: b.size[0].max(b.size[2]) / 2.0,
            },
            _ => Solid::Box {
                at,
                half: [b.size[0] / 2.0, b.size[2] / 2.0],
                turn: (t.turn + b.turn.to_radians()).sin_cos().into(),
            },
        });
    }
    r.things.push(t);
    [at[0], at[1] + size[2] / 2.0 + 1.5]
}
