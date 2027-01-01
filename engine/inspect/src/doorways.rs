//! The icons before the doors, in every town: is each of them right?

use crate::check;
use crate::files::Files;
use look::{Camera, Doorway, doorways, textures};
use std::path::Path;
use town::{Stand, Town, V2, Way};

fn files() -> Files {
    Files::open(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../atlas")).unwrap()
}

/// What somebody sees who stands so far before a spot and looks at it.
fn before(town: &Town, at: V2, into: V2, back: f32, textures: &[u8]) -> Vec<Doorway> {
    let p = [0, 1].map(|i| at[i] - into[i] * back);
    let eye = town.sees_from(p.map(f64::from)).map(|v| v as f32);
    let camera = Camera {
        eye: [eye[0], town.height(p) + town.rise(p) + 1.65, eye[1]],
        yaw: into[0].atan2(-into[1]),
        pitch: 0.0,
        shape: 1.6,
        far: 420.0,
        quality: look::Quality::USUAL,
    };
    doorways(town, &camera, textures)
}

/// The one right ahead.
fn ahead(all: &[Doorway]) -> Option<&Doorway> {
    all.iter().find(|d| d.at[0].abs() < 0.12)
}

#[test]
fn one_can_go_in_wherever_the_icon_says_so() {
    let textures = textures();
    let counts = check::every(&files(), |id, raised| {
        let mut town = raised.town.unwrap();
        let mut count = 0;
        for d in town.doors.clone() {
            // From the street, and from the other side.
            let out = d.into.map(|v| -v);
            for (side, into) in [(0, d.into), (1, out)] {
                let seen = before(&town, d.sides[side].at, into, 1.5, &textures);
                let icon = ahead(&seen).map(|i| i.goes);
                assert_eq!(
                    icon,
                    Some(true),
                    "{id}: {} {:?}, side {side}",
                    d.name,
                    d.way
                );
                count += 1;
            }
        }
        // By these one goes in by walking on. The mountain's holes and the zip line's tower have no door.
        for w in &town.passages {
            let doors = [
                "into",
                "out",
                "outside",
                "elevator",
                "terrace",
                "terrace-in",
                "lookout",
            ];
            let bare = id == "sundeath" && w.kind == "into" || id == "flatland" || id == "sanbi";
            if doors.contains(&w.kind) && !bare {
                let seen = before(&town, w.at, w.way, 1.0, &textures);
                assert_eq!(ahead(&seen).map(|i| i.goes), Some(true), "{id}: {w:?}");
                count += 1;
            }
        }
        // Whoever sees through an open door needs no icon.
        town.open_all();
        for d in town.doors.iter().filter(|d| d.way == Way::House) {
            let seen = before(&town, d.sides[0].at, d.into, 1.5, &textures);
            assert!(
                !seen.iter().any(|i| i.goes && i.far < 1.7),
                "{id}: {}",
                d.name
            );
        }
        count
    });
    let sum: usize = counts.unwrap().values().sum();
    assert!(sum > 400, "{sum}");
}

#[test]
fn only_a_blocked_home_and_a_shut_door_of_a_tower_have_an_x() {
    let textures = textures();
    let town = files().raise("sanbi").unwrap();
    let mut homes = [0, 0];
    for t in &town.things {
        let Stand::Building(b) = t.stand else {
            continue;
        };
        if town.rooms.iter().any(|r| r.house() == t) {
            continue;
        }
        // The door is in the middle of one of its sides, or half a bay beside it.
        let (s, c) = t.turn.sin_cos();
        let (u, v, half) = [
            (0.0, -1.0, t.d),
            (1.0, 0.0, t.w),
            (0.0, 1.0, t.d),
            (-1.0, 0.0, t.w),
        ][usize::from(b.door)];
        let out = [u * c - v * s, u * s + v * c];
        let at = [t.x + out[0] * half / 2.0, t.z + out[1] * half / 2.0];
        let seen = before(&town, at, out.map(|v| -v), 3.5, &textures);
        let own = seen.iter().filter(|d| d.far < 4.2 && d.at[0].abs() < 0.6);
        let opens = town.home_at(t);
        for d in own {
            assert_eq!(d.goes, opens, "the house at {}, {}", t.x, t.z);
            homes[usize::from(d.goes)] += 1;
        }
    }
    assert!(
        homes[1] > 1000 && homes[0] < homes[1] / 50 && homes[0] > 0,
        "{homes:?}"
    );

    // "shut": true, says the Atlas of both doors on a landing.
    let landing = town
        .rooms
        .iter()
        .find(|r| r.id.ends_with("sanbi-castle-south-2"));
    let landing = landing.unwrap();
    let doors = landing.things.iter().filter(|t| match t.stand {
        Stand::Fitting { model, .. } => town.models[usize::from(model)].kind == "door",
        _ => false,
    });
    let mut shut = 0;
    for t in doors {
        let into = [t.turn.sin(), -t.turn.cos()];
        let icon = [1.0, -1.0].map(|hand| {
            let seen = before(&town, [t.x, t.z], into.map(|v| v * hand), 1.0, &textures);
            ahead(&seen).map(|i| i.goes)
        });
        assert!(
            icon.contains(&Some(false)) && !icon.contains(&Some(true)),
            "{icon:?}"
        );
        shut += 1;
    }
    assert_eq!(shut, 2);
}
