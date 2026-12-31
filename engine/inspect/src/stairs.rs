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
            let gone = here.view == *view && gap(w.at, to) < 0.12;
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
