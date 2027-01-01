//! Somebody walks up the staircase of Sanbi Castle, step by step, as a visitor does.

use crate::files::Files;
use std::path::Path;
use town::Town;
use walk::{Intent, Spot, Walker};

/// Walks to one spot after the other, on this floor or the next one.
fn walk(town: &Town, w: &mut Walker, way: &[(&str, [f64; 2])]) -> Result<(), String> {
    for (view, at) in way {
        let pin = |at: [f64; 2]| town::Pin {
            view: (*view).into(),
            room: None,
            at,
        };
        let to = town.unpin(&pin(*at)).ok_or("no such spot")?.map(f64::from);
        let mut left = 4000;
        loop {
            // Coming up, the next floor lies somewhere else.
            let here = town.pin(w.at).ok_or("it is nowhere")?;
            let gone = here.view == *view && gap(w.at, to) < 0.25;
            if gone {
                break;
            }
            let goal = if here.view == *view {
                to
            } else {
                let there = town::Pin {
                    view: here.view.clone(),
                    ..pin(*at)
                };
                town.unpin(&there).ok_or("no such spot")?.map(f64::from)
            };
            w.yaw = (goal[0] - w.at[0]).atan2(w.at[1] - goal[1]);
            let ahead = Intent {
                ahead: 1.0,
                ..Intent::default()
            };
            w.go(town, &ahead, walk::STEP);
            left -= 1;
            if left == 0 {
                let (at, up) = (here.at, w.up);
                return Err(format!("stuck at {at:?}, {up} m up, on the way to {way:?}"));
            }
        }
    }
    Ok(())
}

fn gap(a: Spot, b: Spot) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn sanbi() -> Town {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../atlas");
    let files = Files::open(&folder).unwrap();
    let mut town = files.raise("sanbi").unwrap();
    town.open_all();
    town
}

fn begin(town: &Town, view: &str, at: [f64; 2]) -> Walker {
    let pin = town::Pin {
        view: view.into(),
        room: None,
        at,
    };
    Walker::new(town.unpin(&pin).unwrap().map(f64::from), 0.0)
}

const LOW: &str = "sanbi-castle-1";
const HIGH: &str = "sanbi-castle-2";

#[test]
fn one_walks_up_the_castle_s_stairs_and_down_again() {
    let town = sanbi();
    let mut w = begin(&town, LOW, [368.0, 130.0]);
    let up = [
        (LOW, [368.0, 160.0]),
        (LOW, [368.0, 247.0]),
        (LOW, [272.0, 247.0]),
    ];
    walk(&town, &mut w, &up).unwrap();
    assert!(
        (w.up - 2.67).abs() < 0.05,
        "on the second landing: {}",
        w.up
    );
    assert!(w.eyes(&town, false)[1] > 4.0);
    walk(
        &town,
        &mut w,
        &[(HIGH, [272.0, 140.0]), (HIGH, [235.0, 140.0])],
    )
    .unwrap();
    assert_eq!(w.up, 0.0, "on the next floor");
    let eyes = w.eyes(&town, false)[1];
    assert!((eyes - 1.7).abs() < 0.05, "{eyes}");
    // And from there into the room beside it, through its door.
    walk(
        &town,
        &mut w,
        &[(HIGH, [235.0, 198.0]), (HIGH, [200.0, 198.0])],
    )
    .unwrap();
    let back = [
        (HIGH, [235.0, 198.0]),
        (HIGH, [235.0, 145.0]),
        (HIGH, [272.0, 145.0]),
        (LOW, [272.0, 247.0]),
        (LOW, [368.0, 247.0]),
        (LOW, [368.0, 130.0]),
    ];
    walk(&town, &mut w, &back).unwrap();
    assert_eq!(w.up, 0.0);
}

#[test]
fn nobody_falls_from_the_stairs_or_walks_through_them() {
    let town = sanbi();
    // From a landing over the railing, from beside the steps into them, and over the railing of the gallery.
    let mut w = begin(&town, LOW, [368.0, 130.0]);
    walk(&town, &mut w, &[(LOW, [368.0, 247.0])]).unwrap();
    let mut on_the_landing = w;
    assert!(walk(&town, &mut on_the_landing, &[(LOW, [400.0, 247.0])]).is_err());
    assert!(on_the_landing.up > 1.2, "{}", on_the_landing.up);
    let mut beside = begin(&town, LOW, [400.0, 200.0]);
    assert!(walk(&town, &mut beside, &[(LOW, [368.0, 200.0])]).is_err());
    assert_eq!(beside.up, 0.0);
    let mut above = begin(&town, HIGH, [320.0, 130.0]);
    assert!(walk(&town, &mut above, &[(LOW, [320.0, 200.0])]).is_err());
    assert_eq!(town.pin(above.at).unwrap().view, HIGH);
    // Under the upper steps there is room to walk.
    let mut under = begin(&town, LOW, [245.0, 200.0]);
    walk(&town, &mut under, &[(LOW, [320.0, 200.0])]).unwrap();
    assert_eq!(under.up, 0.0);
}

#[test]
fn whoever_comes_back_to_a_step_stands_on_it() {
    let town = sanbi();
    let mut w = begin(&town, LOW, [368.0, 210.0]);
    let up = town.feet(w.at.map(|v| v as f32));
    assert!((up - 0.93).abs() < 0.1, "{up}");
    w = w.on(up.into());
    walk(&town, &mut w, &[(LOW, [368.0, 130.0])]).unwrap();
    assert_eq!(w.up, 0.0);
}

#[test]
fn whoever_asks_for_the_upper_floor_stands_at_the_head_of_the_stairs() {
    let town = sanbi();
    let (at, yaw) = town.enter("sanbi-sanbi-castle/sanbi-castle-2").unwrap();
    let pin = town.pin(at.map(f64::from)).unwrap();
    assert_eq!(pin.view, HIGH);
    assert!(
        pin.at[1] < 157.7 && (pin.at[0] - 272.0).abs() < 8.0,
        "{pin:?}"
    );
    assert!(
        yaw.abs() < 0.1,
        "and looks away from them, to the north: {yaw}"
    );
}

/// The floors of a tower, from the ground up.
const TOWERS: [[&str; 4]; 3] = [
    [
        "sanbi-castle-southwest",
        "sanbi-castle-southwest-2",
        "sanbi-castle-southwest-3",
        "sanbi-castle-southwest-4",
    ],
    [
        "sanbi-castle-south",
        "sanbi-castle-south-2",
        "sanbi-castle-south-3",
        "sanbi-castle-south-4",
    ],
    [
        "sanbi-castle-southeast",
        "sanbi-castle-southeast-2",
        "sanbi-castle-southeast-3",
        "sanbi-castle-southeast-4",
    ],
];

/// On the middle of the winding stairs, this many degrees from the east to the north around the tower.
fn on_the_way(degrees: f64) -> [f64; 2] {
    let (s, c) = degrees.to_radians().sin_cos();
    [320.0 + 147.0 * c, 204.0 - 147.0 * s]
}

#[test]
fn one_walks_up_the_winding_stairs_of_every_tower_and_down_again() {
    let town = sanbi();
    for floors in TOWERS {
        let mut w = begin(&town, floors[0], [430.0, 264.0]);
        let mut up: Vec<(&str, [f64; 2])> = vec![(floors[0], [456.0, 246.0])];
        for n in 0..3 {
            // The first step is in the east on the ground, and in the northeast on the floors over it.
            let first = if n == 0 { -8 } else { 32 };
            if n > 0 {
                up.extend([[300.0, 110.0], [400.0, 150.0], [450.0, 152.0]].map(|p| (floors[n], p)));
            }
            up.extend((first / 8..12).map(|k| (floors[n], on_the_way(f64::from(k * 8)))));
            up.push((floors[n + 1], [287.0, 61.0]));
        }
        walk(&town, &mut w, &up).unwrap();
        assert_eq!(w.up, 0.0, "{} at the top", floors[3]);
        up.reverse();
        up.push((floors[0], [430.0, 264.0]));
        walk(&town, &mut w, &up).unwrap();
        assert_eq!(w.up, 0.0, "{} on the ground", floors[0]);
        assert_eq!(town.pin(w.at).unwrap().view, floors[0]);
    }
}

#[test]
fn one_climbs_out_to_the_walk_around_a_tower_only_beside_its_window() {
    let town = sanbi();
    for floors in TOWERS {
        let spot = |at| {
            let pin = town::Pin {
                view: floors[3].into(),
                room: None,
                at,
            };
            town.unpin(&pin).unwrap()
        };
        let way = town.through(spot([283.0, 54.0])).unwrap();
        assert_eq!(way.kind, "lookout");
        assert!(town.height(way.to.0) > 9.0);
        for free in [[287.0, 61.0], [300.0, 58.0], [283.0, 90.0]] {
            assert_eq!(town.through(spot(free)), None, "{free:?}");
        }
    }
}

#[test]
fn nobody_falls_down_a_tower() {
    let town = sanbi();
    for floors in TOWERS {
        for view in floors.iter().skip(1) {
            // Over the railing around the hole from the landing, and beside the foot of the next flight.
            for (from, to) in [
                ([380.0, 150.0], [425.0, 100.0]),
                ([300.0, 110.0], [340.0, 62.0]),
                ([395.0, 145.0], [424.0, 88.0]),
            ] {
                let mut w = begin(&town, view, from);
                assert!(walk(&town, &mut w, &[(view, to)]).is_err(), "{view} {to:?}");
                assert_eq!(town.pin(w.at).unwrap().view, *view, "{from:?} to {to:?}");
            }
        }
    }
}

/// "Unable to move after getting to the top of the stairs" (issue 126). Somebody goes here and there on every floor, up and
/// down, and wherever they stop they can go on.
#[test]
fn nobody_gets_stuck_in_a_tower() {
    let town = sanbi();
    let ahead = Intent {
        ahead: 1.0,
        ..Intent::default()
    };
    let mut dice = town::Dice::new("stuck");
    for view in TOWERS.iter().flat_map(|floors| &floors[1..]) {
        for turn in 0..12 {
            let mut w = begin(&town, view, [300.0, 110.0]);
            w.yaw = f64::from(turn);
            for _ in 0..60 {
                w.yaw += f64::from(dice.between(-1.0, 1.0));
                for _ in 0..(dice.between(5.0, 90.0) as u32) {
                    w.go(&town, &ahead, walk::STEP);
                }
                let gets_away = (0..12).any(|way| {
                    let mut on = w;
                    on.yaw = f64::from(way) * 30f64.to_radians();
                    for _ in 0..100 {
                        on.go(&town, &ahead, walk::STEP);
                    }
                    gap(on.at, w.at) > 0.35
                });
                let (at, up) = (town.pin(w.at).unwrap(), w.up);
                assert!(gets_away, "{view}: stuck at {at:?}, {up} m up");
            }
        }
    }
}

/// Whoever presses on against a shut door stands still before it.
#[test]
fn nobody_slips_along_a_shut_door() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../atlas");
    let town = Files::open(&folder)
        .unwrap()
        .raise("cocona-island")
        .unwrap();
    let inn = town.spots.iter().find(|s| s.kind == "inn").unwrap();
    let (at, yaw) = town.visit(&inn.id).unwrap();
    let mut w = Walker::new(at.map(f64::from), yaw.into());
    let ahead = Intent {
        ahead: 1.0,
        ..Intent::default()
    };
    let mut go = |seconds: f64| {
        for _ in 0..(seconds / walk::STEP) as u32 {
            w.go(&town, &ahead, walk::STEP);
        }
        w.at
    };
    let (there, later) = (go(8.0), go(10.0));
    assert!(gap(there, at.map(f64::from)) > 5.0, "it walks to the door");
    assert!(gap(there, later) < 0.01, "{there:?} to {later:?}");
}
