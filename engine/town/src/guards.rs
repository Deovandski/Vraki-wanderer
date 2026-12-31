//! The guards of a town. Which kinds are on duty, how they look, how many go together and where they stand is the Atlas's
//! (`models/made/folk.json`). How many walk the streets at once, and where in a group everybody goes, is this engine's.

use crate::Dice;
use crate::folk::{Build, Populace, Watch};
use crate::geometry::{V2, gap};
use crate::people::{Path, Person, Walker, near};
use crate::raise::{BODY, Mark, Raising, Town};
use crate::routes::share;
use crate::solid::Solids;
use crate::watched::{Going, Key, Moment};

/// One in so many of a town's guards is on duty: the others sleep, or have the day off.
const SHIFTS: f32 = 3.0;
/// Which dice a group throws.
const GROUP: i64 = 5;
/// How far one row of a group walks behind the other, and how far apart two of a row are.
const ROW: f32 = 1.3;
pub(crate) const BESIDE: f32 = 1.1;
/// How much of anybody else's pace is theirs.
const SLOW: f64 = 0.75;

/// A group of guards that goes up and down a street.
#[derive(Debug, Clone)]
pub(crate) struct Patrol {
    /// The number of the street.
    path: usize,
    /// The number of the group there.
    n: i64,
    /// Everybody in it.
    all: Vec<Build>,
}

/// Those who only stand at an embassy.
fn only_embassy(watch: &Watch) -> bool {
    !watch.posts.is_empty() && watch.posts.iter().all(|p| p.kind == "embassy")
}

fn group(folk: &Populace, watch: &Watch, dice: &mut Dice) -> Vec<Build> {
    let [least, most] = watch.many.map(f32::from);
    let many = (least + dice.roll() * (most - least + 1.0)).min(most) as usize;
    (0..many.max(1)).map(|_| folk.guard(watch, dice)).collect()
}

/// Shares the guards who are on duty and stand nowhere out over the wide streets.
pub(crate) fn patrols(
    r: &Raising<'_>,
    folk: &Populace,
    paths: &[Path],
    posted: usize,
) -> Vec<Patrol> {
    // Forway's guards are at the embassies of others. Those walk the streets who have the town in their keeping.
    let Some(watch) = folk.watches.iter().find(|w| !only_embassy(w)) else {
        return vec![];
    };
    let on_duty = folk.guards as f32 / SHIFTS;
    let mean = watch.many.map(f32::from).iter().sum::<f32>() / 2.0;
    let left = ((on_duty - posted as f32) / mean).round();
    let least = if folk.guards > 0 { 1.0 } else { 0.0 };
    let groups = left.max(least) as usize;
    let mut dice = r.dice("patrols");
    let all = (0..groups).filter_map(|k| {
        let part = (k as f32 + dice.roll()) / groups as f32;
        Some(Patrol {
            path: street(paths, part)?,
            n: k as i64,
            all: group(folk, watch, &mut dice),
        })
    });
    all.collect()
}

/// The number of a street where one has come this far along all of the wide ones, or of the others where none is wide.
fn street(paths: &[Path], part: f32) -> Option<usize> {
    let wide = paths.iter().any(|p| p.carts);
    let all = || paths.iter().enumerate().filter(|(_, p)| p.carts == wide);
    let mut at = part * all().map(|(_, p)| p.long).sum::<f32>();
    let found = all().find(|(_, p)| {
        at -= p.long;
        at < 0.0
    });
    found.map(|(n, _)| n)
}

/// The guards who stand somewhere: on both sides of a door, or beside the road at a way out.
pub(crate) fn posted(
    r: &Raising<'_>,
    folk: &Populace,
    spots: &[Mark],
    exits: &[(V2, &atlas::Exit)],
    solids: &Solids,
) -> Vec<Person> {
    let mut found: Vec<Person> = vec![];
    for watch in &folk.watches {
        for post in &watch.posts {
            let mut dice = r.dice(&format!("guards/{}/{}", watch.id, post.at));
            // Where the middle of them is, which way they look, and how far to either side the first of them stand.
            let door = spots.iter().find(|m| m.id == post.at);
            let (at, way, clear) = if let Some(m) = door {
                let house = r.things.iter().find(|t| t.source == m.source);
                let out = house.map_or([0.0, 1.0], |t| [m.at[0] - t.x, m.at[1] - t.z]);
                (m.at, out, 1.9)
            } else {
                let exit = exits.iter().find(|(_, e)| e.id == post.at);
                let at = exit.map_or_else(|| r.plan.ground(post.xy), |(at, _)| *at);
                let street = r.nearest_street(at);
                let (way, half) = street.map_or(([1.0, 0.0], 2.0), |(m, edge, way)| {
                    (way, (gap(at, m) - edge).clamp(1.0, 6.0))
                });
                // They look the way that somebody comes from who isn't in the town yet.
                let home = {
                    let [x0, y0, x1, y1] = r.layout.frame.bounds;
                    r.plan.ground([(x0 + x1) / 2.0, (y0 + y1) / 2.0])
                };
                let out = (at[0] - home[0]) * way[0] + (at[1] - home[1]) * way[1];
                (at, way.map(|v| v * out.signum()), half + 0.7)
            };
            let long = way[0].hypot(way[1]).max(1e-3);
            let way = way.map(|v| v / long);
            for (k, build) in group(folk, watch, &mut dice).into_iter().enumerate() {
                let side = if k % 2 == 0 { 1.0 } else { -1.0 };
                let aside = side * (clear + (k / 2) as f32 * BESIDE);
                let p = [at[0] - way[1] * aside, at[1] + way[0] * aside];
                let free = r.ground.at(p[0], p[1]).walkable() && solids.clear(p, BODY);
                if free && found.iter().all(|q| gap(q.at, p) > 2.0 * BODY) {
                    found.push(Person {
                        at: p,
                        way,
                        look: 0,
                        step: false,
                        stays: true,
                        build,
                    });
                }
            }
        }
    }
    found
}

impl Town {
    /// A group of guards of this kind who are out on a road near here, by the name of their patrol.
    pub fn on_patrol(&self, kind: &str, name: &str) -> Vec<Build> {
        let watch = self.folk.roads.iter().find(|w| w.id == kind);
        let group = watch.map(|w| group(&self.folk, w, &mut Dice::new(name)));
        group.unwrap_or_default()
    }

    /// Where each of them goes, when their first row is at a spot and has gone so far.
    pub fn group(&self, all: &[Build], at: V2, way: V2, gone: f32, stays: bool) -> Vec<Person> {
        let one = |(k, build): (usize, &Build)| {
            let last = k + 1 == all.len() && k % 2 == 0;
            let side = match k % 2 {
                _ if last => 0.0,
                0 => -BESIDE / 2.0,
                _ => BESIDE / 2.0,
            };
            let back = (k / 2) as f32 * ROW;
            let gone = gone + back;
            Person {
                at: [
                    at[0] - way[0] * back - way[1] * side,
                    at[1] - way[1] * back + way[0] * side,
                ],
                way,
                look: 0,
                step: !stays && Person::foot(gone),
                stays,
                build: if stays { *build } else { build.gone(gone) },
            }
        };
        all.iter().enumerate().map(one).collect()
    }

    /// The patrols from elsewhere that are here at an hour of [`Town::today`], with what they are watched by: "you can see sometimes guards of the kingdom
    /// outside the main kingdom city as well, usually a group patrolling about" (Deovandski, 2026-12-30).
    fn rounds(&self, now: Moment<'_>) -> Vec<(Patrol, (Key, bool))> {
        /// How many hours one stays.
        const STAYS: f32 = 3.0;
        let part = (now.hour / STAYS) as i64;
        // Those of the hours before are still there for whoever watches them.
        let before = (part > 0 && now.watched.is_some()).then(|| part - 1);
        let mut come = vec![];
        for when in std::iter::once(part).chain(before) {
            for (n, (watch, every)) in self.folk.rounds.iter().enumerate() {
                let n = n as i64;
                let mut dice = self.names.numbered([self.today, when, GROUP + n]);
                if !dice.chance(1.0 / every.max(1.0)) {
                    continue;
                }
                let Some(path) = street(&self.paths, dice.roll()) else {
                    continue;
                };
                let patrol = Patrol {
                    path,
                    // They have a number that nobody of the town has.
                    n: -1 - n,
                    all: group(&self.folk, watch, &mut dice),
                };
                come.push((patrol, ((Going::Patrol, when, n), when == part)));
            }
        }
        come
    }

    /// Those within `far` metres of a spot. They are on duty at every hour.
    pub(crate) fn guards(&self, from: V2, far: f32, now: Moment<'_>) -> Vec<Person> {
        /// How near its end of the street one begins to go over to the other side.
        const TURNS: f32 = 1.5;
        let posts = self.posts.iter().filter(|p| gap(p.at, from) < far);
        let mut found: Vec<Person> = posts.copied().collect();
        let rounds = self.rounds(now);
        let own = self.patrols.iter().map(|p| (p, None));
        for (patrol, comes) in own.chain(rounds.iter().map(|(p, key)| (p, Some(*key)))) {
            let p = &self.paths[patrol.path];
            if !near(&p.line, from, far) {
                continue;
            }
            let (routes, two) = self.marches(p, BESIDE / 2.0);
            let mut dice = p.family.numbered([patrol.n, GROUP, 0]);
            let (pace, begin) = (dice.between(0.9, 1.5), dice.roll());
            let Some((route, begin)) = share(routes, begin) else {
                continue;
            };
            let begin = if dice.chance(0.5) { begin } else { 2.0 - begin };
            let gone = f64::from(begin * route.long()) + now.seconds * SLOW * f64::from(pace);
            let first = Walker::on(route, gone);
            if comes.is_some_and(|(key, due)| !now.shows(key, due, first.at)) {
                continue;
            }
            for (k, build) in patrol.all.iter().enumerate() {
                let last = k + 1 == patrol.all.len() && k % 2 == 0;
                let (row, beside) = match k % 2 {
                    // Where two have no room beside each other, they walk in one line.
                    _ if !two => (k, 0.0),
                    _ if last => (k / 2, 0.0),
                    0 => (k / 2, -BESIDE / 2.0),
                    _ => (k / 2, BESIDE / 2.0),
                };
                let w = first.behind(row as f32 * ROW);
                // Where they turn round, whoever was on the left goes over to the other side, and is on the left again.
                let side = beside * (w.before_a_turn() / TURNS).min(1.0);
                let at = [w.at[0] - w.way[1] * side, w.at[1] + w.way[0] * side];
                if gap(at, from) < far {
                    found.push(Person {
                        at,
                        way: w.way,
                        look: 0,
                        step: Person::foot(w.gone),
                        stays: false,
                        build: build.gone(w.gone),
                    });
                }
            }
        }
        found
    }
}
