//! What has to hold for the land so far away that it comes in wide tiles.

use crate::files::Files;
use land::{Around, CORNERS, Distance, GROUND, Land, PIECE, PIECES_TO, parts};
use look::{Beyond, Camera};
use std::collections::HashMap;
use std::path::Path;
use std::sync::OnceLock;

const FAR: f64 = 10_080.0;

fn world() -> &'static (Files, Land) {
    static WORLD: OnceLock<(Files, Land)> = OnceLock::new();
    WORLD.get_or_init(|| {
        let files = Files::open(Path::new("../../atlas")).expect("the copy of the Atlas");
        let land = files.land().expect("the land");
        (files, land)
    })
}

/// All that somebody sees from a spot who waits long enough.
fn all(at: [f64; 2], far: f64) -> Distance {
    let (files, land) = world();
    let mut distance = Distance::default();
    while distance.keep(land, files.scenery(), at, far) {}
    distance
}

#[test]
fn a_piece_in_strips_is_the_same_as_at_once() {
    let (files, land) = world();
    let at = land.seat("forway").unwrap().at.map(|v| v + 900.0);
    let (mut slow, mut quick) = (Around::default(), Around::default());
    let mut strips = 0;
    while slow.go_on(land, files.scenery(), at, 500.0) {
        strips += 1;
    }
    quick.keep(land, files.scenery(), at, 500.0, usize::MAX);
    assert_eq!(slow.len(), quick.len());
    assert!(strips > slow.len() * 10, "{strips} strips");
    for piece in quick.pieces() {
        assert_eq!(slow.piece(piece.key), Some(piece));
    }
}

#[test]
fn far_land_reaches_all_around_and_is_as_high_as_what_is_near() {
    let (files, land) = world();
    let at = land.seat("old-fuhrair").unwrap().at;
    let distance = all(at, FAR);
    let many = distance.tiles().count();
    assert!((60..260).contains(&many), "{many} tiles");
    // In every direction there is one.
    for n in 0..64 {
        let (s, c) = (f64::from(n) / 64.0 * std::f64::consts::TAU).sin_cos();
        for off in [2600.0, 4800.0, 9900.0] {
            let there = [at[0] + s * off, at[1] + c * off];
            let holds = distance.tiles().any(|t| {
                let long = f64::from(t.wide) * PIECE;
                let from = t.corner();
                [0, 1]
                    .iter()
                    .all(|i| (from[*i]..from[*i] + long).contains(&there[*i]))
            });
            assert!(holds, "nothing {off} m away to {n}");
        }
    }
    // Roads and rivers aside, its corners are as high as the land there is for somebody who walks.
    let (mut same, mut of) = (0, 0);
    for t in distance.tiles() {
        assert_eq!(t.heights.len(), (CORNERS + 1).pow(2));
        assert_eq!(t.kinds.len(), GROUND * GROUND);
        let step = f64::from(t.wide) * PIECE / CORNERS as f64;
        for n in (0..t.heights.len()).step_by(97) {
            let (i, j) = (n % (CORNERS + 1), n / (CORNERS + 1));
            let there = [
                t.corner()[0] + i as f64 * step,
                t.corner()[1] + j as f64 * step,
            ];
            let high = land.height(files.scenery(), there);
            same += usize::from((high - f64::from(t.heights[n])).abs() < 0.5);
            of += 1;
        }
    }
    assert!(same * 100 > of * 85, "{same} of {of}");
}

#[test]
fn far_land_follows_whoever_goes_on_and_nobody_else_needs_it() {
    let (files, land) = world();
    let sanbi = land.seat("sanbi").unwrap().at;
    assert_eq!(all(sanbi, PIECES_TO).tiles().count(), 0);
    let there = [sanbi[0] + 6000.0, sanbi[1] - 3000.0];
    let mut moved = all(sanbi, FAR);
    while moved.keep(land, files.scenery(), there, FAR) {}
    let fresh = all(there, FAR);
    for t in fresh.tiles() {
        assert_eq!(moved.tile((t.wide, t.key)), Some(t));
    }
    assert!(
        moved.tiles().count() < fresh.tiles().count() * 2,
        "and forgets what is behind"
    );
    assert!(!moved.keep(land, files.scenery(), there, 1890.0));
    assert_eq!(moved.tiles().count(), 0);
}

#[test]
fn a_tile_leaves_out_every_piece_in_sight() {
    let (files, land) = world();
    let seat = land.seat("sanbi").unwrap();
    let eye = [10.0, 40.0, 20.0];
    let there = seat.there([10.0, 20.0]);
    let mut around = Around::default();
    around.keep(land, files.scenery(), there, PIECES_TO, usize::MAX);
    let distance = all(there, FAR);
    let mut beyond = Beyond::new(land, &around, seat, None);
    let vista = beyond.land.as_mut().unwrap();
    vista.distance = Some(&distance);
    for yaw in [0.0, 2.0, 4.0] {
        let camera = Camera {
            eye,
            yaw,
            pitch: 0.0,
            shape: 1.8,
            far: FAR as f32,
        };
        let pieces: Vec<_> = vista.in_sight(&camera).iter().map(|p| p.key).collect();
        for p in &pieces {
            assert!(
                vista.has_its_place(*p, &camera),
                "{p:?} is painted, so a tile has to leave it out"
            );
        }
        let tiles = vista.afar(&camera);
        assert!(tiles.len() > 20, "{} tiles in sight", tiles.len());
    }
}

#[test]
fn the_parts_of_a_tile_lie_in_it_row_by_row() {
    for wide in [4, 16] {
        let all: HashMap<u32, _> = parts((wide, (-1, 3))).collect();
        assert_eq!(all.len(), 16);
        assert_eq!(all[&0], (wide / 4, (-4, 12)));
        assert_eq!(all[&3], (wide / 4, (-1, 12)));
        assert_eq!(all[&12], (wide / 4, (-4, 15)));
    }
}
