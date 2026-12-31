//! Whom one can know by name.
//!
//! The Atlas says who they are, what they look like and where one finds them at which hour (`models/made/roster.json`):
//! everybody of its World Lore, and some of the people that it made up for each town. Somebody whose spot nobody has
//! written down goes about in their own town, always in the same street.

use crate::dice::Dice;
use crate::folk::Build;
use crate::geometry::{V2, gap, inside};
use crate::people::{LOOKS, PERSON, Person, out};
use crate::raise::{BODY, Town};
use crate::watched::{Going, Moment};
use crate::{Country, Pin};
use atlas::Haunt;

/// Whoever stands at the door of a building stands this far beside it, in metres, so that one can still go in.
const BESIDE: f32 = 1.4;
/// And as far from the next one.
const APART: f32 = 1.6;

/// Somebody with a name.
#[derive(Debug, Clone)]
pub struct Named {
    /// Their id on the Atlas.
    pub id: String,
    /// What they are called.
    pub name: String,
    /// Are they of the World Lore, and not one of those whom the Atlas made up?
    pub lore: bool,
    /// Where they are, and when: the first of these that is so.
    haunts: Vec<(Haunt, Whereabouts)>,
    build: Build,
    look: u8,
}

/// Where one finds somebody.
#[derive(Debug, Clone)]
enum Whereabouts {
    /// Always at one spot, maybe in a room, looking that way.
    Stands(V2, Option<usize>, V2),
    /// In a street: the number of its path, and dice of their own.
    Walks(usize, Dice),
    /// In another town, or nowhere that this engine knows of.
    Away,
}

impl Town {
    /// Whom one can know by name in this town.
    pub(crate) fn acquaint(&mut self, country: &Country) {
        let homes = country.folk.places.iter();
        let within = homes.filter(|h| h.within.as_ref() == Some(&self.id));
        let mut here: Vec<&str> = vec![&self.id];
        here.extend(within.map(|h| h.id.as_str()));
        let roster = country.roster.of(&here);
        let mut folk = std::mem::take(&mut self.folk);
        let mut all: Vec<Named> = vec![];
        let mut taken = vec![];
        let mut add = |one: Named| {
            if all.len() < usize::from(u16::MAX) {
                let who = Some(all.len() as u16);
                let build = Build { who, ..one.build };
                all.push(Named { build, ..one });
            }
        };
        for one in &roster.named {
            let Some(build) = folk.someone(country, &one.race, &one.looks) else {
                continue;
            };
            let mut dice = Dice::new(&format!("{}/{}", self.id, one.id));
            let mut haunts: Vec<Haunt> = one.haunts.clone();
            // Where they are at an hour comes before where they are the rest of the time, and a room before a town.
            haunts.sort_by_key(|h| {
                let somewhere = h.room.is_some() || h.point.is_some();
                (h.hours.is_none(), !somewhere)
            });
            let haunts = haunts.into_iter().map(|h| {
                let place = if here.contains(&h.place.as_str()) {
                    self.whereabouts(&h, country, &one.id, &mut taken, &mut dice)
                } else {
                    Whereabouts::Away
                };
                (h, place)
            });
            add(Named {
                id: one.id.clone(),
                name: one.name.clone(),
                lore: true,
                haunts: haunts.collect(),
                build,
                look: 0,
            });
        }
        let residents = roster.residents(&self.id).into_iter();
        for one in residents.flat_map(|r| &r.people) {
            let Some(build) = folk.someone(country, &one.race, &one.looks) else {
                continue;
            };
            let id = one.id();
            let mut dice = Dice::new(&format!("{}/{id}", self.id));
            if let Some(street) = self.some_street(&id, &mut dice) {
                add(Named {
                    name: one.name.clone(),
                    lore: false,
                    haunts: vec![(Haunt::default(), street)],
                    build,
                    look: (dice.roll() * f32::from(LOOKS)) as u8,
                    id,
                });
            }
        }
        self.outfits.clone_from(&folk.outfits);
        self.folk = folk;
        self.named = all;
    }

    fn some_street(&self, id: &str, dice: &mut Dice) -> Option<Whereabouts> {
        if self.paths.is_empty() {
            return None;
        }
        let street = (dice.roll() * self.paths.len() as f32) as usize;
        Some(Whereabouts::Walks(
            street,
            Dice::new(&format!("{id}/walks")),
        ))
    }

    /// Where a line of the Atlas is in this town.
    fn whereabouts(
        &self,
        haunt: &Haunt,
        country: &Country,
        id: &str,
        taken: &mut Vec<V2>,
        dice: &mut Dice,
    ) -> Whereabouts {
        let place = haunt.room.as_ref().or(haunt.point.as_ref());
        let Some(place) = place else {
            return self.some_street(id, dice).unwrap_or(Whereabouts::Stands(
                self.start.0,
                None,
                [0.0, 1.0],
            ));
        };
        let found = match &haunt.view {
            Some(view) if *view != self.id => {
                let inside = self.stand_in(country, view, place, taken);
                // A building that one can't go into: they are at its door.
                inside.or_else(|| {
                    let mut doors = country.sides.doors.iter();
                    let door = doors.find(|d| d.to == *view && d.view == self.id)?;
                    self.stand_at_door(door.point.as_ref()?, taken)
                })
            }
            _ => self.stand_at_door(place, taken),
        };
        if let Some((at, room, way)) = found {
            taken.push(at);
            return Whereabouts::Stands(at, room, way);
        }
        // This engine has no such room, but they are in town.
        self.some_street(id, dice).unwrap_or(Whereabouts::Away)
    }

    /// Beside the door of a named spot, with their back to the house.
    fn stand_at_door(&self, spot: &str, taken: &[V2]) -> Option<(V2, Option<usize>, V2)> {
        let spot = self.spots.iter().find(|s| s.id == spot)?;
        let (door, yaw) = self.arrive(&spot.id).unwrap_or((spot.at, 0.0));
        let [x, z] = [yaw.sin(), -yaw.cos()];
        let free = |p: &V2| {
            self.ground.at(p[0], p[1]).walkable()
                && self.solids.clear(*p, BODY)
                && taken.iter().all(|t| gap(*t, *p) > APART)
        };
        let beside = (1..=5u8).flat_map(|n| {
            let far = BESIDE + APART * 1.1 * f32::from(n - 1);
            [far, -far].map(|v| [door[0] - z * v, door[1] + x * v])
        });
        let at = beside.into_iter().find(free).unwrap_or(door);
        Some((at, None, [x, z]))
    }

    /// In a room of one of the Atlas's plans, or by a named spot in one, where nothing and nobody else stands.
    fn stand_in(
        &self,
        country: &Country,
        view: &str,
        place: &str,
        taken: &[V2],
    ) -> Option<(V2, Option<usize>, V2)> {
        /// So many tries on every side.
        const STEPS: u8 = 14;
        let sides = &country.sides;
        let chamber = sides.rooms.iter().find(|c| c.view == view && c.id == place);
        let dot = sides
            .points
            .iter()
            .find(|p| p.view == view && p.id == place);
        let middle = match (chamber, dot) {
            (Some(c), _) => {
                let ends = |i: usize| {
                    let all = c.area.iter().map(|p| p[i]);
                    let (low, high) =
                        all.fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v), b.max(v)));
                    f64::from((low + high) / 2.0)
                };
                [ends(0), ends(1)]
            }
            (None, Some(d)) => d.at.map(f64::from),
            (None, None) => return None,
        };
        // A spot of a building that is cut open is on one of its floors.
        let floor = |at: [f64; 2]| {
            let mut floors = sides.floors.iter().filter(|f| f.view == view);
            floors.find(|f| (f64::from(f.y) - at[1]).abs() < 1.0)
        };
        let room = match chamber {
            Some(c) => Some(c.id.clone()),
            None => floor(middle).map(|f| f.id.clone()),
        };
        let pin = |at: [f64; 2]| Pin {
            view: view.into(),
            room: room.clone(),
            at,
        };
        let from = self.unpin(&pin(middle))?;
        let n = self.room_at(from);
        let within = |p: V2| {
            chamber.is_none_or(|c| {
                self.pin(p.map(f64::from))
                    .is_some_and(|q| inside(&c.area, q.at.map(|v| v as f32)))
            })
        };
        let free = |p: V2| {
            let around = |k: u8| {
                let (s, c) = (f32::from(k) * std::f32::consts::FRAC_PI_4).sin_cos();
                [p[0] + s * 0.7, p[1] + c * 0.7]
            };
            self.room_at(p) == n
                && (n.is_some()
                    || self.ground.at(p[0], p[1]).walkable() && self.solids.clear(p, BODY))
                && self.push_out(p, BODY).is_none()
                && (0..8).all(|k| self.through(around(k)).is_none() && !self.at_a_door(around(k)))
                && taken.iter().all(|t| gap(*t, p) > APART)
                && within(p)
        };
        // Around the middle, ever farther from it.
        let rings = (0..STEPS).flat_map(|ring| {
            (0..12u8).map(move |k| {
                let (s, c) = (f32::from(k) * std::f32::consts::TAU / 12.0).sin_cos();
                [f32::from(ring) * 0.5 * s, f32::from(ring) * 0.5 * c]
            })
        });
        let mut spots = rings.map(|d| [from[0] + d[0], from[1] + d[1]]);
        let at = spots.find(|p| free(*p))?;
        let far = gap(at, from);
        let way = if far > 0.3 {
            [(from[0] - at[0]) / far, (from[1] - at[1]) / far]
        } else {
            [0.0, 1.0]
        };
        Some((at, n, way))
    }

    /// Those with a name who are in a room, or outside, within `far` metres at this moment.
    pub(crate) fn acquaintances(
        &self,
        room: Option<usize>,
        from: V2,
        far: f32,
        now: Moment<'_>,
    ) -> impl Iterator<Item = Person> {
        self.named.iter().enumerate().filter_map(move |(k, one)| {
            let mut haunts = one.haunts.iter();
            let due = haunts.position(|(h, _)| h.holds(self.date, now.hour));
            // Whoever watches them sees them go nowhere, so where they were an hour ago comes before where they should be.
            let others = (0..one.haunts.len()).filter(|n| now.watched.is_some() && Some(*n) != due);
            let all = others.chain(due);
            all.into_iter().find_map(|n| {
                let (haunt, place) = &one.haunts[n];
                let person = self.at_haunt(one, place, room, now)?;
                let key = (Going::Named, k as i64, n as i64);
                // They go to bed when most people do.
                let abed = matches!(place, Whereabouts::Walks(..))
                    && haunt.hours.is_none()
                    && out(now.hour) < 0.5;
                let there = gap(person.at, from) < far
                    && now.shows(key, Some(n) == due && !abed, person.at);
                there.then_some(person)
            })
        })
    }

    /// Somebody where they are when they are at one of their haunts, if that is on this side of the doors.
    fn at_haunt(
        &self,
        one: &Named,
        place: &Whereabouts,
        room: Option<usize>,
        now: Moment<'_>,
    ) -> Option<Person> {
        match place {
            Whereabouts::Away => None,
            Whereabouts::Stands(at, inside, way) => (*inside == room).then_some(Person {
                at: *at,
                way: *way,
                look: one.look,
                step: false,
                stays: true,
                build: one.build,
            }),
            Whereabouts::Walks(path, dice) => {
                if room.is_some() {
                    return None;
                }
                let path = &self.paths[*path];
                let w = self.walker(path, dice.numbered([0, PERSON, 0]), now.seconds)?;
                Some(Person {
                    at: w.at,
                    way: w.way,
                    look: one.look,
                    step: Person::foot(w.gone),
                    stays: false,
                    build: one.build.gone(w.gone),
                })
            }
        }
    }

    /// Somebody by their id, wherever in town they are at a moment, and the number of their room.
    pub fn find(&self, id: &str, seconds: f64, hour: f32) -> Option<(Person, Option<usize>)> {
        let who = Some(self.named.iter().position(|n| n.id == id)? as u16);
        let now = Moment {
            seconds,
            hour,
            watched: None,
        };
        let rooms = (0..self.rooms.len()).map(Some);
        std::iter::once(None).chain(rooms).find_map(|room| {
            let mut all = self.acquaintances(room, [0.0; 2], f32::MAX, now);
            all.find(|p| p.build.who == who).map(|p| (p, room))
        })
    }

    /// Where one stands before somebody, to look at their face: a spot this far away, or nearer when something is in the
    /// way, and the way to look.
    pub fn face_to_face(&self, id: &str, seconds: f64, hour: f32, near: f32) -> Option<(V2, f32)> {
        let (p, _) = self.find(id, seconds, hour)?;
        let far = |far: f32| [0, 1].map(|k| p.at[k] + p.way[k] * far);
        let mut clear = [near, 1.0].into_iter().map(far);
        let clear = clear.find(|q| self.push_out(*q, 0.2).is_none());
        Some((clear.unwrap_or(far(1.0)), (-p.way[0]).atan2(p.way[1])))
    }
}
