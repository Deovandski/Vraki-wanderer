//! A town cut into squares, so that only what is near the eye is ever drawn.

use crate::{Camera, Mesh};
use std::collections::BTreeMap;
use town::{Shape, Stand, Thing, Town};

/// How wide a square is, in metres.
pub const SQUARE: f32 = 64.0;

/// The address of a square: how many squares east and south of the town's middle.
pub type Square = (i32, i32);

/// The first half of the address of a room, and the second is its number: twice, and one more in the
/// night. No square lies there.
const ROOM: i32 = i32::MIN;

/// The first half of the address of a model of the Atlas, and the second is the number of its thing: twice, and one more
/// for the light model. No square lies there either.
const MODEL: i32 = i32::MIN + 1;

/// From this far on, in metres, one sees the light model of a thing that has one.
const LIGHT_FROM: f32 = 60.0;

/// A town, ready to be painted.
#[derive(Debug, Clone)]
pub struct Scene {
    /// The town itself.
    pub town: Town,
    /// Is it night outside? One sees that through the windows of a room.
    pub dark: bool,
    squares: BTreeMap<Square, Vec<u32>>,
    /// The things that the Atlas has a model of. Each is on its own, for it is painted in one way or another.
    models: Vec<u32>,
    /// The things that something rises from.
    rising: Vec<Thing>,
}

impl Scene {
    /// Sorts a town's things into squares.
    pub fn new(town: Town) -> Scene {
        let mut squares: BTreeMap<Square, Vec<u32>> = BTreeMap::new();
        let mut models = vec![];
        for (n, t) in town.things.iter().enumerate() {
            if matches!(t.stand, Stand::Model(_)) {
                models.push(n as u32);
                continue;
            }
            let at = ((t.x / SQUARE).floor() as i32, (t.z / SQUARE).floor() as i32);
            squares.entry(at).or_default().push(n as u32);
        }
        let moves = |t: &&Thing| matches!(t.stand, Stand::Sight(s) if s.moves());
        Scene {
            rising: town.things.iter().filter(moves).copied().collect(),
            town,
            dark: false,
            squares,
            models,
        }
    }

    /// The squares with something in them that the eye could see, near ones first.
    pub fn in_sight(&self, camera: &Camera) -> Vec<Square> {
        // Inside a room one sees nothing else, and from outside never a room.
        if let Some(room) = self.town.room_around(camera.eye) {
            return vec![(ROOM, room as i32 * 2 + i32::from(self.dark))];
        }
        // A little more than half a square's diagonal: a house stands over its square's border.
        const REACH: f32 = SQUARE * 0.71 + 30.0;
        let reach = ((camera.far + REACH) / SQUARE).ceil() as i32;
        let (cx, cz) = (
            (camera.eye[0] / SQUARE).floor() as i32,
            (camera.eye[2] / SQUARE).floor() as i32,
        );
        let mut seen: Vec<(i32, Square)> = (cz - reach..=cz + reach)
            .flat_map(|j| (cx - reach..=cx + reach).map(move |i| (i, j)))
            .filter(|s| self.squares.contains_key(s))
            .filter(|(i, j)| {
                let middle = |n: i32| (n as f32 + 0.5) * SQUARE;
                let here = [camera.eye[0], camera.eye[2]];
                // No square has things from two parts of a town in it, so its first one speaks for all.
                let first = self.squares[&(*i, *j)][0];
                let t = &self.town.things[first as usize];
                let mid = [middle(*i), middle(*j)];
                self.town.plan.in_reach(here, [t.x, t.z])
                    && !self.town.hides(here, mid, SQUARE / 2.0)
                    && camera.sees(middle(*i), middle(*j), REACH)
            })
            .map(|s| ((s.0 - cx).pow(2) + (s.1 - cz).pow(2), s))
            .collect();
        for n in &self.models {
            let t = &self.town.things[*n as usize];
            let here = [camera.eye[0], camera.eye[2]];
            let away = (t.x - here[0]).hypot(t.z - here[1]);
            let reach = t.w.hypot(t.d) / 2.0;
            let sees = away < camera.far + reach
                && self.town.plan.in_reach(here, [t.x, t.z])
                && !self.town.hides(here, [t.x, t.z], reach)
                && camera.sees(t.x, t.z, reach);
            if sees {
                let light = away > LIGHT_FROM && self.shape(t).is_some_and(|s| s.light.is_some());
                let square = (MODEL, *n as i32 * 2 + i32::from(light));
                seen.push(((away / SQUARE).powi(2) as i32, square));
            }
        }
        seen.sort_unstable();
        seen.into_iter().map(|s| s.1).collect()
    }

    /// The triangles of one square.
    pub fn mesh(&self, square: Square) -> Mesh {
        let mut mesh = Mesh::default();
        if square.0 == ROOM {
            let room = self.town.rooms.get(square.1 as usize / 2);
            room.into_iter()
                .flat_map(|r| &r.things)
                .for_each(|t| mesh.stand(t));
            if square.1 % 2 == 1 {
                mesh.night_falls();
            }
            return mesh;
        }
        if square.0 == MODEL {
            let t = &self.town.things[square.1 as usize / 2];
            if let Some(shape) = self.shape(t) {
                let light = shape.light.as_ref().filter(|_| square.1 % 2 == 1);
                mesh.model(t, light.unwrap_or(&shape.model));
            }
            return mesh;
        }
        for n in self.squares.get(&square).into_iter().flatten() {
            let t = &self.town.things[*n as usize];
            match t.stand {
                Stand::Shop(n) => mesh.shop(t, &self.town.fronts[usize::from(n)].1),
                _ => mesh.stand(t),
            }
        }
        mesh
    }

    /// The models that stand in the town, by the numbers of their things.
    pub(crate) fn models(&self) -> impl Iterator<Item = (i32, Mesh)> {
        self.models.iter().map(|n| {
            let n = *n as i32;
            (n, self.mesh((MODEL, n * 2)))
        })
    }

    /// The model that stands for a thing.
    fn shape(&self, t: &Thing) -> Option<&Shape> {
        match t.stand {
            Stand::Model(n) => Some(&self.town.models[usize::from(n)].shape),
            _ => None,
        }
    }

    /// Adds the smoke, the steam and the flames of the town at one moment, for an eye at one spot and in
    /// a wind. And what one still sees beyond where everything else ends.
    pub fn rising(&self, moving: &mut Mesh, camera: &Camera, wind: [f32; 2], seconds: f64) {
        if self.town.room_around(camera.eye).is_none() {
            let eye = [camera.eye[0], camera.eye[2]];
            moving.rising(&self.rising, eye, wind, seconds);
            moving.beyond(&self.rising, eye, camera.far);
        }
    }

    /// How many squares have something in them.
    pub fn squares(&self) -> usize {
        self.squares.len()
    }
}
