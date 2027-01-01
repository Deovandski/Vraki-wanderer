//! What one hears in the towns of the Atlas, with the sounds of this repository.

use crate::files::Files;
use atlas::Sounds;
use hear::{Ears, Heard, Listener, Moment};
use std::collections::BTreeMap;
use std::path::Path;
use town::{Kind, Sight, Stand, Town, V2};

fn root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn files() -> Files {
    Files::open(&root().join("atlas")).unwrap()
}

fn sounds() -> Sounds {
    let text = std::fs::read_to_string(root().join("sounds/sounds.json")).unwrap();
    Sounds::read("sounds/sounds.json", &text).unwrap()
}

const NOON: Moment<'_> = Moment {
    seconds: 1000.0,
    hour: 12.0,
    watched: None,
    rain: 0.0,
    snow: 0.0,
    wind: 1.0,
};

fn standing(at: V2) -> Listener {
    Listener {
        at: [at[0], 1.7, at[1]],
        yaw: 0.0,
        steps: None,
        beats: None,
        rides: None,
        meets: None,
        flies: 0.0,
        room: None,
        street: Some(at),
        under: false,
    }
}

/// How often each sound begins, and how loud each of those that go on is at most, over some seconds.
fn listen(town: &Town, who: &Listener, from: &Moment<'_>, seconds: f64) -> BTreeMap<String, f32> {
    let ground = |p: V2| town.ground.at(p[0], p[1]);
    listen_on(town, who, from, seconds, ground, &[])
}

/// The same on another ground, and by some fires.
fn listen_on(
    town: &Town,
    who: &Listener,
    from: &Moment<'_>,
    seconds: f64,
    ground: impl Fn(V2) -> Kind,
    fires: &[V2],
) -> BTreeMap<String, f32> {
    let sounds = sounds();
    let (mut ears, mut all) = (Ears::default(), BTreeMap::new());
    let every = 0.1;
    for n in 0..(seconds / every) as usize {
        let gone = n as f64 * every;
        let now = Moment {
            seconds: from.seconds + gone,
            ..*from
        };
        let mut who = *who;
        who.steps = who.steps.map(|(s, rate)| (s + rate * gone, rate));
        who.beats = who.beats.map(|(b, effort)| (b + gone * 1.3, effort));
        for heard in ears.listen(&sounds, town, &who, &now, &ground, fires) {
            let how = match &heard {
                Heard::On { cue, how, .. } => {
                    let most: &mut f32 = all.entry((*cue).to_string()).or_default();
                    *most = most.max(how.gain);
                    how
                }
                Heard::Once {
                    sound,
                    how,
                    take,
                    after,
                    ..
                } => {
                    *all.entry((*sound).to_string()).or_default() += 1.0;
                    let takes = &sounds.sound(sound).unwrap().takes;
                    assert!(*take < takes.len() && *after >= 0.0);
                    how
                }
            };
            assert!((0.0..=1.0).contains(&how.gain), "{heard:?}");
            assert!((-1.0..=1.0).contains(&how.side), "{heard:?}");
            assert!((20.0..=20_000.0).contains(&how.under), "{heard:?}");
        }
    }
    all
}

/// So far from the town that nobody of it is in hearing.
const NOWHERE: V2 = [90_000.0, 0.0];

#[test]
fn one_hears_the_fountain_of_sanbi() {
    let town = files().raise("sanbi").unwrap();
    let heard = listen(&town, &standing(town.start.0), &NOON, 20.0);
    assert!(heard["fountain"] > 0.05, "{heard:?}");
    assert!(!heard.contains_key("crickets") && !heard.contains_key("rain"));
}

#[test]
fn every_step_of_ones_own_is_heard_once() {
    let town = files().raise("cocona-island").unwrap();
    let mut who = standing(NOWHERE);
    who.steps = Some((0.0, 2.0));
    let heard = listen_on(&town, &who, &NOON, 20.0, |_| Kind::Cobble, &[]);
    let steps = heard["step-stone"];
    assert!((39.0..=41.0).contains(&steps), "{steps} steps");
    who.steps = Some((0.0, 0.0));
    let still = listen_on(&town, &who, &NOON, 5.0, |_| Kind::Cobble, &[]);
    assert!(!still.contains_key("step-stone"));
}

#[test]
fn a_street_of_sanbi_has_eguas_and_wingas_by_day_and_crickets_by_night() {
    let town = files().raise("sanbi").unwrap();
    // Wherever a wagon is at that moment.
    let beasts = town.animals(town.start.0, 400.0, NOON.seconds, NOON.hour);
    let egua = beasts.iter().find(|b| b.animal == town::Animal::Egua);
    let who = standing(egua.expect("a wagon").at);
    let day = listen(&town, &who, &NOON, 60.0);
    println!("{day:?}");
    assert!(day["wagon"] > 0.1);
    let hooves = day.get("hoof-stone").unwrap_or(&0.0) + day.get("hoof-earth").unwrap_or(&0.0);
    assert!(hooves > 20.0, "{hooves} hooves");
    let birds = ["winga-quil", "bem-te-vi", "bird-song", "bird-chirp"];
    let calls: f32 = birds.iter().filter_map(|b| day.get(*b)).sum();
    assert!((3.0..25.0).contains(&calls), "{calls} calls in a minute");

    let night = Moment { hour: 1.0, ..NOON };
    let night = listen(&town, &who, &night, 60.0);
    println!("{night:?}");
    assert!(!night.contains_key("bem-te-vi") && !night.contains_key("bird-song"));
}

#[test]
fn walls_keep_the_street_out() {
    let town = files().raise("sanbi").unwrap();
    let storm = Moment {
        rain: 1.0,
        wind: 8.0,
        ..NOON
    };
    let door = town.doors.iter().find(|d| d.way == town::Way::House);
    let door = door.expect("a house with a door");
    let outside = listen(&town, &standing(door.sides[0].at), &storm, 40.0);
    assert!(
        outside["rain"] > 0.4 && outside["thunder"] >= 1.0,
        "{outside:?}"
    );
    let within = Listener {
        room: Some(door.room),
        street: None,
        ..standing(door.sides[1].at)
    };
    let inside = listen(&town, &within, &storm, 40.0);
    assert!(inside["rain"] < outside["rain"] * 0.3, "{inside:?}");
    assert!(!inside.contains_key("wagon") && !inside.contains_key("winga-quil"));
}

#[test]
fn a_door_is_heard_once_when_it_opens_and_once_when_it_shuts() {
    let mut town = files().raise("sanbi").unwrap();
    let sounds = sounds();
    let n = town.doors.iter().position(|d| d.way == town::Way::House);
    let n = n.unwrap();
    let at = town.doors[n].sides[0].stand.0;
    let who = standing(at);
    let (mut ears, mut doors) = (Ears::default(), vec![]);
    for step in 0..40 {
        if step == 10 || step == 30 {
            town.use_door(n, at);
        }
        let now = Moment {
            seconds: 50.0 + f64::from(step) * 0.1,
            ..NOON
        };
        let ground = |p: V2| town.ground.at(p[0], p[1]);
        for heard in ears.listen(&sounds, &town, &who, &now, ground, &[]) {
            if let Heard::Once { sound, .. } = heard
                && sound.starts_with("door-")
            {
                doors.push((step, sound.to_string()));
            }
        }
    }
    assert_eq!(doors, [(10, "door-open".into()), (30, "door-shut".into())]);
}

/// Nothing in the file is there for nothing, and whatever the engine asks for is in it.
#[test]
fn every_sound_is_heard_somewhere() {
    let files = files();
    let mut all: BTreeMap<String, f32> = BTreeMap::new();
    let mut add = |more: BTreeMap<String, f32>| all.extend(more);
    let hours = [(7.0, 0.0), (15.0, 1.0), (23.0, 0.0)];
    let sanbi = files.raise("sanbi").unwrap();
    for (hour, rain) in hours {
        let now = Moment { hour, rain, ..NOON };
        let shops = sanbi.things.iter();
        for t in shops.filter(|t| matches!(t.stand, Stand::Shop(_))) {
            add(listen(&sanbi, &standing([t.x, t.z]), &now, 12.0));
        }
        let beasts = sanbi.animals(sanbi.start.0, 500.0, now.seconds, hour);
        for b in beasts.iter().take(20) {
            let mut who = standing(b.at);
            who.at[1] = 8.0;
            add(listen(&sanbi, &who, &now, 8.0));
        }
        // On every kind of ground, by the sea or a river, and in the air.
        for kind in Kind::ALL {
            let mut who = standing(NOWHERE);
            (who.steps, who.beats, who.flies) = (Some((0.0, 2.0)), Some((0.0, 1.0)), 20.0);
            let wide = if kind.wet() { 9.0 } else { 900.0 };
            let ground = |[x, _]: V2| {
                let off = x - NOWHERE[0];
                let wet = off > 30.0 && off < 30.0 + wide;
                if wet { Kind::Water } else { kind }
            };
            let fire = [NOWHERE[0] + 1.0, 1.0];
            add(listen_on(&sanbi, &who, &now, 5.0, ground, &[fire]));
        }
    }
    // Whoever works with a hammer rests now and then, so it takes a while to hear them.
    for t in &sanbi.things {
        let Stand::Shop(n) = t.stand else { continue };
        let kind = sanbi.fronts[usize::from(n)].0.as_str();
        if ["blacksmith", "wood-and-stone"].contains(&kind) {
            add(listen(&sanbi, &standing([t.x, t.z]), &NOON, 60.0));
        }
    }
    // Wingas and birds take turns, so it takes a while to hear every one of them.
    add(listen(&sanbi, &standing(sanbi.start.0), &NOON, 300.0));
    // Its streets are of earth.
    let tolerideme = files.raise("tolerideme").unwrap();
    let beasts = tolerideme.animals(tolerideme.start.0, 300.0, NOON.seconds, NOON.hour);
    for b in beasts.iter().take(12) {
        add(listen(&tolerideme, &standing(b.at), &NOON, 20.0));
    }
    for (id, what) in [("waterfall", "falls"), ("sweetlake", "stings")] {
        let town = files.raise(id).unwrap();
        let near =
            |t: &&town::Thing| matches!(t.stand, Stand::Nest | Stand::Sight(Sight::Falls { .. }));
        let at = town.things.iter().find(near).map(|t| [t.x, t.z]).unwrap();
        let heard = listen(&town, &standing(at), &NOON, 3.0);
        assert!(heard.contains_key(what), "{id}: {heard:?}");
        add(heard);
    }
    let sounds = sounds();
    let silent: Vec<&str> = (sounds.heard.iter())
        // The test before this one opens a door.
        .filter(|c| !c.cue.starts_with("door/") && !all.contains_key(&c.cue))
        .flat_map(|c| c.sounds.iter().map(String::as_str))
        .filter(|s| !all.contains_key(*s))
        .collect();
    assert!(silent.is_empty(), "nobody ever hears {silent:?}");
}

#[test]
fn who_rides_hears_hooves_and_wheels_on_land_and_water_in_a_boat() {
    let town = files().raise("sanbi").unwrap();
    let on = |pace: f32, afloat: bool| Listener {
        rides: Some(hear::Ride {
            at: town.start.0,
            way: [0.0, -1.0],
            pace,
            afloat,
        }),
        ..standing(town.start.0)
    };
    let count = |who: &Listener| {
        let heard = listen(&town, who, &NOON, 10.0);
        let hooves = |on: &str| heard.get(on).copied().unwrap_or(0.0);
        hooves("hoof-stone") + hooves("hoof-earth")
    };
    let still = count(&on(0.0, false));
    let slow = count(&on(3.0, false)) - still;
    let fast = count(&on(28.0, false)) - still;
    assert!((45.0..56.0).contains(&slow), "{slow} hooves in ten seconds");
    assert!(
        (100.0..115.0).contains(&fast),
        "{fast} hooves in ten seconds"
    );
    assert_eq!(count(&on(7.0, true)), still);
    // A trader who comes by sounds the same.
    let trader = Listener {
        meets: on(3.0, false).rides,
        ..standing(town.start.0)
    };
    let met = count(&trader) - still;
    assert!((45.0..56.0).contains(&met), "{met} hooves in ten seconds");
    let boat = listen(&town, &on(7.0, true), &NOON, 2.0);
    assert!(boat["river"] > 0.1, "{boat:?}");
}

/// How loud and how clear the fountain of Sanbi is, a tenth of a second at a time along a way.
fn fountain_along(town: &Town, way: impl Iterator<Item = Listener>) -> Vec<(f32, f32)> {
    let (sounds, mut ears) = (sounds(), Ears::default());
    let ground = |p: V2| town.ground.at(p[0], p[1]);
    let heard = way.enumerate().map(|(n, who)| {
        let now = Moment {
            seconds: NOON.seconds + n as f64 * 0.1,
            ..NOON
        };
        let heard = ears.listen(&sounds, town, &who, &now, ground, &[]);
        let fountain = heard.iter().find_map(|h| match h {
            Heard::On { cue, how, .. } if *cue == "fountain" => Some((how.gain, how.under)),
            _ => None,
        });
        fountain.unwrap_or_default()
    });
    heard.collect()
}

#[test]
fn the_castle_covers_the_fountain_behind_it() {
    let town = files().raise("sanbi").unwrap();
    let fountain = |t: &&town::Thing| match t.stand {
        Stand::Fountain => true,
        Stand::Model(n) => town.models[usize::from(n)].kind.contains("fountain"),
        _ => false,
    };
    let f = town.things.iter().find(fountain).unwrap();
    let from = |x: f32, z: f32| standing([f.x + x, f.z + z]);
    let once = |who: Listener| fountain_along(&town, std::iter::once(who))[0];
    // The castle is south of it, and the street north of it is open.
    let (open, behind) = (once(from(0.0, -37.0)), once(from(0.0, 37.0)));
    assert!(open.0 > 0.03, "{open:?}");
    assert!(behind.0 < open.0 * 0.5, "{behind:?} against {open:?}");
    assert!(behind.1 < open.1 * 0.3, "{behind:?} against {open:?}");
    // High over the roofs nothing is between.
    let high = |z: f32| Listener {
        at: [f.x, 45.0, f.z + z],
        ..from(0.0, z)
    };
    let (north, south) = (once(high(-37.0)), once(high(37.0)));
    assert!((north.0 - south.0).abs() < 0.001, "{north:?}, {south:?}");
    // Around the corner of the castle at a run, it goes down without a jump.
    let way = (0..120).map(|n| from(34.0 - 0.3 * n as f32, 37.0));
    let heard = fountain_along(&town, way);
    for (n, pair) in heard.windows(2).enumerate() {
        let jump = (pair[0].0 - pair[1].0).abs() / open.0;
        assert!(jump < 0.08, "{jump} at step {n}: {pair:?}");
    }
    assert!(heard[0].1 > 3.0 * heard[110].1, "{heard:?}");
}

/// Everybody who calls.
const CALLS: [&str; 5] = [
    "winga-quil",
    "winga-squawk",
    "bem-te-vi",
    "bird-song",
    "bird-chirp",
];

/// When every call of a bird or a Winga begins and ends, and whose it is, over ten minutes from noon on.
fn calls(town: &Town, at: V2, ground: impl Fn(V2) -> Kind) -> Vec<(f64, f64, String)> {
    let (sounds, mut ears, mut all) = (sounds(), Ears::default(), vec![]);
    let who = standing(at);
    for n in 0..6000 {
        let seconds = NOON.seconds + f64::from(n) * 0.1;
        let now = Moment { seconds, ..NOON };
        for heard in ears.listen(&sounds, town, &who, &now, &ground, &[]) {
            if let Heard::Once {
                sound,
                take,
                after,
                rate,
                ..
            } = heard
                && CALLS.contains(&sound)
            {
                let from = seconds + f64::from(after);
                let long = sounds.sound(sound).unwrap().takes[take][1] / rate;
                all.push((from, from + f64::from(long), sound.to_string()));
            }
        }
    }
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    all
}

/// "Can you reduce the number of high pitched winga calls, or people whistling?" (Deovandski, 2026-12-31). There were 55 a
/// minute by the fountain of Sanbi, and 58 to 66 in the other three.
#[test]
fn the_calls_in_a_street_are_few_and_never_two_at_once() {
    for id in ["sanbi", "tolerideme", "freeish", "forway"] {
        let town = files().raise(id).unwrap();
        let all = calls(&town, town.start.0, |p| town.ground.at(p[0], p[1]));
        let minute = all.len() as f32 / 10.0;
        println!("{id}: {minute} calls a minute");
        assert!((5.0..18.0).contains(&minute), "{id}: {minute} a minute");
        for pair in all.windows(2) {
            let other = pair[0].2 != pair[1].2;
            assert!(!other || pair[0].1 <= pair[1].0, "{id}: {pair:?}");
        }
    }
}

#[test]
fn the_woods_are_livelier_than_a_street() {
    let town = files().raise("sanbi").unwrap();
    // Wingas fly over everything, so only the birds count.
    let on = |kind: Kind| {
        let all = calls(&town, NOWHERE, |_| kind);
        all.iter().filter(|c| !c.2.starts_with("winga")).count()
    };
    let (woods, street, sand) = (on(Kind::Forest), on(Kind::Cobble), on(Kind::Desert));
    println!("in ten minutes: {woods} in the woods, {street} in a street, {sand} on sand");
    assert!(woods * 2 > street * 3 && street > 0 && sand == 0);
}

/// "That way when you hear the bem-te-vi call it's from an actual bird" (Deovandski, 2026-12-31).
#[test]
fn every_bem_te_vi_comes_from_a_benti() {
    let sounds = sounds();
    for id in ["sanbi", "tolerideme", "forway"] {
        let town = files().raise(id).unwrap();
        let ground = |p: V2| town.ground.at(p[0], p[1]);
        let at = town.start.0;
        // When it calls in an hour's ten minutes, and from which side, -1 to 1.
        let heard = |at: V2, hour: f32| {
            let (mut ears, who, mut all) = (Ears::default(), standing(at), vec![]);
            for n in 0..6000 {
                let seconds = NOON.seconds + f64::from(n) * 0.1;
                let now = Moment {
                    seconds,
                    hour,
                    ..NOON
                };
                for heard in ears.listen(&sounds, &town, &who, &now, ground, &[]) {
                    if let Heard::Once {
                        sound: "bem-te-vi",
                        after,
                        how,
                        ..
                    } = heard
                    {
                        all.push((seconds + f64::from(after), how.side));
                    }
                }
            }
            all
        };
        let day = heard(at, 12.0);
        println!("{id}: {} calls of Bentis in ten minutes", day.len());
        assert!(day.len() > 5, "{id}: {day:?}");
        for (when, side) in day {
            // It looks north, so what is east of one is on the right.
            let from_here = |b: &town::Beast| {
                let [x, z] = [b.at[0] - at[0], b.at[1] - at[1]];
                let flat = x.hypot(z).max(0.01);
                (x / flat * 0.85 * (flat / 4.0).min(1.0) - side).abs() < 0.02
            };
            let there = (0..5).any(|k| {
                let bentis = town.animals(at, 95.0, when - f64::from(k) * 0.05, 12.0);
                let mut bentis = bentis.iter().filter(|b| b.animal == town::Animal::Benti);
                bentis.any(from_here)
            });
            assert!(there, "{id}: nobody calls at {when} from {side}");
        }
        // By night they sleep, and where none lives, none calls.
        assert!(heard(at, 23.0).is_empty(), "{id}");
        assert!(heard(NOWHERE, 12.0).is_empty(), "{id}");
    }
}
