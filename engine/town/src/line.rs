//! The Sorefaries Line of Flatland: "A zip line from the mountain into the base of the Skin Peeler Geyser. Goes really
//! fast" (the World Lore, City.md).
//!
//! The Atlas marks the spot of it, at the foot of the mountain in the north. How high it begins and how fast "really
//! fast" is are this engine's. The ground of a town is flat, so the mountain reaches the spot with a spur of rock. Its top
//! is a [`Room`] beside the town, like the gallery of a lighthouse (`lookouts.rs`), and from there one rides.
//!
//! Like the people and the boats, whoever rides is never stored: the time says how far they are.

use crate::dice::Dice;
use crate::geometry::{V2, gap};
use crate::passage::Passage;
use crate::people::LOOKS;
use crate::raise::{BODY, Raising, Town};
use crate::rooms::Room;
use crate::sights::Sight;
use crate::solid::Solids;
use crate::thing::{SourceId, Stand, Thing};
use std::f32::consts::TAU;

/// How wide the spur is at its foot, how wide its top is, and how high that is.
pub const SPUR: [f32; 3] = [40.0, 11.0, 52.0];
/// How high over the top of the spur the line begins, how far from the middle of it, and how high it ends.
const BEGINS: V2 = [3.2, 3.4];
const ENDS: f32 = 3.4;
/// How far the line hangs down in its middle.
const SAG: f32 = 5.0;
/// Metres a second, and how fast one gets there and stops again.
const PACE: f32 = 36.0;
const START: f32 = 7.0;
const STOP: f32 = 10.0;
/// Where the line is lower than this, no house may stand under it.
const OVER: f32 = 21.0;
/// How long the stairs take, in metres of height an hour.
const CLIMB_AN_HOUR: f32 = 600.0;

/// A zip line.
#[derive(Debug, Clone)]
pub struct Line {
    /// Its upper end and its lower one: east, up and south.
    pub from: [f32; 3],
    /// See `from`.
    pub to: [f32; 3],
    /// Where one stands after the ride, and which way one looks.
    pub land: (V2, f32),
    family: Dice,
}

/// Somebody on the line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rider {
    /// Where they hold on to it: east, up and south.
    pub at: [f32; 3],
    /// How they look, as for a [`crate::Person`].
    pub look: u8,
}

impl Line {
    /// How long it is, in metres.
    pub fn long(&self) -> f32 {
        gap([self.from[0], self.from[2]], [self.to[0], self.to[2]])
    }

    /// The spot of the line at a part of its way, from 0 to 1.
    pub fn on(&self, part: f32) -> [f32; 3] {
        let [x, y, z] = [0, 1, 2].map(|i| self.from[i] + (self.to[i] - self.from[i]) * part);
        [x, y - SAG * 4.0 * part * (1.0 - part), z]
    }

    /// How long a ride takes, in seconds.
    pub fn takes(&self) -> f32 {
        // As if one went at full speed all the way, and half of the start and of the stop on top.
        self.long() / PACE + PACE / 2.0 / START + PACE / 2.0 / STOP
    }

    /// Where one is so many seconds after the start, or nothing once the ride is over.
    pub fn at(&self, seconds: f32) -> Option<[f32; 3]> {
        let left = self.takes() - seconds;
        if left <= 0.0 {
            return None;
        }
        let gone = if seconds < PACE / START {
            START * seconds.max(0.0).powi(2) / 2.0
        } else if left < PACE / STOP {
            self.long() - STOP * left * left / 2.0
        } else {
            PACE * (seconds - PACE / START / 2.0)
        };
        Some(self.on(gone / self.long()))
    }
}

/// Hangs the line between the spur and the geyser, once both stand, and keeps the houses out from under it.
pub(crate) fn hang(r: &mut Raising<'_>) {
    let find = |s: Sight| r.things.iter().position(|t| t.stand == Stand::Sight(s));
    let (Some(spur), Some(geyser)) = (find(Sight::Spur), find(Sight::SkinPeeler)) else {
        return;
    };
    let source = r.things[spur].source;
    let [top, base] = [spur, geyser].map(|n| [r.things[n].x, r.things[n].z]);
    let long = gap(top, base);
    let way = [0, 1].map(|i| (base[i] - top[i]) / long);
    // It ends at the first dry ground on this side of the pond.
    let before = |far: f32| [base[0] - way[0] * far, base[1] - way[1] * far];
    let dry = |far: f32| r.ground.at(before(far)[0], before(far)[1]).walkable();
    let Some(edge) = (12..60u8)
        .map(f32::from)
        .find(|far| (0..6u8).all(|n| dry(far + f32::from(n))))
    else {
        return;
    };
    let looks = way[0].atan2(-way[1]);
    r.things[spur].turn = looks;
    let end = before(edge + 5.0);
    let begin = [top[0] + way[0] * BEGINS[1], top[1] + way[1] * BEGINS[1]];
    let line = Line {
        from: [begin[0], SPUR[2] + BEGINS[0], begin[1]],
        to: [end[0], ENDS, end[1]],
        land: (before(edge + 2.5), looks),
        family: r.dice("sorefaries-line/riders"),
    };
    r.things.push(Thing {
        stand: Stand::Sight(Sight::LineEnd),
        x: end[0],
        z: end[1],
        w: 3.4,
        d: 0.4,
        turn: looks,
        high: ENDS + 0.6,
        source,
        lot: None,
    });
    r.kept.push((top, SPUR[0] / 2.0 + 7.0));
    r.kept.extend(line.low());
    r.line = Some(line);
}

impl Line {
    /// Where it hangs so low that a house or a tree would be in the way: circles around each spot.
    pub(crate) fn low(&self) -> impl Iterator<Item = (V2, f32)> + '_ {
        const EVERY: f32 = 4.0;
        let steps = (self.long() / EVERY).ceil() as u16;
        (0..=steps)
            .map(move |n| self.on(f32::from(n) / f32::from(steps)))
            .filter(|p| p[1] < OVER)
            .map(|p| ([p[0], p[2]], 5.0))
    }
}

/// Opens the way up the spur, and the ride down from it.
pub(crate) fn open(r: &mut Raising<'_>, taken: usize) -> Option<Room> {
    let line = r.line.clone()?;
    let spur = *(r.things.iter()).find(|t| t.stand == Stand::Sight(Sight::Spur))?;
    let m = [spur.x, spur.z];
    let at = |way: V2, far: f32| [m[0] + way[0] * far, m[1] + way[1] * far];
    let foot = SPUR[0] / 2.0;
    /// How far the porch stands out of the rock, and how far before it one goes in.
    const OUT: f32 = 0.6;
    const LINE: f32 = 0.7;
    let solids = r.solids();
    let free = |way: V2| {
        (1..7u8).all(|n| {
            let p = at(way, foot + f32::from(n));
            solids.clear(p, BODY + 0.6) && r.ground.at(p[0], p[1]).walkable()
        })
    };
    // The way up is on the side of the street, or as near to it as something else lets one.
    let street = r.nearest_street(m).map_or(line.land.0, |s| s.0);
    let toward = |way: V2| way[0] * (street[0] - m[0]) + way[1] * (street[1] - m[1]);
    let way = (0..32u8)
        .map(|k| (f32::from(k) / 32.0 * TAU).sin_cos().into())
        .filter(|way| free(*way))
        .max_by(|a, b| toward(*a).total_cmp(&toward(*b)))?;
    let porch = at(way, foot + OUT - 2.4);
    r.things.push(Thing {
        stand: Stand::Sight(Sight::Porch),
        x: porch[0],
        z: porch[1],
        w: 4.2,
        d: 4.8,
        turn: way[0].atan2(-way[1]),
        high: 3.6,
        ..spur
    });

    let mut source = r.source_of(spur.source);
    let (id, name) = (source.item.clone(), source.label.clone());
    let name = name.trim_end_matches(" (landmark)").to_string();
    source.rule = Some("the zip line begins on a spur of the mountain, and one may ride it");
    let source = r.add_source(source);
    let away = beside_town(r, taken);
    let up_there = |way: V2, far: f32| {
        let p = at(way, far);
        [p[0] + away[0], p[1] + away[1]]
    };
    let ahead: V2 = line.land.1.sin_cos().into();
    let ahead = [ahead[0], -ahead[1]];
    let back = |way: V2| way.map(|v| -v);
    let mut passage = |kind, at, way, half, to, hours| {
        r.passages.push(Passage {
            kind,
            name: name.clone(),
            at,
            way,
            half,
            to,
            hours,
            source,
        });
    };
    let climb = SPUR[2] / CLIMB_AN_HOUR;
    let on_top = (up_there(ahead, -1.2), line.land.1);
    let door = at(way, foot + OUT + LINE);
    let out = (at(way, foot + OUT + LINE + 1.2), way[0].atan2(-way[1]));
    let edge = SPUR[1] / 2.0 - BODY - 0.6;
    passage("lookout", door, back(way), 1.3, on_top, climb);
    passage(
        "lookout-down",
        up_there(ahead, -edge),
        back(ahead),
        1.0,
        out,
        climb,
    );
    let ride = line.takes() / 3600.0;
    passage("ride", up_there(ahead, edge), ahead, 1.6, line.land, ride);
    let top = Thing {
        x: spur.x + away[0],
        z: spur.z + away[1],
        w: SPUR[1],
        d: SPUR[1],
        source,
        ..spur
    };
    Some(Room {
        outside: None,
        id,
        name,
        kind: "lookout".into(),
        things: vec![],
        people: vec![],
        marks: vec![],
        away,
        chart: None,
        inner: crate::Inner::default(),
        steps: vec![],
        wells: vec![],
        up: Some(SPUR[2]),
        round: true,
        solids: Solids::new(&[]),
        house: top,
    })
}

/// Where a room beside the town has space, after so many others.
pub(crate) fn beside_town(r: &Raising<'_>, taken: usize) -> V2 {
    [
        0.0,
        r.ground.h as f32 * r.ground.cell + 400.0 + taken as f32 * 50.0,
    ]
}

impl Raising<'_> {
    /// The rock that the line begins on.
    pub(crate) fn spur(&mut self, at: V2, source: SourceId) -> V2 {
        let far = SPUR[0] / 2.0;
        let at = self.settle(at, far + 2.0);
        let (turn, v) = self.facing(at);
        self.things.push(Thing {
            stand: Stand::Sight(Sight::Spur),
            x: at[0],
            z: at[1],
            w: SPUR[0],
            d: SPUR[0],
            turn,
            high: SPUR[2],
            source,
            lot: None,
        });
        [at[0] + v[0] * (far + 4.0), at[1] + v[1] * (far + 4.0)]
    }
}

impl Town {
    /// Its zip line, if it has one.
    pub fn line(&self) -> Option<&Line> {
        self.line.as_ref()
    }

    /// Everybody who rides the line at a moment, from 6 AM to 10 PM.
    pub fn riders(&self, seconds: f64, hour: f32) -> Vec<Rider> {
        /// Seconds from one rider to the next, and how many of these starts nobody takes.
        const EVERY: f64 = 11.0;
        const NOBODY: f32 = 0.4;
        let Some(line) = &self.line else {
            return vec![];
        };
        if !(6.0..22.0).contains(&hour) {
            return vec![];
        }
        let last = (seconds / EVERY).floor();
        let on = (f64::from(line.takes()) / EVERY).ceil() as u16;
        (0..=on)
            .filter_map(|n| {
                let start = last - f64::from(n);
                let mut dice = line.family.numbered([start as i64, 0, 0]);
                if dice.chance(NOBODY) {
                    return None;
                }
                let look = (dice.roll() * f32::from(LOOKS)) as u8;
                let at = line.at((seconds - start * EVERY) as f32)?;
                Some(Rider { at, look })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line() -> Line {
        Line {
            from: [0.0, 55.0, 0.0],
            to: [600.0, 3.4, 600.0],
            land: ([600.0, 600.0], 0.0),
            family: Dice::new("test"),
        }
    }

    #[test]
    fn a_ride_starts_at_the_top_never_leaps_and_ends_at_the_bottom() {
        let line = line();
        let mut before = line.at(0.0).unwrap();
        assert_eq!(before, line.from);
        let mut seconds = 0.0;
        let mut fastest: f32 = 0.0;
        while let Some(now) = line.at(seconds) {
            let went = gap([before[0], before[2]], [now[0], now[2]]);
            fastest = fastest.max(went / 0.1);
            assert!(went <= PACE * 0.1 + 0.02, "{went} m at {seconds} s");
            (before, seconds) = (now, seconds + 0.1);
        }
        assert!(fastest > 35.0, "it goes really fast");
        assert!(gap([before[0], before[2]], [600.0, 600.0]) < 0.5);
    }

    #[test]
    fn it_only_goes_down() {
        let line = line();
        let ys: Vec<f32> = (0..=50u8)
            .map(|n| line.on(f32::from(n) / 50.0)[1])
            .collect();
        assert!(ys.is_sorted_by(|a, b| a > b), "{ys:?}");
    }
}
