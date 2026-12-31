//! What sounds at a spot of a town: fires, fountains, falls, nests and smiths.

use crate::Listening;
use town::{Furniture, FurnitureKind, Sight, Stand, Thing, Town, V2};

/// A spot that sounds.
#[derive(Debug, Clone, Copy)]
struct Place {
    cue: &'static str,
    at: [f32; 3],
    /// The room it is in, which is the only place where one hears it.
    room: Option<usize>,
}

/// Those of a town.
#[derive(Debug, Clone, Default)]
pub struct Places {
    town: String,
    all: Vec<Place>,
}

/// How many of the same kind one tells apart.
const MOST: usize = 2;

fn cue(town: &Town, thing: &Thing) -> Option<&'static str> {
    let model = |n: u16| town.models.get(usize::from(n)).map(|m| m.kind.as_str());
    Some(match thing.stand {
        Stand::Fountain => "fountain",
        Stand::Model(n) if model(n).is_some_and(|k| k.contains("fountain")) => "fountain",
        Stand::MillWheel => "river",
        Stand::Hive | Stand::Nest => "stings",
        Stand::Sight(s) => match s {
            Sight::Fireplace | Sight::Campfire => "fire",
            Sight::Geyser | Sight::SkinPeeler => "fountain",
            Sight::Falls { .. } => "falls",
            _ => return None,
        },
        Stand::Shop(n) => match town.fronts.get(usize::from(n))?.0.as_str() {
            "blacksmith" => "hammer/iron",
            "wood-and-stone" => "hammer/wood",
            _ => return None,
        },
        Stand::Furniture(Furniture::Hearth) => "fire",
        Stand::Piece(p) if matches!(p.kind, FurnitureKind::Fireplace | FurnitureKind::Oven) => {
            "fire"
        }
        Stand::Fitting { model: n, .. } if model(n).is_some_and(|k| k.contains("fireplace")) => {
            "fire"
        }
        _ => return None,
    })
}

impl Places {
    fn of(town: &Town) -> Places {
        let place = |t: &Thing, room| {
            Some(Place {
                cue: cue(town, t)?,
                at: [t.x, t.high.min(1.5), t.z],
                room,
            })
        };
        let street = town.things.iter().filter_map(|t| place(t, None));
        let rooms = town.rooms.iter().enumerate();
        let rooms = rooms.flat_map(|(n, r)| r.things.iter().filter_map(move |t| place(t, Some(n))));
        Places {
            town: town.id.clone(),
            all: street.chain(rooms).collect(),
        }
    }

    /// Tells what of all that is in hearing. `fires` burn out on the land.
    pub fn sound(&mut self, l: &mut Listening<'_>, fires: &[V2]) {
        if self.town != l.town.id {
            *self = Places::of(l.town);
        }
        let [x, _, z] = l.who.at;
        let far = |p: &Place| (p.at[0] - x).hypot(p.at[2] - z);
        let out = fires.iter().map(|at| Place {
            cue: "fire",
            at: [at[0], 0.3, at[1]],
            room: None,
        });
        // Inside of a mountain there are only its own rooms, and nobody sees which of its streets one is in.
        let own = self.all.iter().copied().chain(out);
        let own = own.filter(|p| p.room.is_none() || p.room == l.who.room);
        let mut near: Vec<(f32, Place)> = own
            .map(|p| (far(&p), p))
            .filter(|(far, p)| l.sounds.cue(p.cue).is_some_and(|c| *far < c.far))
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (k, (_, p)) in near.iter().enumerate() {
            let before = near[..k].iter().filter(|(_, q)| q.cue == p.cue).count();
            if before >= MOST {
                continue;
            }
            match p.cue {
                "hammer/iron" | "hammer/wood" => hammer(l, p),
                "stings" if !(6.0..20.0).contains(&l.now.hour) => {}
                _ => l.on(p.cue, before, p.at, 1.0, p.room.is_none()),
            }
        }
    }
}

/// Somebody works there: a few blows, and a rest.
fn hammer(l: &mut Listening<'_>, p: &Place) {
    const ROUND: f64 = 9.0;
    if !(7.0..18.5).contains(&l.now.hour) {
        return;
    }
    let spot = [p.at[0] as i64, p.at[2] as i64];
    for n in l.slots(ROUND) {
        let mut dice = l.family.numbered([n, spot[0], spot[1]]);
        if !dice.chance(0.6) {
            continue;
        }
        let every = f64::from(dice.between(0.62, 0.85));
        for k in 0..4 + (dice.roll() * 5.0) as i64 {
            let late = f64::from(dice.between(-0.03, 0.03));
            let when = n as f64 * ROUND + 0.1 + k as f64 * every + late;
            let much = dice.between(0.7, 1.0);
            l.outside(p.cue, when, p.at, much, &mut dice);
        }
    }
}
