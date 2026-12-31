//! Who somebody is: their race, how tall they are, what they wear and in which colours, by what the Atlas says about the
//! place they live in (`models/made/folk.json` and `roster.json`).
//!
//! Which of them somebody is comes from dice with their name, as everything about them (`people.rs`). The Atlas has a few
//! dozen of a town's people with everything they have on, and a crowd is many more. So whoever goes about without a name
//! is dressed as one of those, in colours of their own.

use crate::Country;
use crate::dice::Dice;
use atlas::{Appearance, Both, Colours, Folk, On, Race, Roster, Rounds, colour};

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
    /// What they look like. Nothing where the Atlas doesn't say: those are this engine's own.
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

/// A model of the Atlas with everything that it has on.
#[derive(Debug, Clone, PartialEq)]
pub struct Outfit {
    /// The body's model.
    pub model: String,
    /// How many times as wide it is for its height as in its file.
    pub wide: f32,
    /// How the ids of the parts begin that aren't seen, because something else is in their place.
    pub hides: Vec<String>,
    /// What it has on.
    pub wears: Vec<Garment>,
}

/// Something that somebody has on.
#[derive(Debug, Clone, PartialEq)]
pub struct Garment {
    /// Its model.
    pub model: String,
    /// Where it goes.
    pub on: On,
    /// The colours of its paints, or whose of [`PAINTS`] they are.
    pub paints: Vec<(String, Dye)>,
}

/// The colour of something that somebody has on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Dye {
    /// This one.
    Of([u8; 3]),
    /// The same as one of its owner's own: a beard has the colour of the hair.
    Own(u8),
}

impl Outfit {
    /// The models that it needs.
    pub fn models(&self) -> impl Iterator<Item = &String> {
        std::iter::once(&self.model).chain(self.wears.iter().map(|w| &w.model))
    }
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
    /// Those of them whom the Atlas has dressed.
    locals: Vec<Local>,
    /// The part of them that is fat.
    fat: f32,
}

/// One of a town's people, as the Atlas has dressed them.
#[derive(Debug, Clone)]
struct Local {
    outfit: u8,
    man: bool,
    fat: bool,
    /// Which colours are their own to choose.
    chooses: [bool; 5],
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
    /// What they look like.
    pub outfits: Vec<Outfit>,
    kinds: Vec<Kind>,
    skins: Palette,
    clothes: Vec<[Option<[u8; 3]>; 2]>,
    pub watches: Vec<Watch>,
    /// Those whose patrols come by now and then, and how rare that is: one time in so many.
    pub rounds: Vec<(Watch, f32)>,
    /// Those whom one can meet on the roads around it.
    pub roads: Vec<Watch>,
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

/// The model of somebody with what they have on. Nothing for a model that this engine doesn't know how to move.
fn dressed(folk: &Folk, roster: &Roster, looks: &Appearance) -> Option<Outfit> {
    let model = looks.model.as_ref()?;
    let figure = folk.body(model)?;
    let known = looks
        .wears
        .iter()
        .filter_map(|w| Some((w, roster.wear(&w.model)?)));
    let known: Vec<_> = known.filter(|_| figure.holds.is_some()).collect();
    let mut hides: Vec<String> = known.iter().flat_map(|(_, w)| w.hides.clone()).collect();
    if looks.bald && hides.is_empty() {
        hides = roster.hair().to_vec();
    }
    let dye = |text: &String| {
        let mut own = PAINTS.iter().map(|p| looks.colours.get(*p));
        match own.position(|c| c == Some(text)) {
            Some(n) => Some(Dye::Own(n as u8)),
            None => colour(text).map(Dye::Of),
        }
    };
    let wears = known.iter().map(|(w, what)| {
        let paints = w.paints.iter();
        Garment {
            model: w.model.clone(),
            on: what.on,
            paints: paints
                .filter_map(|(id, c)| Some((id.clone(), dye(c)?)))
                .collect(),
        }
    });
    Some(Outfit {
        model: model.clone(),
        wide: looks.size.map_or(1.0, |[wide, high]| wide / high.max(0.01)),
        hides,
        wears: wears.collect(),
    })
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
                let residents = country.roster.residents(id);
                let mine = residents.iter().flat_map(|r| &r.people);
                let mine = mine.filter(|p| p.race == race.id).filter_map(|p| {
                    let looks = &p.looks;
                    Some(Local {
                        outfit: all.outfit(dressed(folk, &country.roster, looks)?),
                        man: !p.female,
                        fat: looks.build.as_deref() == Some("fat"),
                        chooses: PAINTS.map(|p| looks.colours.contains_key(p)),
                    })
                });
                let locals: Vec<Local> = mine.collect();
                // Whoever finds nobody to dress like has the clothes of the race.
                let mut models = [&race.models.female, &race.models.male].map(Option::as_deref);
                for (man, model) in [false, true].into_iter().zip(&mut models) {
                    *model = model.filter(|_| locals.iter().all(|l| l.man != man));
                }
                let mut kind = all.kind(folk, race, *share, models);
                kind.fat = residents.map_or(0.0, |r| r.fat / 100.0);
                kind.locals = locals;
                all.kinds.push(kind);
            }
        }
        for id in folk.roads.get(id).into_iter().flatten() {
            if let Some((watch, Some(rounds))) = all.watch(folk, id) {
                let many = rounds.many;
                all.roads.push(Watch { many, ..watch });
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
            Some(self.outfit(Outfit {
                model: m.into(),
                wide: 1.0,
                hides: vec![],
                wears: vec![],
            }))
        });
        let hair = |of: &Both<Colours>| [&of.female, &of.male].map(|c| c.as_ref().map(palette));
        Kind {
            share,
            tall: race.tall,
            bodies,
            hair: hair(&race.hair).map(Option::unwrap_or_default),
            eyes: palette(&race.eyes),
            flies: race.id == FLIES,
            locals: vec![],
            fat: 0.0,
        }
    }

    /// The number of what somebody looks like.
    fn outfit(&mut self, looks: Outfit) -> u8 {
        let known = self.outfits.iter().position(|o| *o == looks);
        let n = known.unwrap_or_else(|| {
            self.outfits.push(looks);
            self.outfits.len() - 1
        });
        // More than these don't fit in a guise, and no town has as many.
        n.min(usize::from(u8::MAX)) as u8
    }

    /// Somebody who lives here.
    pub fn build(&self, dice: &mut Dice) -> Build {
        let kinds: Vec<(&Kind, f32)> = self.kinds.iter().map(|k| (k, k.share)).collect();
        match pick(dice, &kinds) {
            Some(kind) => self.one(kind, dice, false),
            None => Build::default(),
        }
    }

    /// Somebody whom the Atlas knows by name, exactly as it says. Nothing for whoever it has no model of. They may look like
    /// nobody else here, so this comes before anybody asks for [`Populace::outfits`].
    pub fn someone(&mut self, country: &Country, race: &str, looks: &Appearance) -> Option<Build> {
        let body = self.outfit(dressed(&country.folk, &country.roster, looks)?);
        let own = |paint: &str| looks.colours.get(paint).and_then(|c| colour(c));
        Some(Build {
            high: looks.tall.unwrap_or(TALL),
            steps: None,
            lift: if race == FLIES { LIFT[0] } else { 0.0 },
            guise: Some(Guise {
                body,
                colours: PAINTS.map(own),
                guard: false,
            }),
            who: None,
        })
    }

    /// One of the guards of this kind.
    pub fn guard(&self, watch: &Watch, dice: &mut Dice) -> Build {
        self.one(&watch.kind, dice, true)
    }

    fn one(&self, kind: &Kind, dice: &mut Dice, guard: bool) -> Build {
        // The World Lore doesn't say that most guards are men, but every model of one is.
        let man = guard || dice.chance(0.5);
        let fat = dice.chance(kind.fat);
        let mine = |l: &&Local| l.man == man && l.fat == fat;
        let fits: Vec<&Local> = kind.locals.iter().filter(mine).collect();
        let other = || kind.locals.iter().filter(|l| l.man == man).collect();
        let fits = if fits.is_empty() { other() } else { fits };
        let local = (!fits.is_empty()).then(|| *dice.pick(&fits));
        let man = usize::from(man);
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
            guise: local.map(|l| l.outfit).or(kind.bodies[man]).map(|body| {
                let mut colours = [skin, hair, eyes, clothes, trim];
                if let Some(local) = local {
                    // A maid's dress has its own colour, whoever wears it.
                    for (c, chooses) in colours.iter_mut().zip(local.chooses) {
                        *c = c.filter(|_| chooses);
                    }
                }
                Guise {
                    body,
                    colours,
                    guard,
                }
            }),
            who: None,
        }
    }
}
