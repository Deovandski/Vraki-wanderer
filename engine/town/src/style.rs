//! How a town builds the houses that nobody has named, by the Atlas's `models/houses.json`.
//!
//! The Atlas says what is true near a spot and what far from it, and leaves the way from one to the other to each game.
//! Here it goes down house by house: within [`NEAR`] of the spot all of it is true, past [`FAR`] none of it, and in
//! between ever fewer houses follow it, so that no line shows where the tall ones end.

use crate::dice::Dice;
use crate::geometry::{V2, gap};
use crate::plan::Plan;
use crate::thing::{Roof, Wall};
use atlas::{Houses, Layout, Where};

/// How far from its spot a fact about "near" begins to fade, and where it is over, in metres.
const NEAR: f32 = 150.0;
const FAR: f32 = 520.0;

/// How high a floor is where the Atlas doesn't say.
pub(crate) const STOREY: f32 = 3.0;

/// Some number between two.
pub(crate) fn some([low, high]: V2, dice: &mut Dice) -> f32 {
    if high > low {
        dice.between(low, high)
    } else {
        low
    }
}

/// Where a fact is true.
#[derive(Debug, Clone, Copy)]
enum Place {
    All,
    Near(V2),
    Far(V2),
}

impl Place {
    /// How true it is at a spot, from 0 to 1.
    fn at(self, p: V2) -> f32 {
        let near = |of: V2| ((FAR - gap(of, p)) / (FAR - NEAR)).clamp(0.0, 1.0);
        match self {
            Place::All => 1.0,
            Place::Near(of) => near(of),
            Place::Far(of) => 1.0 - near(of),
        }
    }
}

/// The habits of one town, with their spots on its ground.
#[derive(Debug, Clone, Default)]
pub(crate) struct Style {
    /// In line and all alike, or a bit out of line. Nothing where the Atlas doesn't tell.
    pub strict: Option<bool>,
    glued: Vec<Place>,
    storeys: Vec<(Place, [u8; 2])>,
    /// What the walls look like, one for each house. Empty where the Atlas doesn't tell, and so are the roofs.
    pub walls: Vec<Wall>,
    pub roofs: Vec<Roof>,
    /// The least and the most metres of a house: along its street, and from its front to its back.
    pub wide: Option<V2>,
    pub deep: Option<V2>,
    storey: Option<V2>,
    /// Is it fire that lights the streets?
    pub fire: bool,
}

impl Style {
    pub fn of(houses: &Houses, layout: &Layout, plan: &Plan) -> Style {
        let habits = houses.of(&layout.id);
        let place = |w: &Where| {
            let spot = |id: &String| {
                let spot = layout.places.iter().find(|p| p.id == *id)?;
                Some(plan.ground(spot.at))
            };
            Some(match w {
                Where::All => Place::All,
                Where::Near(id) => Place::Near(spot(id)?),
                Where::Far(id) => Place::Far(spot(id)?),
            })
        };
        // A house with a door of a colour is one of Sanbi's villages: nothing else on the Atlas has any yet.
        let wall = |c: &u32| match habits.doors.is_empty() {
            true => Wall::nearest(*c),
            false => Wall::Village,
        };
        Style {
            strict: habits.strict,
            wide: habits.wide,
            deep: habits.deep,
            storey: habits.storey,
            walls: habits.walls.iter().map(wall).collect(),
            roofs: habits.roofs.iter().map(|c| Roof::nearest(*c)).collect(),
            fire: habits.street_light.first().is_some_and(|c| {
                // Fire is far more red than blue, and the light of a fost stone is white.
                let [red, blue] = [c >> 16 & 255, c & 255];
                red > blue + 60
            }),
            glued: habits.glued.iter().filter_map(place).collect(),
            storeys: habits
                .storeys
                .iter()
                .filter_map(|(w, range)| Some((place(w)?, *range)))
                .collect(),
        }
    }

    /// How high a house with so many floors is, up to its roof.
    pub fn high(&self, floors: u8, dice: &mut Dice) -> f32 {
        let storey = self.storey.map_or(STOREY, |s| some(s, dice));
        f32::from(floors) * storey
    }

    /// The part of the houses around a spot that stand wall to wall.
    pub fn glued(&self, p: V2) -> f32 {
        self.glued.iter().map(|w| w.at(p)).fold(0.0, f32::max)
    }

    /// How many floors a house at a spot has. Nothing where the Atlas doesn't tell.
    pub fn storeys(&self, p: V2, dice: &mut Dice) -> Option<u8> {
        let (mut sum, mut parts) = (0.0, 0.0);
        for (place, [low, high]) in &self.storeys {
            let part = place.at(p);
            // Any of its numbers is as likely as another.
            let some = f32::from(*low) + (dice.roll() * f32::from(high - low + 1)).floor();
            sum += part * some.min(f32::from(*high));
            parts += part;
        }
        // Between two numbers, some houses have the one and some the other.
        (parts > 0.0).then(|| ((sum / parts + dice.roll()).floor()).max(1.0) as u8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floors_go_down_from_the_castle() {
        let castle = [0.0, 0.0];
        let style = Style {
            strict: Some(false),
            glued: vec![Place::Near(castle)],
            storeys: vec![(Place::Near(castle), [3, 3]), (Place::Far(castle), [1, 2])],
            ..Style::default()
        };
        let mean = |x: f32| {
            let floors = (0..400).map(|n| {
                let mut dice = Dice::new(&format!("house {n}"));
                f32::from(style.storeys([x, 0.0], &mut dice).expect("it is told"))
            });
            floors.sum::<f32>() / 400.0
        };
        assert_eq!(mean(100.0), 3.0);
        assert!((1.4..1.6).contains(&mean(900.0)), "{}", mean(900.0));
        let between = mean((NEAR + FAR) / 2.0);
        assert!((2.0..2.5).contains(&between), "{between}");
        assert_eq!(
            [style.glued([90.0, 0.0]), style.glued([900.0, 0.0])],
            [1.0, 0.0]
        );
        assert_eq!(Style::default().storeys(castle, &mut Dice::new("a")), None);
    }
}
