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
        quality: look::Quality::USUAL,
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
