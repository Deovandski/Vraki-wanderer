//! Are the hills in a town painted where one walks, and can one walk up to what stands on them?

use crate::files::Files;
use look::{Camera, Hit, Scene, pick, textures};
use std::path::Path;
use town::{Sight, Stand, Thing, Town, V2};
use walk::{Intent, Land, Walker};

fn flatland() -> Town {
    let atlas = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../atlas");
    let files = Files::open(&atlas).unwrap();
    files.raise("flatland").unwrap()
}

/// The gate of one of the two bathhouses.
fn gate(town: &Town, inner: bool) -> V2 {
    let gate = |t: &&Thing| t.stand == Stand::Sight(Sight::BathGate { inner });
    let t = town.things.iter().find(gate).unwrap();
    [t.x, t.z]
}

/// Goes straight to a spot, and says how high one's eyes were at every step.
fn go(town: &Town, w: &mut Walker, to: V2) -> Vec<f64> {
    let mut eyes = vec![];
    for _ in 0..6000 {
        let way = [0, 1].map(|i| f64::from(to[i]) - w.at[i]);
        if way[0].hypot(way[1]) < 0.5 {
            return eyes;
        }
        w.yaw = way[0].atan2(-way[1]);
        let on = Intent {
            ahead: 1.0,
            ..Intent::default()
        };
        w.go(town, &on, 1.0 / 60.0);
        eyes.push(w.eyes(town, false)[1]);
    }
    panic!("nobody gets from {:?} to {to:?}", w.at);
}

#[test]
fn one_walks_from_one_gate_to_the_other_down_into_the_valley_and_up_again() {
    let town = flatland();
    let (from, to) = (gate(&town, false), gate(&town, true));
    let mut w = Walker::new(from.map(f64::from), 0.0);
    let eyes = go(&town, &mut w, to);
    let low = eyes.iter().copied().fold(f64::MAX, f64::min);
    let (first, last) = (eyes[0], eyes[eyes.len() - 1]);
    assert!((first - last).abs() < 1e-3, "both hills are as high");
    assert!((first - low - 6.0).abs() < 1e-3, "{first} and {low}");
    for pair in eyes.windows(2) {
        assert!(
            (pair[1] - pair[0]).abs() < 0.03,
            "it goes without a jolt: {pair:?}"
        );
    }
}

#[test]
fn a_hill_is_painted_where_one_walks() {
    let town = flatland();
    let scene = Scene::new(town.clone());
    assert!(!scene.hills().is_empty());
    for t in scene.hills().as_chunks::<3>().0 {
        let middle = [0, 1, 2].map(|k| (t[0][k] + t[1][k] + t[2][k]) / 3.0);
        let off = town.rise([middle[0], middle[2]]) - middle[1];
        assert!(off.abs() < 1e-3, "{middle:?}: {off}");
    }
}

#[test]
fn whoever_looks_up_a_hill_sees_it_and_what_stands_on_it() {
    let town = flatland();
    let (gate, other) = (gate(&town, false), gate(&town, true));
    let long = (other[0] - gate[0]).hypot(other[1] - gate[1]);
    let into = [0, 1].map(|i| (gate[i] - other[i]) / long);
    let p = [0, 1].map(|i| gate[i] - into[i] * 45.0);
    let eye = Land::height(&town, p.map(f64::from)) + 1.65;
    let camera = Camera {
        eye: [p[0], eye, p[1]],
        yaw: into[0].atan2(-into[1]),
        pitch: 0.0,
        shape: 1.6,
        far: 420.0,
    };
    let textures = textures();
    // Right ahead is the slope, and not the level ground under the hill.
    let Some(Hit::Ground(at, far)) = pick(&town, &camera, [0.0, 0.0], &textures) else {
        panic!("a hill is in the way");
    };
    assert!(far < 45.0 && town.rise(at) > 1.0, "{at:?}, {far} m away");
    let up = (6.0 + 1.5 - eye) / 45.0 / Camera::HALF;
    let hit = pick(&town, &camera, [0.0, up], &textures);
    assert!(
        matches!(hit, Some(Hit::Thing(..))),
        "over it one sees the bathhouse: {hit:?}"
    );
}

fn waterfall() -> Town {
    let atlas = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../atlas");
    let files = Files::open(&atlas).unwrap();
    files.raise("waterfall").unwrap()
}

#[test]
fn the_high_ground_of_waterfall_is_painted_up_to_the_face_of_its_cliff() {
    let town = waterfall();
    let cliff = town.cliff.clone().unwrap();
    let scene = Scene::new(town.clone());
    let [x0, z0, x1, _] = town.ground.oblong([0.0; 2]);
    // As much as there is ground north of the face, and no more.
    let (mut painted, mut all) = (0.0, 0.0);
    for t in scene.hills().as_chunks::<3>().0 {
        assert!(t[0][1] == cliff.high || t[0][1] == cliff.half(), "{t:?}");
        if t[0][1] == cliff.high {
            let [a, b, c] = t.map(|p| [f64::from(p[0]), f64::from(p[2])]);
            let size = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
            painted += size.abs() / 2.0;
        }
    }
    for n in 0..(x1 - x0) as u16 {
        all += f64::from(cliff.at(x0 + f32::from(n) + 0.5) - z0);
    }
    assert!((painted / all - 1.0).abs() < 2e-3, "{painted} of {all}");
}

#[test]
fn nobody_walks_over_the_edge_of_waterfall() {
    let town = waterfall();
    let high = f64::from(town.cliff.as_ref().unwrap().high);
    let hotel = (town.spots.iter()).find(|s| s.id == "waterfall-above-the-clouds-hotel");
    let mut w = Walker::new(hotel.unwrap().at.map(f64::from), 0.0);
    for n in 0..24_u16 {
        // To the south, now a little more to the one side and now to the other, along every wall that is in the way.
        w.yaw = std::f64::consts::PI + f64::from(n % 5) * 0.5 - 1.0;
        let on = Intent {
            ahead: 1.0,
            run: true,
            ..Intent::default()
        };
        for _ in 0..600 {
            w.go(&town, &on, 1.0 / 60.0);
            let eyes = w.eyes(&town, false)[1];
            assert!(eyes > high + 1.0, "{eyes} at {:?}", w.at);
        }
    }
    let over = town
        .cliff
        .as_ref()
        .unwrap()
        .overlooks(w.at.map(|v| v as f32));
    assert!(over > 0.9, "the edge is {over} near");
}

#[test]
fn from_the_lower_city_one_sees_the_cliff_and_nothing_behind_it() {
    let town = waterfall();
    let ([x, z], yaw) = town.start;
    let eye = town.rise([x, z]) + 1.65;
    assert!(eye < 2.0, "one begins at the foot");
    let camera = |pitch: f32| Camera {
        eye: [x, eye, z],
        yaw,
        pitch,
        shape: 1.6,
        far: 1200.0,
    };
    let textures = textures();
    let hit = pick(&town, &camera(0.2), [0.2, 0.0], &textures);
    let Some(Hit::Thing(t, _)) = hit else {
        panic!("{hit:?}")
    };
    let wall = [Sight::Face, Sight::Falls].map(Stand::Sight);
    assert!(wall.contains(&t.stand), "{t:?}");
}

#[test]
fn a_big_winga_flies_under_the_cables() {
    let town = waterfall();
    let scene = Scene::new(town.clone());
    let cable = |t: &&Thing| matches!(t.stand, Stand::Sight(Sight::Cable { .. })) && t.high > 60.0;
    let t = town.things.iter().find(cable).unwrap();
    let mut roofs = look::Roofs::default();
    roofs.measure(&scene, [t.x, t.z]);
    assert!(roofs.top([t.x, t.z], 1.0) < 20.0, "{t:?}");
}
