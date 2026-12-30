//! Whom one can know by name.
//!
//! The Atlas says who they are, what they look like and where one finds them. Somebody whose spot nobody has written down
//! goes about in their own town, always in the same street.

use crate::dice::Dice;
use crate::folk::Build;
use crate::geometry::{V2, gap};
use crate::people::{LOOKS, Path, Person, out};
use crate::raise::{BODY, Town};
use crate::{Country, Pin};

/// Whoever stands at the door of a building stands this far beside it, in metres, so that one can still go in.
const BESIDE: f32 = 1.4;

/// Somebody with a name.
#[derive(Debug, Clone)]
pub struct Named {
    /// Their id on the Atlas.
    pub id: String,
    /// What they are called.
    pub name: String,
    /// Where they are.
    pub(crate) place: Whereabouts,
    hours: Option<[f32; 2]>,
    build: Build,
    look: u8,
}

/// Where one finds somebody.
#[derive(Debug, Clone)]
pub(crate) enum Whereabouts {
    /// Always at one spot, maybe in a room, looking that way.
    Stands(V2, Option<usize>, V2),
    /// In a street: the number of its path, and dice of their own.
    Walks(usize, Dice),
}

impl Town {
    /// Whom one can know by name in this town. Whoever stands where nobody can stand is left out, and told of in the check.
    pub(crate) fn acquaint(&mut self, country: &Country) {
        let here = country.folk.named.iter().filter(|s| s.place == self.id);
        let mut all = vec![];
        for (n, one) in here.enumerate() {
            let mut dice = Dice::new(&format!("{}/{}", self.id, one.id));
            let mut folk = std::mem::take(&mut self.folk);
            let mut build = folk.someone(&country.folk, one, &mut dice);
            self.folk = folk;
            build.who = Some(n as u16);
            all.push(Named {
                id: one.id.clone(),
                name: one.name.clone(),
                place: self.whereabouts(one, &mut dice),
                hours: one.hours,
                build,
                look: (dice.roll() * f32::from(LOOKS)) as u8,
            });
        }
        self.bodies.clone_from(&self.folk.bodies);
        self.named = all;
    }

    fn whereabouts(&self, one: &atlas::Someone, dice: &mut Dice) -> Whereabouts {
        let way = |yaw: f32| [yaw.sin(), -yaw.cos()];
        let faces = one.faces.map(|d| way(d.to_radians()));
        if let Some(at) = one.at {
            let view = one.view.clone().unwrap_or(self.id.clone());
            let pin = Pin {
                view,
                room: one.room.clone(),
                at,
            };
            if let Some(p) = self.unpin(&pin) {
                return Whereabouts::Stands(p, self.room_at(p), faces.unwrap_or([0.0, 1.0]));
            }
        }
        let near = one
            .near
            .as_ref()
            .and_then(|id| self.spots.iter().find(|s| &s.id == id));
        if let Some(spot) = near {
            // Beside the door, with their back to the house.
            let (_, yaw) = self.arrive(&spot.id).unwrap_or(self.start);
            let [x, z] = way(yaw);
            let free =
                |p: &V2| self.ground.at(p[0], p[1]).walkable() && self.solids.clear(*p, BODY);
            let beside = [BESIDE, -BESIDE].map(|v| [spot.at[0] - z * v, spot.at[1] + x * v]);
            let at = beside.into_iter().find(free).unwrap_or(spot.at);
            return Whereabouts::Stands(at, None, faces.unwrap_or([x, z]));
        }
        if self.paths.is_empty() {
            return Whereabouts::Stands(self.start.0, None, [0.0, 1.0]);
        }
        let street = (dice.roll() * self.paths.len() as f32) as usize;
        Whereabouts::Walks(street, Dice::new(&format!("{}/walks", one.id)))
    }

    /// Those with a name who are in a room, or outside, within `far` metres at this moment.
    pub(crate) fn acquaintances(
        &self,
        room: Option<usize>,
        from: V2,
        far: f32,
        seconds: f64,
        hour: f32,
    ) -> impl Iterator<Item = Person> {
        self.named.iter().filter_map(move |one| {
            let there = match one.hours {
                // Over midnight, for whoever works at night.
                Some([a, b]) if b < a => hour >= a || hour < b,
                Some([a, b]) => hour >= a && hour < b,
                None => true,
            };
            if !there {
                return None;
            }
            let person = match &one.place {
                Whereabouts::Stands(at, inside, way) => {
                    if *inside != room {
                        return None;
                    }
                    Person {
                        at: *at,
                        way: *way,
                        look: one.look,
                        step: false,
                        stays: true,
                        build: one.build,
                    }
                }
                Whereabouts::Walks(path, dice) => {
                    // They go to bed when most people do.
                    if room.is_some() || one.hours.is_none() && out(hour) < 0.5 {
                        return None;
                    }
                    let path = Path {
                        family: dice.clone(),
                        ..self.paths[*path].clone()
                    };
                    let w = path.walker(0, crate::people::PERSON, seconds, 1.0)?;
                    Person {
                        at: w.at,
                        way: w.way,
                        look: one.look,
                        step: Person::foot(w.gone),
                        stays: false,
                        build: one.build.gone(w.gone),
                    }
                }
            };
            (gap(person.at, from) < far).then_some(person)
        })
    }
}
