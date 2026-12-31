//! Who somebody is: their race, how tall they are and in which colours they go, by what the Atlas says about the place
//! they live in (`models/made/folk.json`).
//!
//! Which of them somebody is comes from dice with their name, as everything about them (`people.rs`). Humans have no model
//! on the Atlas, so they keep this engine's own look, at the height that the Atlas has for them.

use crate::Country;
use crate::dice::Dice;
use atlas::{Both, Colours, Folk, Race, Rounds, Someone, colour};

/// How tall somebody is while the Atlas says nothing about it, in metres.
const TALL: f32 = 1.75;
/// Who is in the air all the time (the World Lore, Races.md).
const FLIES: &str = "sorefaries";
/// How far from the ground their feet are, in metres.
const LIFT: [f32; 2] = [0.7, 1.3];
/// How long a step is of somebody of the usual height.
pub(crate) const STRIDE: f32 = 0.7;

/// How somebody is made.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Build {
    /// How tall they are, in metres.
    pub high: f32,
    /// How often both feet have made a step. Nothing for somebody who stands.
    pub steps: Option<f32>,
    /// How far above the ground they are.
    pub lift: f32,
    /// What they look like, unless they are one of this engine's own humans.
    pub guise: Option<Guise>,
    /// Their number in [`crate::Town::named`], for somebody whom one can know by name.
    pub who: Option<u16>,
}

impl Default for Build {
    fn default() -> Build {
        Build {
            high: TALL,
            steps: None,
            lift: 0.0,
            guise: None,
            who: None,
        }
    }
}

impl Build {
    /// The same person, after so many metres on foot.
    pub(crate) fn gone(self, metres: f32) -> Build {
        Build {
            steps: Some(metres / (2.0 * STRIDE * self.high / TALL)),
            ..self
        }
    }
}

/// One of the Atlas's models, in somebody's own colours.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Guise {
    /// Its number in [`crate::Town::bodies`].
    pub body: u8,
    /// Skin, hair, eyes, clothes and their trim, where they aren't those of the model.
    pub colours: [Option<[u8; 3]>; 5],
    /// Are they on guard?
    pub guard: bool,
}

/// The names that the Atlas has for the colours of a [`Guise`], in the same order.
pub const PAINTS: [&str; 5] = ["skin", "hair", "eyes", "clothes", "trim"];

type Palette = Vec<([u8; 3], f32)>;

/// Everybody of one race.
#[derive(Debug, Clone)]
struct Kind {
    /// How many in a hundred they are.
    share: f32,
    tall: [f32; 2],
    /// A woman's model and a man's.
    bodies: [Option<u8>; 2],
    hair: [Palette; 2],
    eyes: Palette,
    flies: bool,
}

/// Guards of one kind.
#[derive(Debug, Clone)]
pub(crate) struct Watch {
    pub id: String,
    kind: Kind,
    /// How many go together.
    pub many: [u8; 2],
    /// Where they stand: the spot's id, what it is, and where it is in the layout.
    pub posts: Vec<atlas::Post>,
}

/// Everybody in one place.
#[derive(Debug, Clone, Default)]
pub(crate) struct Populace {
    /// The ids of the models that they need.
    pub bodies: Vec<String>,
    kinds: Vec<Kind>,
    skins: Palette,
    clothes: Vec<[Option<[u8; 3]>; 2]>,
    pub watches: Vec<Watch>,
    /// Those whose patrols come by now and then, and how rare that is: one time in so many.
    pub rounds: Vec<(Watch, f32)>,
    /// How many guards live here.
    pub guards: u32,
    /// Does the Atlas know of anybody here?
    pub lives: bool,
}

fn palette(colours: &Colours) -> Palette {
    let known = colours.iter().filter_map(|(c, n)| Some((colour(c)?, *n)));
    known.collect()
}

fn pick<T: Copy>(dice: &mut Dice, from: &[(T, f32)]) -> Option<T> {
    let mut at = dice.roll() * from.iter().map(|(_, n)| n).sum::<f32>();
    let found = from.iter().find(|(_, n)| {
        at -= n;
        at < 0.0
    });
    found.or(from.last()).map(|(v, _)| *v)
}

impl Populace {
    /// Who lives in a place. An empty one where the Atlas doesn't say.
    pub fn of(country: &Country, id: &str) -> Populace {
        let folk = &country.folk;
        let mut all = Populace::default();
        let home = folk.home(id);
        let only = [("human".to_string(), 100.0)].into();
        for (race, share) in home.map_or(&only, |h| &h.races) {
            if let Some(race) = folk.race(race) {
                let models = [&race.models.female, &race.models.male];
                let kind = all.kind(folk, race, *share, models.map(Option::as_deref));
                all.kinds.push(kind);
            }
        }
        let Some(home) = home else {
            return all;
        };
        let stock = folk
            .folks
            .iter()
            .find(|s| Some(&s.id) == home.folk.as_ref());
        if let Some(stock) = stock {
            all.skins = palette(&stock.skins);
            let pair = |c: &[String; 2]| [colour(&c[0]), colour(&c[1])];
            all.clothes = stock.clothes.iter().map(pair).collect();
        }
        all.lives = true;
        all.guards = home.city_guards;
        for duty in &home.guards {
            if let Some((watch, _)) = all.watch(folk, &duty.id) {
                let posts = duty.posts.clone();
                all.watches.push(Watch { posts, ..watch });
            }
        }
        for id in &home.patrols {
            if let Some((watch, Some(rounds))) = all.watch(folk, id) {
                let many = rounds.many;
                all.rounds.push((Watch { many, ..watch }, rounds.every));
            }
        }
        all
    }

    fn watch<'a>(&mut self, folk: &'a Folk, id: &str) -> Option<(Watch, Option<&'a Rounds>)> {
        let guard = folk.guard(id)?;
        let model = Some(guard.model.as_str());
        let kind = self.kind(folk, folk.race(&guard.race)?, 100.0, [model; 2]);
        let watch = Watch {
            id: guard.id.clone(),
            kind,
            many: guard.many.unwrap_or([1, 1]),
            posts: vec![],
        };
        Some((watch, guard.patrol.as_ref()))
    }

    fn kind(&mut self, folk: &Folk, race: &Race, share: f32, models: [Option<&str>; 2]) -> Kind {
        let bodies = models.map(|m| {
            let m = m.filter(|m| folk.body(m).is_some())?;
            let known = self.bodies.iter().position(|b| b == m);
            let n = known.unwrap_or_else(|| {
                self.bodies.push(m.into());
                self.bodies.len() - 1
            });
            Some(n as u8)
        });
        let hair = |of: &Both<Colours>| [&of.female, &of.male].map(|c| c.as_ref().map(palette));
        Kind {
            share,
            tall: race.tall,
            bodies,
            hair: hair(&race.hair).map(Option::unwrap_or_default),
            eyes: palette(&race.eyes),
            flies: race.id == FLIES,
        }
    }

    /// Somebody who lives here.
    pub fn build(&self, dice: &mut Dice) -> Build {
        let kinds: Vec<(&Kind, f32)> = self.kinds.iter().map(|k| (k, k.share)).collect();
        match pick(dice, &kinds) {
            Some(kind) => self.one(kind, dice, false),
            None => Build::default(),
        }
    }

    /// Somebody whom the Atlas knows by name, with whatever it says about them. The rest is as with everybody who lives
    /// here. It may need a model more, so this comes before anybody asks for [`Populace::bodies`].
    pub fn someone(&mut self, folk: &Folk, one: &Someone, dice: &mut Dice) -> Build {
        let race = one.race.as_deref().unwrap_or("human");
        let Some(race) = folk.race(race) else {
            return Build::default();
        };
        let usual = [&race.models.female, &race.models.male];
        let models = usual.map(|m| one.model.as_deref().or(m.as_deref()));
        let mut kind = self.kind(folk, race, 100.0, models);
        if let Some(man) = one.man {
            let n = usize::from(man);
            kind.bodies = [kind.bodies[n]; 2];
            kind.hair = [kind.hair[n].clone(), kind.hair[n].clone()];
        }
        if let Some(tall) = one.tall {
            kind.tall = [tall; 2];
        }
        let mut build = self.one(&kind, dice, false);
        if let Some(guise) = &mut build.guise {
            for (paint, own) in PAINTS.iter().zip(&mut guise.colours) {
                let said = one.colours.get(*paint).and_then(|c| colour(c));
                *own = said.or(*own);
            }
        }
        build
    }

    /// One of the guards of this kind.
    pub fn guard(&self, watch: &Watch, dice: &mut Dice) -> Build {
        self.one(&watch.kind, dice, true)
    }

    fn one(&self, kind: &Kind, dice: &mut Dice, guard: bool) -> Build {
        // The World Lore doesn't say that most guards are men, but every model of one is.
        let man = usize::from(guard || dice.chance(0.5));
        let high = dice.between(kind.tall[0], kind.tall[1]);
        let lift = if kind.flies {
            dice.between(LIFT[0], LIFT[1])
        } else {
            0.0
        };
        let skin = pick(dice, &self.skins);
        let hair = pick(dice, &kind.hair[man]);
        let eyes = pick(dice, &kind.eyes);
        let [clothes, trim] = if guard || self.clothes.is_empty() {
            [None; 2]
        } else {
            *dice.pick(&self.clothes)
        };
        Build {
            high,
            steps: None,
            lift,
            guise: kind.bodies[man].map(|body| Guise {
                body,
                colours: [skin, hair, eyes, clothes, trim],
                guard,
            }),
            who: None,
        }
    }
}
