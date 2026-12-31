//! What has to hold on the land between the towns, for all of the Atlas.

use crate::files::Files;
use land::{Around, GRID, KINDS, Land, PIECE, Seat};
use std::path::Path;
use std::sync::OnceLock;
use town::Kind;
use walk::{Field, Intent, Open, Walker};

/// To measure all towns takes some seconds, so it is done once.
fn world() -> &'static (Files, Land) {
    static WORLD: OnceLock<(Files, Land)> = OnceLock::new();
    WORLD.get_or_init(|| {
        let files = Files::open(Path::new("../../atlas")).expect("the copy of the Atlas");
        let land = files.land().expect("the land");
        (files, land)
    })
}

fn open(land: &Land) -> impl Iterator<Item = &Seat> {
    land.seats().iter().filter(|s| !s.site.closed)
}

/// Spots all around the ground of a town, so many metres outside of it, in its own metres.
fn around(seat: &Seat, out: f64, every: f64) -> Vec<[f64; 2]> {
    let ([x0, z0], [x1, z1]) = (seat.site.low, seat.site.high);
    let steps = |a: f64, b: f64| (1..((b - a) / every) as usize).map(move |n| a + n as f64 * every);
    let sides = steps(x0, x1).flat_map(|x| [[x, z0 - out], [x, z1 + out]]);
    sides
        .chain(steps(z0, z1).flat_map(|z| [[x0 - out, z], [x1 + out, z]]))
        .collect()
}

fn road(k: Kind) -> bool {
    matches!(k, Kind::Street | Kind::Lane | Kind::Planks | Kind::Verge)
}

#[test]
fn no_town_lies_on_another() {
    let (_, land) = world();
    assert!(land.seats().len() > 100);
    for a in land.seats() {
        assert!(
            a.ring > 100.0,
            "{} has land around it: {}",
            a.site.id,
            a.ring
        );
        for b in land.seats().iter().filter(|b| b.site.id != a.site.id) {
            for corner in [b.site.low, b.site.high] {
                assert!(
                    a.off(b.there(corner)) > 0.0,
                    "{} on {}",
                    b.site.id,
                    a.site.id
                );
            }
        }
        let moved = [0, 1].map(|i| a.at[i] - a.site.at[i] * land::SCALE);
        assert!(moved[0].hypot(moved[1]) < 2000.0, "{} moved far", a.site.id);
    }
}

#[test]
fn a_piece_is_the_same_from_wherever_one_comes() {
    let (files, land) = world();
    let sanbi = land.seat("sanbi").unwrap();
    let at = [sanbi.at[0] + 3000.0, sanbi.at[1] - 2500.0];
    let (mut one, mut other) = (Around::default(), Around::default());
    one.keep(land, files.scenery(), at, 600.0, usize::MAX);
    for step in 0..12 {
        let from = [at[0] - 1200.0 + f64::from(step) * 100.0, at[1]];
        while other.keep(land, files.scenery(), from, 600.0, 2) > 0 {}
    }
    other.keep(land, files.scenery(), at, 600.0, usize::MAX);
    for piece in one.pieces() {
        assert_eq!(other.piece(piece.key), Some(piece));
    }
}

#[test]
fn there_is_no_step_between_two_pieces() {
    let (files, land) = world();
    // Mountains, the coast, a forest, and the land right beside a town.
    let tolerideme = land.seat("tolerideme").unwrap();
    let mid = tolerideme.there(tolerideme.site.low);
    for from in [[33_000.0, 14_000.0], [60_500.0, 27_500.0], mid] {
        let key = from.map(|v| (v / PIECE) as i32);
        let raise = |i, j| land.piece(files.scenery(), (key[0] + i, key[1] + j));
        let (here, east, south) = (raise(0, 0), raise(1, 0), raise(0, 1));
        for n in 0..=GRID {
            let row = GRID + 1;
            assert_eq!(here.heights[n * row + GRID], east.heights[n * row]);
            assert_eq!(here.heights[GRID * row + n], south.heights[n]);
        }
    }
}

#[test]
fn a_town_turns_into_the_land_without_a_step() {
    let (files, land) = world();
    for seat in open(land) {
        let town = files.raise(&seat.site.id).unwrap();
        let (mut same, mut all) = (0, 0);
        for own in around(seat, 1.0, 10.0) {
            let there = seat.there(own);
            let high = land.height(files.scenery(), there);
            assert!((high - seat.level).abs() < 0.01, "{}: {high}", seat.site.id);
            let inside =
                [0, 1].map(|i| own[i].clamp(seat.site.low[i] + 1.0, seat.site.high[i] - 1.0));
            let kinds = [
                land.kind(files.scenery(), there),
                town.ground.at(inside[0] as f32, inside[1] as f32),
            ];
            all += 1;
            let alike = kinds[0] == kinds[1] || kinds.into_iter().all(road);
            // The strip of sand along its water is the town's own, and so is what one looks down on from Waterfall.
            same +=
                u32::from(alike || matches!(kinds[1], Kind::Shore | Kind::Air) || road(kinds[0]));
        }
        // A thread of sand between the sea and a meadow isn't told of.
        assert!(
            same * 100 >= all * 86,
            "{}: {same} of {all} are the same",
            seat.site.id
        );
    }
}

#[test]
fn every_road_goes_on_where_a_town_ends() {
    let (files, land) = world();
    let mut gates = 0;
    for way in land.ways() {
        for end in [way.line[0], way.line[way.line.len() - 1]] {
            let Some((seat, off)) = land.nearest(end).filter(|n| n.1.abs() < 1.0) else {
                continue;
            };
            if seat.site.closed {
                continue;
            }
            assert!(off < 1.0);
            let next = if end == way.line[0] {
                1
            } else {
                way.line.len() - 2
            };
            let to = way.line[next];
            let long = (to[0] - end[0]).hypot(to[1] - end[1]);
            let out = |far: f64| [0, 1].map(|i| end[i] + (to[i] - end[i]) / long * far);
            gates += 1;
            for far in [1.0, 20.0, 60.0] {
                let kind = land.kind(files.scenery(), out(far));
                assert!(road(kind), "{} {far} m out: {kind:?}", seat.site.id);
            }
        }
    }
    assert!(gates > 100, "{gates} roads end at a town");
}

#[test]
fn all_water_is_level() {
    let (files, land) = world();
    for (i, j) in [(250, 105), (225, 100), (130, 40), (60, 130), (300, 150)] {
        let piece = land.piece(files.scenery(), (i, j));
        for n in 0..KINDS * KINDS {
            if piece.kinds[n].wet() {
                let [x, z] =
                    [n % KINDS, n / KINDS].map(|v| (v as f64 + 0.5) * PIECE / KINDS as f64);
                assert!(
                    piece.height(x, z) < 1.5,
                    "{:?} at {x}, {z}: {}",
                    piece.key,
                    piece.height(x, z)
                );
            }
        }
    }
}

#[test]
fn one_walks_out_of_every_town_by_its_roads() {
    let (files, land) = world();
    let ahead = Intent {
        ahead: 1.0,
        run: true,
        ..Intent::default()
    };
    let (mut out, mut all, mut lost) = (0, 0, 0);
    for seat in open(land) {
        let town = files.raise(&seat.site.id).unwrap();
        for gate in &seat.site.gates {
            let there = seat.there(gate.at);
            let ends = |w: &land::Way| [w.line[0], w.line[w.line.len() - 1]].contains(&there);
            if !land.ways().iter().any(ends) {
                lost += 1;
                continue;
            }
            let k = usize::from(
                (gate.at[1] - seat.site.low[1]).abs() < 0.5
                    || (gate.at[1] - seat.site.high[1]).abs() < 0.5,
            );
            let way = if gate.at[k] <= seat.site.low[k] + 0.5 {
                -1.0
            } else {
                1.0
            };
            let mut at = gate.at;
            at[k] -= way * 15.0;
            let yaw = if k == 0 {
                std::f64::consts::FRAC_PI_2 * way
            } else {
                std::f64::consts::FRAC_PI_2 * (1.0 + way)
            };
            let mut near = Around::default();
            near.keep(
                land,
                files.scenery(),
                seat.there(gate.at),
                120.0,
                usize::MAX,
            );
            let open = Open {
                town: &town,
                field: Some(Field {
                    land,
                    scenery: files.scenery(),
                    around: &near,
                    seat,
                    out: false,
                }),
            };
            let mut walker = Walker::new(at, yaw);
            for _ in 0..60 * 8 {
                walker.go(&open, &ahead, 1.0 / 60.0);
            }
            all += 1;
            let far = seat.off(seat.there(walker.at));
            out += u32::from(far > 20.0);
            if far <= 20.0 {
                println!(
                    "{}: {:?} stops {far:.0} m out, at {:?}, on {:?}",
                    seat.site.id,
                    gate.leads,
                    walker.at,
                    land.kind(files.scenery(), seat.there(walker.at))
                );
            }
        }
    }
    assert_eq!(out, all, "one gets out by every gate");
    // Three roads of the Atlas lead nowhere (two at Sanbi, one at Midridge), and one of Sweetlake's to Woodland, which is
    // no town.
    assert!(lost <= 4, "every other gate has a road: {lost}");
}

/// The floors over the ground lie beside their town, where the land is too. Whoever is on one of the two never sees the
/// other.
#[test]
fn the_land_and_the_rooms_beside_a_town_keep_apart() {
    let (files, land) = world();
    let mut beside = 0;
    for seat in open(land) {
        let mut town = files.raise(&seat.site.id).unwrap();
        let spots: Vec<_> = (town.rooms.iter())
            .map(|r| [r.house().x, r.house().z].map(f64::from))
            .filter(|at| seat.off(seat.there(*at)) > 0.0)
            .collect();
        beside += spots.len();
        for at in spots {
            let off = seat.off(seat.there(at));
            let id = &seat.site.id;
            assert!(off > walk::NEAR_THE_EDGE + 40.0, "{id}: {off:.0} m");
            for out in [false, true] {
                town.out = out;
                let field = Field {
                    land,
                    scenery: files.scenery(),
                    around: &Around::default(),
                    seat,
                    out,
                };
                assert_eq!(field.outside(at), out, "{id}");
                let room = town.room_at(at.map(|v| v as f32));
                assert_eq!(room.is_none(), out, "{id}");
            }
        }
    }
    assert!(beside > 20, "only {beside}");
}
