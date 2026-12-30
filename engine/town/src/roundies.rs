//! The White Roundies, which come up to the shores in winter, and the people who meet them.
//!
//! "Every winter, white roundies arrive. People tend to party with them because they behave like a dog but are the size of
//! a human" (the World Lore, City.md, of Endlessfog and Triangle). They come "from Freeish to as far as Sanbi, to eat tons
//! of fish" (Fauna.md), and "Triangle Citizens tend to keep them at bay". On which beach they lie, and how many, is this
//! engine's own rule. Like all the animals, a name and the time say where each one is.

use crate::animals::{Animal, Beast, part};
use crate::dice::Dice;
use crate::folk::Build;
use crate::geometry::{V2, gap};
use crate::ground::{Ground, Kind};
use crate::people::{self, LOOKS, Person};
use crate::raise::{Mark, Raising, Town};
use crate::solid::Solids;
use std::f32::consts::TAU;

/// The cities that they come to.
const CITIES: [&str; 4] = ["endlessfog", "freeish", "sanbi", "triangle"];
/// The one whose people keep away from them.
const ALOOF: &str = "triangle";
/// How many beaches of a city they lie on, and how far apart those are.
const BEACHES: usize = 3;
const APART: f32 = 160.0;
/// How far from the water one lies, how far it is to the next one, and how much room each needs.
const BACK: f32 = 4.2;
const NEXT: f32 = 5.4;
const ROOM: f32 = 2.0;
/// How far out the others may swim: the nearest that has water all around.
const OUT: [f32; 5] = [17.0, 21.0, 26.0, 32.0, 40.0];
/// How wide the widest of their rounds is.
const ROUND: f32 = 11.7;

/// A beach that they lie on.
#[derive(Debug, Clone)]
pub(crate) struct Beach {
    /// The middle of it, at the water.
    at: V2,
    /// Where each one lies.
    beds: Vec<V2>,
    /// Which way the sea is.
    sea: V2,
    /// The middle of the round that some swim.
    round: V2,
    guests: Vec<Person>,
    family: Dice,
}

/// The way to the open sea from a spot on the shore, when there is one on one side, and land on the other.
fn sea(g: &Ground, at: V2) -> Option<V2> {
    const WAYS: u8 = 24;
    let look = |far: f32| {
        let mut sum = [0.0, 0.0];
        let mut wet = 0;
        for n in 0..WAYS {
            let (s, c) = (f32::from(n) / f32::from(WAYS) * TAU).sin_cos();
            if g.at(at[0] + c * far, at[1] + s * far) == Kind::Water {
                sum = [sum[0] + c, sum[1] + s];
                wet += 1;
            }
        }
        (sum, wet)
    };
    let (sum, wet) = look(18.0);
    if !(9..=14).contains(&wet) {
        return None;
    }
    let long = sum[0].hypot(sum[1]);
    let way = sum.map(|v| v / long.max(1e-3));
    // A river has another side.
    let open = (3..14).all(|n| {
        let far = f32::from(n as u8) * 9.0;
        let p = [at[0] + way[0] * far, at[1] + way[1] * far];
        g.index(p[0], p[1]).is_some() && g.at(p[0], p[1]) == Kind::Water
    });
    (long > 5.0 && open).then_some(way)
}

/// Finds their beaches: the open ones that are nearest to where the town's people are.
pub(crate) fn beaches(r: &Raising<'_>, spots: &[Mark], solids: &Solids) -> Vec<Beach> {
    let id = r.layout.id.as_str();
    if !CITIES.contains(&id) {
        return vec![];
    }
    let g = &r.ground;
    let step = (6.0 / g.cell).ceil() as usize;
    let mut found: Vec<(f32, V2, V2)> = vec![];
    for j in (step..g.h - step).step_by(step) {
        for i in (step..g.w - step).step_by(step) {
            let n = j * g.w + i;
            // One of the four beside it is water, and it is not.
            let beside = [n - step, n + step, n - step * g.w, n + step * g.w];
            if g.kinds[n].wet() || !beside.iter().any(|k| g.kinds[*k] == Kind::Water) {
                continue;
            }
            let at = g.spot(n);
            let Some(way) = sea(g, at) else { continue };
            let far = spots.iter().map(|s| gap(s.at, at)).fold(f32::MAX, f32::min);
            found.push((far, at, way));
        }
    }
    // Not at somebody's door.
    found.retain(|f| f.0 > 25.0);
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut beaches: Vec<Beach> = vec![];
    for (_, at, way) in found {
        if beaches.len() == BEACHES {
            break;
        }
        if beaches.iter().any(|b| gap(b.at, at) < APART) {
            continue;
        }
        let family = Dice::new(&format!("{id}/roundies/{}", beaches.len()));
        beaches.extend(settle(g, solids, at, way, family, id != ALOOF));
    }
    beaches
}

/// Lays a group of them down along the water, if there is room for one.
fn settle(
    g: &Ground,
    solids: &Solids,
    at: V2,
    sea: V2,
    family: Dice,
    liked: bool,
) -> Option<Beach> {
    let mut dice = family.clone();
    let along = [-sea[1], sea[0]];
    let spot = |u: f32, v: f32| {
        [
            at[0] + along[0] * u - sea[0] * v,
            at[1] + along[1] * u - sea[1] * v,
        ]
    };
    let free = |p: V2, room: f32| {
        solids.clear(p, room)
            && (0..8).all(|n| {
                let (s, c) = (n as f32 / 8.0 * TAU).sin_cos();
                g.at(p[0] + c * room, p[1] + s * room).walkable()
            })
    };
    // How far from the middle line the last dry spot is, before the water begins.
    let edge = |u: f32| {
        let steps = (0..40).map(|n| 20.0 - n as f32);
        steps
            .take_while(|v| {
                let p = spot(u, *v);
                g.at(p[0], p[1]).walkable()
            })
            .last()
    };
    let mut beds = vec![];
    for n in -4..=4i8 {
        let u = f32::from(n) * NEXT + dice.between(-0.6, 0.6);
        let row = if n % 2 == 0 { 0.0 } else { 3.4 };
        let Some(v) = edge(u) else { continue };
        let p = spot(u, v + BACK + row + dice.between(0.0, 0.7));
        if v < 18.0 && free(p, ROOM) && beds.iter().all(|b| gap(*b, p) > 4.4) {
            beds.push(p);
        }
    }
    if beds.len() < 5 {
        return None;
    }
    let mut guests = vec![];
    let count = if liked { 7 } else { 0 };
    for _ in 0..count * 3 {
        if guests.len() == count {
            break;
        }
        // Each stands with one of them, close enough to rub its belly.
        let bed = *dice.pick(&beds);
        let (s, c) = dice.between(0.0, TAU).sin_cos();
        let p = [bed[0] + c * 2.9, bed[1] + s * 2.9];
        let apart = beds.iter().all(|b| gap(*b, p) > 2.6)
            && guests.iter().all(|q: &Person| gap(q.at, p) > 1.1);
        if apart && free(p, 0.5) {
            guests.push(Person {
                at: p,
                way: [-c, -s],
                look: (dice.roll() * f32::from(LOOKS)) as u8,
                step: false,
                stays: true,
                build: Build::default(),
            });
        }
    }
    let wet = |m: &V2| {
        (0..40).all(|n| {
            let (s, c) = (n as f32 / 20.0 * TAU).sin_cos();
            let r = if n < 20 { ROUND + 2.0 } else { ROUND / 2.0 };
            g.at(m[0] + c * r, m[1] + s * r) == Kind::Water
        })
    };
    let round = OUT.into_iter().map(|v| spot(0.0, -v)).find(wet)?;
    Some(Beach {
        at,
        beds,
        sea,
        round,
        guests,
        family,
    })
}

impl Beach {
    /// One that lies in the sand. Now and then it shuffles a little way ahead, and back again.
    fn rests(&self, n: usize, seconds: f64) -> Beast {
        const SHUFFLES: f32 = 0.12;
        let mut dice = self.family.numbered([n as i64, 1, 0]);
        let bed = self.beds[n];
        // Most of them look at the sea.
        let turn = dice.between(-0.9, 0.9) + if dice.chance(0.3) { TAU / 2.0 } else { 0.0 };
        let (s, c) = turn.sin_cos();
        let way = [
            self.sea[0] * c - self.sea[1] * s,
            self.sea[0] * s + self.sea[1] * c,
        ];
        let now = part(seconds, dice.between(17.0, 29.0), dice.roll());
        let ahead = match now {
            n if n < SHUFFLES => n / SHUFFLES,
            n if (0.5..0.5 + SHUFFLES).contains(&n) => 1.0 - (n - 0.5) / SHUFFLES,
            n if n < 0.5 => 1.0,
            _ => 0.0,
        };
        Beast {
            animal: Animal::Roundie {
                male: n.is_multiple_of(2),
                swims: false,
            },
            at: [bed[0] + way[0] * ahead * 0.7, bed[1] + way[1] * ahead * 0.7],
            high: 0.0,
            way,
            step: Some(part(seconds, dice.between(3.0, 4.6), dice.roll())),
        }
    }

    /// One that looks for fish before the beach.
    fn swims(&self, n: u8, seconds: f64) -> Beast {
        const PACE: f32 = 1.4;
        let mut dice = self.family.numbered([i64::from(n), 2, 0]);
        let r = ROUND - 3.6 * f32::from(n);
        let turn = (part(seconds, TAU * r / PACE, dice.roll())) * TAU;
        let (s, c) = turn.sin_cos();
        Beast {
            animal: Animal::Roundie {
                male: n == 1,
                swims: true,
            },
            at: [self.round[0] + c * r, self.round[1] + s * r],
            high: 0.0,
            way: [-s, c],
            step: Some(part(seconds, 2.6, dice.roll())),
        }
    }
}

impl Town {
    fn beaches_near(&self, at: V2, far: f32) -> impl Iterator<Item = &Beach> {
        let (from, room) = self.eyes(at);
        let near = move |b: &&Beach| room.is_none() && gap(b.at, from) < far;
        self.beaches.iter().filter(near)
    }

    /// The White Roundies within `far` metres of whoever stands at a spot, for as long as it is winter.
    pub fn roundies(&self, at: V2, far: f32, seconds: f64) -> Vec<Beast> {
        self.beaches_near(at, far)
            .flat_map(|b| {
                let beds = (0..b.beds.len()).map(|n| b.rests(n, seconds));
                beds.chain((0..3).map(|n| b.swims(n, seconds)))
            })
            .collect()
    }

    /// Who is with them, at an `hour` of the day.
    pub fn with_roundies(&self, at: V2, far: f32, hour: f32) -> Vec<Person> {
        let awake = people::out(hour);
        self.beaches_near(at, far)
            .flat_map(|b| {
                let there = (b.guests.len() as f32 * awake).round() as usize;
                let guests = b.guests[..there].iter();
                guests.map(|p| self.known(*p)).collect::<Vec<_>>()
            })
            .collect()
    }

    /// The beaches that they come to: a spot at the water, and the way to the sea. None where they don't.
    pub fn roundie_beaches(&self) -> Vec<(V2, V2)> {
        self.beaches.iter().map(|b| (b.at, b.sea)).collect()
    }
}
