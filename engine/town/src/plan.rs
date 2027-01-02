//! From an Atlas layout's own units to metres on the ground, and back to the world map.

use crate::geometry::V2;
use crate::terraces::{Ledge, Terraces};
use atlas::{Layout, Point, Refused, Space, View};

/// How one town's coordinates become metres. It is the only place in the engine where a scale lives.
///
/// Town metres are counted from the middle of the town, x to the east and z to the south.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plan {
    /// Metres in one unit of the layout.
    pub metres: f64,
    /// Who said so, when it isn't the Atlas's number.
    pub ruled: Option<&'static str>,
    /// The layout point that is the town's middle.
    pub origin: Point,
    /// The middle of the town's picture in town metres, and how far that picture reaches to the side.
    country: ([f64; 2], f64),
    space: Space,
    /// A village's spot on the world map.
    at: Point,
    /// The steps of a town that is cut into a mountain.
    pub(crate) terraces: Option<Terraces>,
}

/// A scale that Deovandski has settled and the Atlas doesn't have yet: the place, what the Atlas still says, and his
/// number. It counts only as long as the Atlas says the old one, so it goes away by itself when the Atlas changes.
struct Ruling {
    place: &'static str,
    instead_of: f64,
    metres: f64,
    words: &'static str,
}

const RULINGS: [Ruling; 1] = [Ruling {
    place: "sanbi",
    instead_of: 2.6,
    metres: 26.9,
    words: "Deovandski, 2026-12-27: about 26.9. The Atlas still has 2.6 (vraki-atlas issue 92)",
}];

/// How far a village's picture reaches when the Atlas has none of it: what its named villages have.
const USUAL_REACH: f64 = 255.0;

impl Plan {
    /// Works out the scale. A town the Atlas has no scale for is refused.
    pub fn new(layout: &Layout, view: Option<&View>) -> Result<Plan, Refused> {
        let f = &layout.frame;
        let refuse = |why: &str| Err(Refused(format!("{}: {why}", layout.id)));
        let [x0, y0, x1, y1] = f.bounds;
        let Some(metres) = f.metres_per_unit.filter(|m| *m > 0.0) else {
            return refuse("the Atlas has no scale for it yet (frame.metres_per_unit is empty)");
        };
        let ruling = RULINGS
            .iter()
            .find(|r| r.place == layout.id && r.instead_of == metres);
        let metres = ruling.map_or(metres, |r| r.metres);
        let ruled = ruling.map(|r| r.words);
        let terraces = if f.view == "top" {
            None
        } else if let Some(t) = Terraces::read(layout, metres) {
            Some(t)
        } else {
            return refuse("it is drawn from the front, and has no levels to walk on");
        };
        match f.space {
            Space::Picture => refuse("its layout is measured on a picture, not on the map"),
            Space::World => Ok(Plan {
                metres,
                ruled,
                origin: [(x0 + x1) / 2.0, (y0 + y1) / 2.0],
                country: ([0.0, 0.0], USUAL_REACH),
                space: f.space,
                at: [0.0, 0.0],
                terraces,
            }),
            Space::Local => {
                let Some(at) = f.at else {
                    return refuse("its layout doesn't say where on the map it is (frame.at)");
                };
                let country = view.map_or(([0.0, 0.0], USUAL_REACH), |v| {
                    let m = v.layout([v.size[0] / 2.0, v.size[1] / 2.0]);
                    let reach = v.size[0] / 2.0 / v.scale * metres;
                    ([m[0] * metres, m[1] * metres], reach)
                });
                Ok(Plan {
                    metres,
                    ruled,
                    origin: [0.0, 0.0],
                    country,
                    space: f.space,
                    at,
                    terraces,
                })
            }
        }
    }

    /// A layout point in town metres.
    pub fn ground(&self, p: Point) -> V2 {
        if let Some(t) = &self.terraces {
            return t.ground(p);
        }
        [
            ((p[0] - self.origin[0]) * self.metres) as f32,
            ((p[1] - self.origin[1]) * self.metres) as f32,
        ]
    }

    /// Town metres as a layout point.
    pub fn layout(&self, x: f64, z: f64) -> Point {
        if let Some(t) = &self.terraces {
            return t.layout([x as f32, z as f32]);
        }
        [
            x / self.metres + self.origin[0],
            z / self.metres + self.origin[1],
        ]
    }

    /// Where on the world map a spot of the town is, in map pixels of `metres_per_pixel`.
    ///
    /// A city is drawn on the map far larger than it is, so inside one this is the spot of its drawing.
    pub fn on_map(&self, x: f64, z: f64, metres_per_pixel: f64) -> Point {
        match self.space {
            Space::Local => [
                self.at[0] + x / metres_per_pixel,
                self.at[1] + z / metres_per_pixel,
            ],
            _ => self.layout(x, z),
        }
    }

    /// Where on the world map the middle of the town's metres is, in pixels.
    pub fn middle_on_map(&self) -> Point {
        match self.space {
            Space::Local => self.at,
            _ => self.origin,
        }
    }

    /// Does the town lie on steps that are cut into a mountain?
    pub fn on_steps(&self) -> bool {
        self.terraces.is_some()
    }

    /// Which spot of the map the country at a spot of the town is read from.
    ///
    /// For a city that is the layout's own coordinates. A village is a dot on the map, so there the country draws
    /// together the further out one looks: the coast it lies by is in sight, although it is many kilometres away on the
    /// map. The curve is the one the Atlas draws a village's picture with (`mapOf` in `src/atlas/pixel/view.ts`), so
    /// the ground here and the picture on the minimap agree.
    pub(crate) fn country(&self, [x, z]: V2) -> Point {
        let (x, z) = (f64::from(x), f64::from(z));
        if self.space != Space::Local {
            return self.layout(x, z);
        }
        let ([mx, mz], reach) = self.country;
        let (dx, dz) = (x - mx, z - mz);
        let far = dx.hypot(dz).max(1e-6);
        let r = far / reach;
        let pixels = 20.0 * r + 80.0 * ((r - 0.35) / 0.65).max(0.0).powi(2);
        [
            self.at[0] + dx / far * pixels,
            self.at[1] + dz / far * pixels,
        ]
    }

    /// Is this spot under a roof, or inside a mountain, where neither the sky nor the weather comes?
    pub fn indoors(&self, p: V2) -> bool {
        self.terraces.is_some() && crate::halls::hall_at(p).is_some()
    }

    /// Do two spots of a mountain lie on the same step, or in the same hall behind one?
    pub fn on_one_step(&self, a: V2, b: V2) -> bool {
        let hall = |p| self.terraces.and_then(|_| crate::halls::hall_at(p));
        let level = |p| self.terraces.as_ref().map(|t| t.level(p));
        hall(a) == hall(b) && (hall(a).is_some() || level(a) == level(b))
    }

    /// The steps that are cut into the mountain, the lowest first.
    pub fn ledges(&self) -> Vec<Ledge> {
        let steps = self.terraces.iter().flat_map(|t| t.ledges());
        steps.collect()
    }

    /// Is the layout measured in metres already? True for every village.
    pub fn is_village(&self) -> bool {
        self.space == Space::Local
    }
}
