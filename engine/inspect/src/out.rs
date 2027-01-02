//! What has to hold on the land between the towns, for all of the Atlas.

use crate::files::Files;
use land::{Around, GRID, KINDS, Land, PIECE, Seat, Station};
use std::path::Path;
use std::sync::OnceLock;
use town::{Kind, Stand};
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
    land.seats().iter().filter(|s| !s.site.sealed())
}

/// Spots all around the ground of a town, so many metres outside of it, in its own metres.
fn around(seat: &Seat, out: f64, every: f64) -> Vec<[f64; 2]> {
    let [[x0, z0], [x1, z1]] = seat.site.open();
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
    for seat in open(land).filter(|s| !s.site.closed) {
        let town = files.raise(&seat.site.id).unwrap();
        let (mut same, mut all) = (0, 0);
        let [low, edge] = seat.site.open();
        for own in around(seat, 1.0, 10.0) {
            let there = seat.there(own);
            // There a mountain begins.
            if seat.site.front.is_some() && own[1] < low[1] {
                continue;
            }
            let high = land.height(files.scenery(), there);
            let inside = [0, 1].map(|i| own[i].clamp(low[i] + 1.0, edge[i] - 1.0));
            let here = inside.map(|v| v as f32);
            // In the town the cliff of Waterfall is a wall, and in the land a slope.
            let steep =
                (town.cliff.as_ref()).is_some_and(|c| (c.at(here[0]) - here[1]).abs() < 40.0);
            let off = high - seat.level - f64::from(town.rise(here));
            assert!(steep || off.abs() < 0.01, "{}: {off} m off", seat.site.id);
            let kinds = [
                land.kind(files.scenery(), there),
                town.ground.at(inside[0] as f32, inside[1] as f32),
            ];
            all += 1;
            let alike = kinds[0] == kinds[1] || kinds.into_iter().all(road);
            // The strip of sand along its water is the town's own.
            same += u32::from(alike || matches!(kinds[1], Kind::Shore) || road(kinds[0]));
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

/// "How high the ground is" is the Atlas's, and every spot that it has a height for keeps that, where neither a town, a road
/// nor a shore is near.
#[test]
fn the_land_is_as_high_as_the_atlas_says() {
    let (files, land) = world();
    let heights = files.heights().unwrap();
    let ([wide, high], step) = heights.grid();
    let (mut many, mut worst) = (0, 0.0_f64);
    for (i, j) in (1..high - 1).flat_map(|j| (1..wide - 1).map(move |i| (i, j))) {
        let on_map = [i, j].map(|n| n as f64 * step);
        let at = on_map.map(|v| v * land::SCALE);
        let round = (-6..=6).flat_map(|x| (-6..=6).map(move |y| [x, y]));
        let mut round = round.map(|d| [0, 1].map(|n| on_map[n] + f64::from(d[n]) * 2.0));
        let changed = heights.cliff(on_map).is_some()
            || land.seats().iter().any(|s| s.beside(at) < s.ring)
            || (land.ways().iter().chain(land.rivers_found())).any(|w| w.near(at, 200.0))
            || round.any(|p| Kind::of_letter(files.scenery().at(p)).wet());
        if changed {
            continue;
        }
        let off = land.height(files.scenery(), at) - heights.at(on_map) / 10.0;
        worst = worst.max(off.abs());
        many += 1;
    }
    println!("{many} spots, {worst:.2} m off at the most");
    assert!(many > 4000, "only {many} spots");
    // No land is as low as the sea.
    assert!(worst < 0.8, "{worst} m off");
}

/// "I would expect this kind of behavior of the nari mountains rather than where I am looking, even more so at Fuhrair"
/// (Deovandski, 2027-01-01, about slopes that are round from the top to the bottom).
#[test]
fn fuhrair_is_rugged_and_nari_is_round() {
    let (files, land) = world();
    // How much of the land is a steep face, over so many pixels of the map from one corner to the other.
    let faces = |from: [f64; 2], to: [f64; 2]| -> f64 {
        const BY: f64 = 8.0;
        const MANY: usize = 60;
        let spot = |n: usize| {
            let part = [n % MANY, n / MANY].map(|v| v as f64 / MANY as f64);
            [0, 1].map(|i| (from[i] + (to[i] - from[i]) * part[i]) * land::SCALE)
        };
        let high = |at: [f64; 2]| land.height(files.scenery(), at);
        let steep = |at: [f64; 2]| {
            let east = high([at[0] + BY, at[1]]) - high([at[0] - BY, at[1]]);
            let south = high([at[0], at[1] + BY]) - high([at[0], at[1] - BY]);
            east.hypot(south) / BY / 2.0
        };
        let all = (0..MANY * MANY).filter(|n| steep(spot(*n)) > 0.7).count();
        all as f64 / (MANY * MANY) as f64
    };
    // Both sides of Fuhrair's south end, and the Nari Mountains.
    let fuhrair = faces([1060.0, 960.0], [1130.0, 1040.0]);
    let nari = faces([790.0, 1380.0], [860.0, 1460.0]);
    println!("steep faces: {fuhrair:.3} of Fuhrair, {nari:.3} of the Nari Mountains");
    assert!(
        fuhrair > 0.1 && fuhrair > 4.0 * nari,
        "{fuhrair:.3}, {nari:.3}"
    );
}

/// Snow stays white: hardly any of it is so steep that bare rock shows, which is brown.
#[test]
fn hardly_any_snow_is_bare_rock() {
    let (files, land) = world();
    let (mut snow, mut bare) = (0, 0);
    for (i, j) in (0..30).flat_map(|i| (0..12).map(move |j| (i, j))) {
        let key = [1060.0 + f64::from(j) * 9.52, 860.0 + f64::from(i) * 9.52];
        let key = key.map(|v| (v * land::SCALE / PIECE) as i32);
        let piece = land.piece(files.scenery(), (key[0], key[1]));
        let from = piece.corner();
        for (n, k) in piece.kinds.iter().enumerate() {
            let at = [n % KINDS, n / KINDS].map(|v| (v as f64 + 0.5) * PIECE / KINDS as f64);
            let map = [0, 1].map(|i| (from[i] + at[i]) / land::SCALE);
            if files.scenery().at(map) == b'i' {
                snow += 1;
                bare += u32::from(*k == Kind::Cliff);
            }
        }
    }
    println!("{bare} of {snow} are bare");
    assert!(snow > 100_000 && bare * 100 < snow, "{bare} of {snow}");
}

/// "I found one spot where desert into brow then snow are in the same level, right by west of Old Fuhrair" (Deovandski,
/// 2027-01-01). The land climbs up to a town on a mountain, and isn't level far around it.
#[test]
fn the_land_climbs_up_to_a_town_on_a_mountain() {
    let (files, land) = world();
    let town = land.seat("old-fuhrair").unwrap();
    assert!((town.level - 500.0).abs() < 1.0);
    let high = |x: f64| land.height(files.scenery(), [x, 648.3].map(|v| v * land::SCALE));
    let (desert, his, above) = (high(1265.0), high(1281.5), high(1292.0));
    println!("{desert:.0} m, {his:.0} m, {above:.0} m");
    assert!(desert < 300.0 && desert + 30.0 < his && his + 30.0 < above && above < 490.0);
    assert!(files.steep().contains("fuhrair") && !files.steep().contains("sanbi"));
}

/// Every lake lies as high as the Atlas has it, and is level. A cliff is one.
#[test]
fn a_lake_on_a_mountain_stays_there() {
    let (files, land) = world();
    let high = |x: f64, y: f64| land.height(files.scenery(), [x, y].map(|v| v * land::SCALE));
    // The Tolerideme Sea, Sweetlake, the Blood Lakes, the Woodland Lakes and the sea.
    for (x, y, level) in [
        (2320.0, 470.0, 217.0),
        (70.0, 1530.0, 70.0),
        (960.0, 1710.0, 110.0),
        (20.0, 1845.0, 40.0),
        (2360.0, 1400.0, 0.0),
    ] {
        for n in 0..20 {
            let to = f64::from(n) * 0.1;
            assert!((high(x + to, y - to) - level).abs() < 0.01, "at {x}, {y}");
        }
    }
    // The river by Waterfall comes out of the lake on top of the cliff, and falls down in the middle of the city.
    let waterfall = land.seat("waterfall").unwrap();
    let [x, z] = waterfall.at.map(|v| v / land::SCALE);
    let (lake, above, below) = (
        high(x - 20.0, 486.0),
        high(x - 20.0, 505.0),
        high(x, z + 90.0),
    );
    assert!(
        (lake - above).abs() < 1.5,
        "the lake is at {lake}, the river at {above}"
    );
    assert!(
        lake - below > 210.0,
        "the cliff is only {} m high",
        lake - below
    );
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
    for seat in open(land).filter(|s| !s.site.closed) {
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
            .map(|r| [r.house().x, r.house().z])
            .filter(|at| town.ground.index(at[0], at[1]).is_none())
            .map(|at| at.map(f64::from))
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

/// Every spot of a road can be walked on, over all water, and its bridges are where the planks are.
#[test]
fn one_walks_every_road_from_end_to_end() {
    let (files, land) = world();
    let mut bridges = 0;
    for way in land.ways() {
        bridges += way.bridges.len();
        for n in 0..(way.long() / 9.0) as usize {
            let far = n as f64 * 9.0;
            let (at, _) = way.at(far);
            let kind = land.kind(files.scenery(), at);
            assert!(road(kind), "{:?} at {far} m: {kind:?}", way.ends);
            // Where two of them meet on the shore, it is the other one's ground.
            let other = |w: &&land::Way| *w != way && w.nearest(at).0 < w.half;
            let alone = || !land.ways().iter().any(|w| other(&w));
            if way.bridges.iter().any(|b| b[0] < far && far < b[1]) && alone() {
                assert_eq!(kind, Kind::Planks, "{:?} at {far} m", way.ends);
            }
        }
    }
    assert!(bridges > 200, "{bridges}");
}

/// A road goes around a lake where that is easier than a bridge over it, and doesn't wander.
#[test]
fn a_road_takes_the_easy_way() {
    let (_, land) = world();
    let far = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
    let mut longer: Vec<f64> = (land.ways().iter())
        .map(|w| (w, far(w.line[0], w.line[w.line.len() - 1])))
        .filter(|(_, straight)| *straight > 1500.0)
        .map(|(w, straight)| {
            let part = w.long() / straight;
            assert!(
                part < 3.0,
                "{:?}: {:.0} m instead of {straight:.0}",
                w.ends,
                w.long()
            );
            part
        })
        .collect();
    longer.sort_by(f64::total_cmp);
    let half = longer[longer.len() / 2];
    assert!(half < 1.15, "half of them are longer than {half}");
}

#[test]
fn every_circle_on_land_has_its_signpost() {
    let (files, land) = world();
    let far = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
    let (mut posts, mut fires) = (0, 0);
    for c in land.circles() {
        let here = atlas::End::Circle(c.id);
        let ways: Vec<_> = (land.ways().iter())
            .filter(|w| w.ends.contains(&here))
            .collect();
        if ways.is_empty() {
            continue;
        }
        let near = |b: &&land::Built| far(b.at, c.at) < 40.0;
        let post = land.all_built().iter().filter(near);
        let post = post.filter(|b| !b.boards.is_empty()).min_by(|a, b| {
            let off = |b: &land::Built| far(b.at, c.at);
            off(a).total_cmp(&off(b))
        });
        // A trail between two villages without a name has nothing to write on a board.
        let Some(post) = post else { continue };
        posts += 1;
        for b in &post.boards {
            let to = |w: &&&land::Way| w.ends.contains(&b.goal.by);
            assert!(ways.iter().any(|w| to(&w)), "circle {}: {:?}", c.id, b.goal);
        }
        let fire = land
            .all_built()
            .iter()
            .filter(near)
            .find(|b| b.things[0].stand == town::Stand::Sight(town::Sight::Campfire));
        if let Some(fire) = fire {
            fires += 1;
            let kind = land.kind(files.scenery(), fire.at);
            assert!(
                !kind.wet() && kind != Kind::Planks,
                "circle {}: {kind:?}",
                c.id
            );
        }
    }
    assert!(posts > 140, "{posts} signposts");
    // The others are in a swamp or on a pier.
    assert!(fires > 120, "{fires} campfires");
}

#[test]
fn nothing_stands_on_a_road() {
    let (_, land) = world();
    for b in land.all_built() {
        let camp = b.boards.is_empty();
        for way in land.ways() {
            let (off, _) = way.nearest(b.at);
            // A signpost on a pier stands at the edge of its planks.
            let least = if camp { way.half + 1.5 } else { 0.9 };
            assert!(
                off > least,
                "{:?} is {off:.1} m from {:?}",
                b.things,
                way.ends
            );
        }
        for s in open(land) {
            assert!(s.off(b.at) > 0.0, "{:?} in {}", b.things, s.site.id);
        }
    }
}

/// The days on a signpost are the ones that one travels by.
#[test]
fn a_signpost_says_how_many_days_it_is() {
    let (files, land) = world();
    let post = |n: u32| {
        let all = land.all_built().iter();
        let c = land.circles().iter().find(|c| c.id == n).expect("a circle");
        let posts = all.filter(|b| !b.boards.is_empty());
        let near = posts.min_by(|a, b| {
            let off = |b: &land::Built| (b.at[0] - c.at[0]).hypot(b.at[1] - c.at[1]);
            off(a).total_cmp(&off(b))
        });
        let boards = &near.expect("a signpost").boards;
        let line = |b: &land::Board| (b.goal.to.clone(), b.goal.days);
        boards.iter().map(line).collect::<Vec<_>>()
    };
    let has = |n: u32, to: &str, days: u32| {
        let post = post(n);
        assert!(post.contains(&(to.to_string(), days)), "{n}: {post:?}");
    };
    has(78, "forway", 3);
    has(78, "bahyum", 5);
    // It is right beside its circle.
    has(34, "sunpathing-tower-1", 0);
    has(69, "shore-cast-inn", 0);
    // Every road inn that no town has, and every tower.
    let stops = (files.outline_stops()).expect("the stops");
    assert_eq!(stops.iter().filter(|s| s.tower).count(), 7);
    assert_eq!(stops.len(), 14, "{stops:?}");
}

#[test]
fn one_bumps_into_a_road_inn() {
    let (files, land) = world();
    let inn = |b: &&land::Built| b.things.len() > 1;
    for b in land.all_built().iter().filter(inn) {
        let seat = land.seat("forway").expect("Forway");
        let town = files.raise("fork-point").unwrap();
        let mut near = Around::default();
        near.keep(land, files.scenery(), b.at, 60.0, usize::MAX);
        let field = Field {
            land,
            scenery: files.scenery(),
            around: &near,
            seat,
            out: true,
        };
        let open = Open {
            town: &town,
            field: Some(field),
        };
        let turn = f64::from(b.things[0].turn);
        let own = seat.own(b.at);
        let from = [own[0] + turn.sin() * 18.0, own[1] - turn.cos() * 18.0];
        let mut walker = Walker::new(from, turn + std::f64::consts::PI);
        let ahead = Intent {
            ahead: 1.0,
            ..Intent::default()
        };
        for _ in 0..60 * 20 {
            walker.go(&open, &ahead, 1.0 / 60.0);
        }
        let far = (walker.at[0] - own[0]).hypot(walker.at[1] - own[1]);
        assert!(far > 4.5, "one stands {far:.1} m from its middle");
    }
}

/// The wagons that wait, with their stations.
fn waiting(land: &Land) -> Vec<(Station, [f64; 2])> {
    let all = open(land).flat_map(|s| land.built(s.at, f64::INFINITY));
    let mut found: Vec<(Station, [f64; 2])> = vec![];
    for b in all {
        if let Some(s) = &b.station
            && !found.iter().any(|(had, _)| had == s)
        {
            found.push((s.clone(), b.at));
        }
    }
    let boats = land.moored([0.0; 2], f64::INFINITY);
    found.extend(boats.map(|(s, at, _)| (s.clone(), *at)));
    found
}

/// "allow people to travel between places" (Deovandski, 2026-12-30): by the Shared Wagon and the Shared Boat, along every
/// road and lane that has public travel on the Atlas.
#[test]
fn a_ride_keeps_to_the_roads_and_the_water() {
    let (files, land) = world();
    let scenery = files.scenery();
    let all = waiting(land);
    assert!(all.len() > 120, "only {} wagons wait", all.len());
    let mut wrong = vec![];
    let mut seen = std::collections::HashSet::new();
    let mut boats = 0;
    for (from, at) in &all {
        let trips = land.trips(from);
        assert!(!trips.is_empty(), "a wagon waits at {at:?} for nothing");
        for t in &trips {
            assert!(
                !["aldemeri", "cruro", "hifuna"].contains(&&*t.to),
                "no public travel goes to {}",
                t.to
            );
            assert!(
                t.fare >= t.days * 3 && t.fare <= t.days * 5,
                "{} pearls for {} days",
                t.fare,
                t.days
            );
            let mut before = t.at(land, 0.0).0;
            let mut far = 0.0;
            while far < t.long {
                far += 10.0;
                let (at, way) = t.at(land, far);
                let step = (at[0] - before[0]).hypot(at[1] - before[1]);
                assert!(step < 10.5, "it jumps {step} m at {at:?}");
                assert!(
                    (way[0].hypot(way[1]) - 1.0).abs() < 1e-3,
                    "no way at {at:?}"
                );
                before = at;
                if !seen.insert(at.map(|v| (v / 5.0) as i64)) {
                    continue;
                }
                // A town has its own water.
                if land.nearest(at).is_some_and(|(_, off)| off <= 0.0) {
                    continue;
                }
                let kind = land.kind(scenery, at);
                boats += usize::from(kind.wet());
                let fits = if t.afloat(land, far) {
                    kind.wet() || kind == Kind::Planks
                } else {
                    road(kind)
                };
                if !fits {
                    wrong.push((at.map(f64::round), kind));
                }
            }
        }
    }
    println!(
        "{} wagons wait, {} spots, {boats} of them on water",
        all.len(),
        seen.len()
    );
    assert!(
        wrong.is_empty(),
        "{} spots are neither: {:?}",
        wrong.len(),
        &wrong[..wrong.len().min(20)]
    );
}
/// The Atlas has boats on rivers that its picture of the ground is too coarse for.
#[test]
fn a_river_hardly_falls() {
    let (files, land) = world();
    let long: f64 = land.rivers_found().iter().map(land::Way::long).sum();
    assert!(long > 5000.0, "only {long} m of rivers");
    let mut steep = 0.0_f64;
    for r in land.rivers_found() {
        let (mut far, mut before) = (0.0, None);
        while far < r.long() {
            let (at, along) = r.at(far);
            let kind = land.kind(files.scenery(), at);
            assert!(
                kind.wet() || kind == Kind::Planks,
                "{kind:?} in a river at {at:?}"
            );
            let high = |side: f64| {
                land.height(
                    files.scenery(),
                    [at[0] - along[1] * side, at[1] + along[0] * side],
                )
            };
            // A boat goes up and down it.
            let falls = (high(0.0) - before.unwrap_or(high(0.0))).abs() / 20.0;
            assert!(falls < 0.06, "it falls {falls} m in one at {at:?}");
            before = Some(high(0.0));
            for side in [-1.0, 1.0] {
                let mut n = 10.0;
                while n < 60.0 {
                    steep = steep.max((high(side * (n + 1.0)) - high(side * n)).abs());
                    n += 5.0;
                }
            }
            far += 20.0;
        }
    }
    println!(
        "{} rivers, {long:.0} m, their banks rise {steep:.2} m a metre at the most",
        land.rivers_found().len()
    );
    assert!(steep < 1.4, "a bank rises {steep} m in one");
}
/// No wagon goes up a cliff.
#[test]
fn no_road_is_steep() {
    let (files, land) = world();
    for way in land.ways() {
        let high = |far: f64| land.height(files.scenery(), way.at(far).0);
        let mut far = 0.0;
        while far + 10.0 < way.long() {
            let rise = (high(far + 10.0) - high(far)).abs() / 10.0;
            assert!(
                rise < 0.45,
                "{:?} rises {rise} m a metre after {far} m",
                way.ends
            );
            far += 10.0;
        }
    }
}

/// What `inspect pack` finds out once has to be what the walk would find out.
#[test]
fn an_outline_brings_the_roads_along() {
    let (files, land) = world();
    let mut outline = files.outline().expect("the outline");
    assert_eq!(outline.laid, Some(land.laid(files.scenery())));
    outline.laid = None;
    let anew = Land::new(
        outline,
        &files.heights().expect("the heights"),
        files.scenery(),
    );
    assert_eq!(anew.ways().len(), land.ways().len());
    // It has a height for every other spot only.
    let (mut far, mut all) = (0, 0);
    for (a, b) in anew.ways().iter().zip(land.ways()) {
        assert_eq!(a.bridges, b.bridges);
        far += (a.levels.iter().zip(&b.levels))
            .filter(|(a, b)| (**a - **b).abs() > 2.2)
            .count();
        all += a.levels.len();
    }
    assert!(far * 200 < all, "{far} of {all} spots lie elsewhere");
}

/// Traders cover a circle a day and rest at each, and nobody jumps: "people jumping and vanishing" was the first thing that
/// Deovandski saw on his phone (2026-12-31).
#[test]
fn nobody_on_the_road_jumps() {
    let (files, land) = world();
    let light = [0.25, 0.75];
    // The walk begins on day 379,595 of the Atlas
    let first = 1039 * 365 + 360;
    let mut seen = [0; 3];
    for day in first..first + 6 {
        let all = land.going(day, light);
        let now = day as f64 + 0.5;
        let there: Vec<_> = all.iter().filter(|g| g.on_the_way(now)).collect();
        assert!(
            there.len() > 60,
            "{} are under way on day {day}",
            there.len()
        );
        for g in there {
            // Ten seconds of the walk, all day long.
            let step = 10.0 / (24.0 * 60.0);
            let mut before = land.seen(g, day as f64);
            let mut time = day as f64;
            while time < day as f64 + 1.0 {
                time += step;
                let s = land.seen(g, time);
                let far = (s.at[0] - before.at[0]).hypot(s.at[1] - before.at[1]);
                let name = &land.route(g).name;
                // Before it leaves and after it is there it isn't painted.
                let under_way = g.on_the_way(time) && g.on_the_way(time - step);
                assert!(
                    !under_way || far < 130.0,
                    "{name} goes {far} m in ten seconds"
                );
                before = s;
            }
            let s = land.seen(g, now);
            assert!(!s.rests, "at noon nobody sleeps");
            seen[if s.patrol { 2 } else { usize::from(s.afloat) }] += 1;
            if land.nearest(s.at).is_some_and(|(_, off)| off <= 0.0) {
                continue;
            }
            let kind = land.kind(files.scenery(), s.at);
            let fits = if s.afloat {
                kind.wet() || kind == Kind::Beach || kind == Kind::Planks
            } else {
                road(kind)
            };
            assert!(fits, "{} is on {kind:?} at {:?}", land.route(g).name, s.at);
        }
    }
    println!(
        "in six days: {} wagons, {} boats and {} patrols",
        seen[0], seen[1], seen[2]
    );
    assert!(seen.iter().all(|n| *n > 40));
}

/// The guards who patrol a road have a model wherever somebody can see them, and none goes where the Atlas doesn't have them.
#[test]
fn every_patrol_can_be_seen() {
    let (files, land) = world();
    let first = 1039 * 365 + 360;
    let mut seen = std::collections::BTreeSet::new();
    for day in first..first + 30 {
        for g in land.going(day, [0.25, 0.75]) {
            let route = land.route(&g);
            let Some(kind) = &route.patrol else {
                assert!(!route.name.contains("hifuna"), "no trader goes to Hifuna");
                continue;
            };
            for hour in [7.0, 9.0, 12.0, 15.0] {
                let s = land.seen(&g, day as f64 + hour / 24.0);
                let (seat, _) = land.nearest(s.at).unwrap();
                let here = files.guards_near(&seat.site.id);
                assert!(here.contains(kind), "{} near {}", route.name, seat.site.id);
            }
            seen.insert(kind.clone());
        }
    }
    let all = ["forway", "freeish", "gandew", "sanbi", "tolerideme"];
    assert_eq!(seen, all.map(String::from).into());
}

/// Whoever leaves a town by a road is on the way to the next one with a name, and stays on it, on every road.
#[test]
fn every_road_leads_from_one_town_to_the_next() {
    let (_, land) = world();
    let named = |id: &str| !id.is_empty() && !id.starts_with("unnamed-");
    let (mut count, mut ends) = (0, 0);
    for way in land.ways() {
        for last in [false, true] {
            let atlas::End::Place(from) = &way.ends[usize::from(last)] else {
                continue;
            };
            if !named(from) {
                continue;
            }
            let start = way
                .at(if last {
                    way.long() - 60.0_f64.min(way.long())
                } else {
                    60.0
                })
                .0;
            let Some((first, _)) = land.journey(from, start, 100.0, None) else {
                // Its other end is a shore, or a land that the map doesn't have.
                continue;
            };
            let to = &first.trip.to;
            // Some roads end at a village without a name.
            ends += usize::from(!named(to));
            let long = first.trip.long;
            let mut now = Some(first.clone());
            let mut far = 0.0;
            for step in 1..=(long / 100.0) as usize {
                let (at, _) = first.trip.at(land, step as f64 * 100.0);
                let (journey, along) = land.journey(from, at, 100.0, now.take()).unwrap();
                assert_eq!(journey, first, "{from} to {to}, at {along}");
                assert!(along >= far - 60.0, "{from} to {to}: {far}, then {along}");
                far = along;
                now = Some(journey);
            }
            assert!(far > long - 200.0, "{from} to {to}: {far} of {long}");
            count += 1;
        }
    }
    assert!(count > 100 && ends < count / 10, "{count}, {ends}");
}

/// Gandew's steps lie in their mountain: no rock comes through the ground of one, as near or as far as it is painted, and
/// under each edge it falls away.
#[test]
fn the_mountain_fits_the_steps_of_gandew() {
    let (files, land) = world();
    let town = files.raise("gandew").unwrap();
    let seat = land.seat("gandew").unwrap();
    assert_eq!(seat.site.steps.len(), 3);
    let high = |own: [f64; 2]| land.height(files.scenery(), seat.there(own)) - seat.level;
    for way in (0..72).map(|n| f64::from(n) * std::f64::consts::TAU / 72.0) {
        let spot = |far: f64| [way.sin() * far, -way.cos() * far];
        for step in &seat.site.steps {
            let wall = f64::from(town::WALL);
            for far in [step.wall + 1.0, step.wall + 50.0, step.edge - 1.0] {
                let own = spot(far);
                assert!(seat.off(seat.there(own)) < 0.0, "{far} m is on a step");
                let rise = f64::from(town.rise(own.map(|v| v as f32)));
                assert!((rise - step.up).abs() < 0.01, "{rise} at {far} m");
            }
            // The land goes on as high as the top of the wall is.
            let behind = high(spot(step.shoulder - 1.0));
            assert!((behind - step.up - wall).abs() < 0.5, "{behind}");
            let foot = high(spot(step.edge + 1.0));
            assert!(foot < step.up - f64::from(town::BRINK) + 1.0, "{foot}");
        }
    }
    // The pieces around one side, painted from near and from farther away.
    let from = seat.there([300.0, 300.0]);
    let keys = from.map(|v| (v / PIECE) as i32);
    for (i, j) in (0..7).flat_map(|i| (0..7).map(move |j| (i, j))) {
        let piece = land.piece(files.scenery(), (keys[0] + i, keys[1] + j));
        let corner = seat.own(piece.corner());
        for step in [1, 2] {
            for t in look::relief(&piece, step).as_chunks::<3>().0 {
                // As dense as the town's own ground is checked: seven spots of every triangle.
                for (a, b) in [
                    (0.0, 0.0),
                    (0.5, 0.0),
                    (0.0, 0.5),
                    (0.5, 0.5),
                    (0.3, 0.3),
                    (1.0, 0.0),
                    (0.0, 1.0),
                ] {
                    let at = |k: usize| {
                        f64::from(t[0][k] + (t[1][k] - t[0][k]) * a + (t[2][k] - t[0][k]) * b)
                    };
                    let own = [corner[0] + at(0), corner[1] + at(2)];
                    let off = seat.off(seat.there(own));
                    let far = own[0].hypot(own[1]);
                    let on = seat.site.steps.iter().any(|s| far > s.wall && far < s.edge);
                    if off < 0.0 && on {
                        let rise = f64::from(town.rise(own.map(|v| v as f32)));
                        let rock = at(1) - seat.level;
                        assert!(rock < rise - 0.5, "{rock} m of rock on {rise} at {own:?}");
                    }
                }
            }
        }
    }
}

/// Sundeath lies inside of its mountain, and that is the land's: nothing of the cavern comes out of it, and it begins
/// under the front that the town has.
#[test]
fn the_mountain_lies_over_all_of_sundeath() {
    /// How high the folds of the cavern's roof are at most.
    const HIGHEST: f32 = 52.0 + town::CAVE_RISE;
    let (files, land) = world();
    let seat = land.seat("sundeath").unwrap();
    let town = files.raise("sundeath").unwrap();
    assert!(!seat.site.closed && seat.site.front.is_some());
    let high = |own: [f64; 2]| land.height(files.scenery(), seat.there(own)) - seat.level;
    let inside = (town.things.iter()).filter(|t| !town.before_the_mountain([t.x, t.z]));
    let mut many = 0;
    for t in inside {
        let top = match t.stand {
            Stand::CaveRoof | Stand::CaveWall => HIGHEST,
            Stand::CaveSpike => continue,
            _ => t.high,
        };
        let over = high([t.x, t.z].map(f64::from));
        assert!(over > f64::from(top) + 3.0, "{t:?} under {over:.0} m");
        many += 1;
    }
    assert!(many > 1000, "only {many}");
    // Under the front, from its foot to its top, and never through it.
    let [door, into] = town.main_door().unwrap();
    let mut seen = 0;
    for u in (-1050..=1050).step_by(7) {
        let high_there = f64::from(town::ridge(u as f32));
        for far in (0..200).step_by(2) {
            let far = f64::from(far);
            let front = (far / f64::from(town::LEAN)).min(high_there);
            let own = [
                f64::from(door[0]) + f64::from(u) * f64::from(into[1]),
                f64::from(door[1]) + f64::from(town::FOOT) - far,
            ];
            let on = far < high_there * f64::from(town::LEAN);
            let over = high(own) - front;
            assert!(
                !on || over < 0.5,
                "{u} m aside, {far} m in: {over:.1} m over the front"
            );
            seen += u32::from(on);
        }
    }
    assert!(seen > 4000, "only {seen}");
}
