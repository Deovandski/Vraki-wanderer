//! What somebody hears: which sound, from which side, how loud, how dull and when.
//!
//! This crate plays nothing and knows no browser. Whoever does asks [`Ears::listen`] a few times a second and gets two
//! kinds of answers: what goes on and on ([`Heard::On`]), and what sounds once within the next moment ([`Heard::Once`]).
//! Which sound stands for what, how loud it is and how far it carries is in `sounds/sounds.json` ([`atlas::Sounds`]).
//!
//! Like everything that moves here, nothing is stored and nothing is thrown by the clock: which bird calls in which second
//! goes by the name of the town and the number of that second.

mod around;
mod behind;
mod moving;
mod places;
mod ride;

pub use around::{Around, Shore, tread};
use atlas::{GROUNDS, Sounds};
pub use behind::Behind;
use places::Places;
pub use ride::Ride;
use std::collections::HashMap;
use town::{Dice, Kind, Town, V2};

/// How far ahead of now is told what sounds, in seconds. Whoever asks more often than that misses nothing.
pub const AHEAD: f64 = 0.16;

/// Whoever listens.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Listener {
    /// Where their ears are: east, up and south.
    pub at: [f32; 3],
    /// Which way they look: 0 is north, clockwise, in radians.
    pub yaw: f32,
    /// How many steps their feet have made, and how many they make in a second. Nothing for somebody who rides or flies.
    pub steps: Option<(f64, f64)>,
    /// How often the wings of what they ride have beaten, and how hard those beat.
    pub beats: Option<(f64, f32)>,
    /// The wagon or the boat that they ride on.
    pub rides: Option<Ride>,
    /// The wagon or the boat of the nearest trader who is on the road.
    pub meets: Option<Ride>,
    /// How fast they go through the air, in metres a second. 0 on the ground.
    pub flies: f32,
    /// The room they are in.
    pub room: Option<usize>,
    /// Where they would hear the street from, unless they are behind a shut door.
    pub street: Option<V2>,
    /// Are they inside of a mountain, where there is no weather and no bird?
    pub under: bool,
}

/// The moment it is.
#[derive(Debug, Clone, Copy, Default)]
pub struct Moment<'a> {
    /// Seconds since the visit began.
    pub seconds: f64,
    /// The hour of the day.
    pub hour: f32,
    /// How hard it rains, 0 to 1.
    pub rain: f32,
    /// How much snow lies, 0 to 1.
    pub snow: f32,
    /// How fast the wind goes, in metres a second.
    pub wind: f32,
    /// Who watches: whoever they see stays past their hour, and so is heard.
    pub watched: Option<&'a town::Watched>,
}

impl<'a> Moment<'a> {
    /// The same moment for a town, at this second.
    pub(crate) fn at(&self, seconds: f64) -> town::Moment<'a> {
        town::Moment {
            seconds,
            hour: self.hour,
            watched: self.watched,
        }
    }
}

/// Something to hear.
#[derive(Debug, Clone, PartialEq)]
pub enum Heard<'a> {
    /// It goes on and on, until it isn't told any more.
    On {
        /// What it is, and the how manieth of that.
        cue: &'a str,
        /// The nearest is 0.
        n: usize,
        /// Which sound.
        sound: &'a str,
        /// How it comes.
        how: How,
    },
    /// It sounds once.
    Once {
        /// Which sound.
        sound: &'a str,
        /// Which of its takes.
        take: usize,
        /// In how many seconds.
        after: f32,
        /// How much faster than it was recorded.
        rate: f32,
        /// How it comes.
        how: How,
    },
}

/// How a sound comes to somebody's ears.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct How {
    /// How loud, 0 to 1.
    pub gain: f32,
    /// From which side: -1 is left and 1 is right.
    pub side: f32,
    /// What is over this many hertz is lost on the way.
    pub under: f32,
}

/// Nothing is lost on the way.
const ALL: f32 = 16_000.0;
/// What is quieter than this isn't worth a player.
const FAINT: f32 = 0.004;

/// What somebody who listens has to remember from one time to the next.
#[derive(Debug, Clone, Default)]
pub struct Ears {
    /// What sounds at a spot of the town, and which town that is.
    places: Places,
    /// Up to when everything was told.
    until: f64,
    /// When their own foot came down last.
    trod: f64,
    /// How often the wings under them had beaten.
    beats: f64,
    /// How many hooves have come down before the wagon under them.
    trot: [f64; 2],
    /// Which doors near them were open.
    doors: HashMap<usize, bool>,
    /// The buildings that sounds go around.
    behind: behind::Behind,
}

/// One time that somebody listens.
pub(crate) struct Listening<'a> {
    pub sounds: &'a Sounds,
    pub town: &'a Town,
    pub who: &'a Listener,
    pub now: &'a Moment<'a>,
    /// From when to when it is told what sounds.
    pub from: f64,
    pub to: f64,
    /// How much of the street comes through the walls, 0 to 1.
    pub through: f32,
    pub family: Dice,
    pub heard: Vec<Heard<'a>>,
    /// The buildings around them.
    pub behind: behind::Behind,
}

impl<'a> Listening<'a> {
    /// How something at a spot comes to the ears, by how far its cue carries.
    fn how(&self, near: f32, far: f32, at: [f32; 3], much: f32) -> How {
        let d = [0, 1, 2].map(|i| at[i] - self.who.at[i]);
        let flat = d[0].hypot(d[2]);
        let long = flat.hypot(d[1]);
        let (s, c) = self.who.yaw.sin_cos();
        let right = (d[0] * c + d[2] * s) / flat.max(0.01);
        let ahead = (d[0] * s - d[2] * c) / flat.max(0.01);
        // Right beside one a sound comes from both sides, and behind one's back it is a little duller.
        let beside = (flat / 4.0).min(1.0);
        let fades = (1.0 - (long / far).powi(2)).max(0.0);
        How {
            gain: much * near / (near + long) * fades,
            side: right * 0.85 * beside,
            under: ALL * (-long / 110.0).exp() * (1.0 + 0.25 * (ahead * beside).min(0.0)),
        }
    }

    /// Takes away what stays outside of the walls.
    fn walls(&self, how: How) -> How {
        How {
            gain: how.gain * self.through,
            under: how.under * self.through.powf(1.6),
            ..how
        }
    }

    /// Something that goes on at a spot.
    pub fn on(&mut self, cue: &str, n: usize, at: [f32; 3], much: f32, outside: bool) {
        let Some(c) = self.sounds.cue(cue) else {
            return;
        };
        let mut how = self.how(c.near, c.far, at, c.gain * much);
        if outside {
            how = self.walls(how);
            if how.gain > FAINT {
                let shade = self.behind.shade(self.who.at, at);
                let shade = self.behind.eased(cue, n, shade, self.now.seconds);
                how = shaded(how, shade);
            }
        }
        self.push_on(c, n, how);
    }

    /// Something that goes on all around.
    pub fn all_around(&mut self, cue: &str, much: f32, outside: bool) {
        let Some(c) = self.sounds.cue(cue) else {
            return;
        };
        let mut how = How {
            gain: c.gain * much.clamp(0.0, 1.0),
            side: 0.0,
            under: ALL,
        };
        if outside {
            how = self.walls(how);
        }
        self.push_on(c, 0, how);
    }

    fn push_on(&mut self, c: &'a atlas::Cue, n: usize, how: How) {
        if how.gain > FAINT {
            self.heard.push(Heard::On {
                cue: &c.cue,
                n,
                sound: &c.sounds[0],
                how,
            });
        }
    }

    /// Something that sounds once, at a moment and at a spot.
    pub fn once(&mut self, cue: &str, when: f64, at: [f32; 3], much: f32, dice: &mut Dice) {
        if let Some(c) = self.sounds.cue(cue) {
            let how = self.how(c.near, c.far, at, c.gain * much);
            self.play(c, when, how, dice);
        }
    }

    /// The same for something in the street.
    pub fn outside(&mut self, cue: &str, when: f64, at: [f32; 3], much: f32, dice: &mut Dice) {
        if let Some(c) = self.sounds.cue(cue) {
            let mut how = self.walls(self.how(c.near, c.far, at, c.gain * much));
            if how.gain > FAINT {
                how = shaded(how, self.behind.shade(self.who.at, at));
            }
            self.play(c, when, how, dice);
        }
    }

    fn play(&mut self, c: &'a atlas::Cue, when: f64, how: How, dice: &mut Dice) {
        let sound = dice.pick(&c.sounds);
        self.play_that(sound, when, how, dice);
    }

    fn play_that(&mut self, sound: &'a str, when: f64, how: How, dice: &mut Dice) {
        let takes = self.sounds.sound(sound).map_or(0, |s| s.takes.len());
        if takes == 0 || how.gain <= FAINT {
            return;
        }
        self.heard.push(Heard::Once {
            sound,
            take: ((dice.roll() * takes as f32) as usize).min(takes - 1),
            after: (when - self.now.seconds).max(0.0) as f32,
            rate: dice.between(0.94, 1.06),
            how,
        });
    }

    /// The numbers of the slots of time, each so many seconds long, that begin within what is told now.
    pub fn slots(&self, long: f64) -> std::ops::RangeInclusive<i64> {
        let first = (self.from / long).floor() as i64 + 1;
        first..=(self.to / long).floor() as i64
    }
}

/// What a building leaves of a sound behind it, by how much it covers.
fn shaded(how: How, shade: f32) -> How {
    let left = 1.0 - 0.7 * shade;
    How {
        gain: how.gain * left,
        under: how.under * left.powf(2.2),
        ..how
    }
}

impl Ears {
    /// What somebody hears now, and until [`AHEAD`]. `ground` says what kind of ground is at a spot around them, also out
    /// on the land, and `fires` where a fire burns there.
    pub fn listen<'a>(
        &mut self,
        sounds: &'a Sounds,
        town: &'a Town,
        who: &'a Listener,
        now: &'a Moment<'a>,
        ground: impl Fn(V2) -> Kind,
        fires: &[V2],
    ) -> Vec<Heard<'a>> {
        // Nothing is told twice, and after a pause nothing is made up for.
        let from = self.until.max(now.seconds);
        let to = now.seconds + AHEAD;
        if self.until > to + 1.0 {
            // Another visit has begun.
            *self = Ears::default();
            return self.listen(sounds, town, who, now, ground, fires);
        }
        self.until = to.max(self.until);
        let through = match (who.room, who.street) {
            (None, _) => 1.0,
            (Some(_), Some(_)) => 0.6,
            (Some(_), None) => 0.16,
        };
        let mut l = Listening {
            sounds,
            town,
            who,
            now,
            from,
            to,
            through,
            family: Dice::new(&format!("{}/heard", town.id)),
            heard: vec![],
            behind: std::mem::take(&mut self.behind),
        };
        l.behind.look(town, [who.at[0], who.at[2]]);
        self.feet(&mut l, &ground);
        self.wings(&mut l);
        self.ride(&mut l, &ground);
        self.doors(&mut l);
        self.places.sound(&mut l, fires);
        l.moving(&ground);
        if !who.under {
            let [x, _, z] = who.at;
            let about = Around::look([x, z], &ground);
            weather(&mut l, &about);
            wild(&mut l, &about);
        }
        self.behind = l.behind;
        l.heard
    }

    /// Their own steps.
    fn feet(&mut self, l: &mut Listening<'_>, ground: &impl Fn(V2) -> Kind) {
        /// Nobody puts their feet down faster than this, in seconds.
        const FASTEST: f64 = 0.19;
        let Some((steps, rate)) = l.who.steps.filter(|s| s.1 > 0.4) else {
            return;
        };
        let [x, y, z] = l.who.at;
        let on = match l.who.room {
            Some(n) => floor(l.town, n),
            None if l.now.snow > 0.4 => "snow",
            None => tread(ground([x, z])),
        };
        // The view is lowest half way through a step: that is when the foot comes down.
        let at = |t: f64| steps + rate * (t - l.now.seconds) + 0.5;
        let last = at(l.to).floor();
        if last <= at(l.from).floor() {
            return;
        }
        let when = l.now.seconds + (last - 0.5 - steps) / rate;
        if when - self.trod < FASTEST && self.trod <= when {
            return;
        }
        self.trod = when;
        let mut dice = l.family.numbered([last as i64, 1, 0]);
        // One hears that one runs.
        let much = 0.8 + 0.2 * (rate as f32 / 3.0).min(1.0);
        // One foot is a little left and the other a little right.
        let foot = if last.rem_euclid(2.0) < 1.0 {
            0.35
        } else {
            -0.35
        };
        let (s, c) = l.who.yaw.sin_cos();
        let spot = [x + c * foot, y - 1.6, z + s * foot];
        l.once(&format!("step/{on}"), when, spot, much, &mut dice);
    }

    /// The wings of what they ride, and the air that goes by.
    fn wings(&mut self, l: &mut Listening<'_>) {
        l.all_around("rush", (l.who.flies / 30.0).powf(1.3), false);
        let Some((beats, effort)) = l.who.beats else {
            return;
        };
        let new = beats.floor() != self.beats.floor();
        self.beats = beats;
        if new && effort > 0.05 {
            let mut dice = l.family.numbered([beats as i64, 2, 0]);
            let under = [l.who.at[0], l.who.at[1] - 1.5, l.who.at[2]];
            let much = 0.35 + 0.65 * effort;
            l.once("big-winga/flap", l.now.seconds, under, much, &mut dice);
        }
    }

    /// Doors that open and shut near them.
    fn doors(&mut self, l: &mut Listening<'_>) {
        const FAR: f32 = 30.0;
        let [x, y, z] = l.who.at;
        let mut near = HashMap::new();
        for (n, door) in l.town.doors.iter().enumerate() {
            let side = usize::from(Some(door.room) == l.who.room);
            let at = door.sides[side].at;
            if (at[0] - x).hypot(at[1] - z) > FAR {
                continue;
            }
            let open = door.opens();
            near.insert(n, open);
            if self.doors.get(&n).is_some_and(|was| *was != open) {
                let cue = if open { "door/open" } else { "door/shut" };
                let mut dice = l.family.numbered([n as i64, l.now.seconds as i64, 3]);
                l.once(cue, l.now.seconds, [at[0], y - 0.5, at[1]], 1.0, &mut dice);
            }
        }
        self.doors = near;
    }
}

/// What the floor of a room sounds like: boards in a house, stone in a castle or a hall of Forway's.
fn floor(town: &Town, room: usize) -> &'static str {
    let room = &town.rooms[room];
    let told = room.inner.faces.iter();
    let told = told
        .filter(|f| matches!(f.part, town::Part::Floor))
        .map(|f| f.coat.made)
        .next();
    match told {
        Some(town::Made::Planks) => "wood",
        Some(_) => "stone",
        None => {
            let stone = room.things.iter().any(|t| {
                use town::{Finish, Stand};
                matches!(
                    t.stand,
                    Stand::Slab {
                        finish: Finish::Black | Finish::Brick,
                        ..
                    }
                )
            });
            if stone { "stone" } else { "wood" }
        }
    }
}

/// The rain, the thunder and the wind, and the water around.
fn weather(l: &mut Listening<'_>, about: &Around) {
    let now = *l.now;
    l.all_around(
        "rain",
        now.rain.max(0.0).sqrt() * f32::from(now.rain > 0.02),
        true,
    );
    // The higher, the more wind.
    let high = (l.who.at[1] / 60.0).clamp(0.0, 0.4);
    l.all_around("wind", now.wind / 9.0 + high, true);
    if let Some(shore) = about.shore {
        let cue = if shore.open { "sea" } else { "river" };
        // How far away it is, and from where it comes, are two things: a sea is on both sides of whoever stands at it.
        let long = shore.to[0].hypot(shore.to[1]).max(0.01);
        let on = shore.far.max(0.5) / long;
        let wide = (long / shore.far.max(0.5)).min(1.0);
        let [x, y, z] = l.who.at;
        let at = [x + shore.to[0] * on, y.min(1.7), z + shore.to[1] * on];
        let much = if now.snow > 0.6 { 0.6 } else { 1.0 };
        let before = l.heard.len();
        l.on(cue, 0, at, much, true);
        for h in &mut l.heard[before..] {
            if let Heard::On { how, .. } = h {
                how.side *= wide;
            }
        }
    }
    // A storm has thunder. The Atlas's rain of 1 is one, and less is only rain.
    for n in l.slots(11.0) {
        let mut dice = l.family.numbered([n, 0, 4]);
        if now.rain > 0.8 && dice.chance(0.6) {
            let Some(c) = l.sounds.cue("thunder") else {
                return;
            };
            let far = dice.roll();
            let how = l.walls(How {
                gain: c.gain * (1.0 - 0.75 * far),
                side: dice.between(-0.6, 0.6),
                under: ALL * (1.0 - 0.9 * far),
            });
            l.play(c, l.now.seconds, how, &mut dice);
        }
    }
}

/// How much an hour is within others, with half an hour to come and to go.
fn within([from, to]: [f32; 2], hour: f32) -> f32 {
    ((hour - from) * 2.0).min((to - hour) * 2.0).clamp(0.0, 1.0)
}

/// Those whom nobody sees: the birds in the trees by day, and the crickets by night.
fn wild(l: &mut Listening<'_>, about: &Around) {
    let now = *l.now;
    // Winter is mild by the sea of Sanbi: it is the snow that silences them.
    let quiet = (1.0 - 0.8 * now.rain) * (1.0 - 0.7 * now.snow);
    // There are more of them the more green there is, and none in a desert.
    let night = 1.0 - within([5.5, 20.0], now.hour);
    let green = about.homes[0] + about.homes[1] + 0.25 * about.homes[3];
    let warm = (1.0 - 2.0 * now.snow).max(0.0);
    let crickets = night * green.min(1.0) * (1.0 - now.rain) * warm;
    l.all_around("crickets", crickets, true);
    for (i, w) in l.sounds.wild.iter().enumerate() {
        let on = w.on.iter().filter_map(|on| {
            let n = GROUNDS.iter().position(|g| g == on)?;
            // A street has a tree here and there.
            Some(about.homes[n] * if n == 3 { 0.7 } else { 1.0 })
        });
        // At dawn all of them sing.
        let dawn = 1.0 + 0.8 * within([w.hours[0], 8.0], now.hour);
        let part = on.sum::<f32>() / w.every * within(w.hours, now.hour) * quiet * dawn;
        for n in l.slots(1.0) {
            let mut dice = l.family.numbered([n, i as i64, 5]);
            if !dice.chance(part) {
                continue;
            }
            let (s, c) = (dice.roll() * std::f32::consts::TAU).sin_cos();
            let (far, high) = (dice.between(12.0, 60.0), dice.between(4.0, 9.0));
            let [x, _, z] = l.who.at;
            let at = [x + c * far, high, z + s * far];
            let when = n as f64 + f64::from(dice.roll()) * 0.9;
            // The same bird calls again.
            for k in 0..1 + (dice.roll() * 2.5) as i64 {
                let again = when + k as f64 * f64::from(dice.between(1.5, 2.2));
                // Nobody sees where it sits, so nothing is between.
                if let Some(c) = l.sounds.cue(&w.cue) {
                    let how = l.walls(l.how(c.near, c.far, at, c.gain));
                    l.play(c, again, how, &mut dice);
                }
            }
        }
    }
}
