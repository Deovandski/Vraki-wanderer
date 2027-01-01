//! What the Atlas has a model of stands in its town, where it says.

use crate::files::Files;
use std::path::Path;
use town::{Stand, Thing, Town};

fn raised(id: &str) -> Town {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../atlas");
    let files = Files::open(&folder).unwrap();
    files.raise(id).unwrap()
}

/// The one model of this name, and what else there is at its spot.
fn model(town: &Town, name: &str) -> Thing {
    let is = |t: &&Thing| match t.stand {
        Stand::Model(n) => town.models[usize::from(n)].shape.id == name,
        _ => false,
    };
    let all: Vec<&Thing> = town.things.iter().filter(is).collect();
    assert_eq!(all.len(), 1, "{name}");
    let same = town.things.iter().filter(|t| t.source == all[0].source);
    assert_eq!(same.count(), 1, "nothing of this engine's own beside it");
    *all[0]
}

#[test]
fn the_red_winga_stands_in_wingarest() {
    let town = raised("wingarest");
    let statue = model(&town, "red-winga-statue");
    assert!((8.0..9.0).contains(&statue.high), "{}", statue.high);
    let from = town.visit("wingarest-red-winga-statue").unwrap().0;
    assert!(town.solids.clear(from, 0.35));
}

/// "A colossal ballista mounted on the cliff edge" that throws whoever lies in it "into the desert".
#[test]
fn the_ballista_looks_over_the_edge_of_its_terrace() {
    let town = raised("gandew");
    let ballista = model(&town, "goodbye-cliff-ballista");
    let at = [ballista.x, ballista.z];
    // The low wall along the edge is right before it, and nothing of it behind it.
    let (s, c) = ballista.turn.sin_cos();
    let wall = |far: f32| {
        let p = [at[0] + s * far, at[1] - c * far];
        let walls = town.things.iter().filter(|t| t.stand == Stand::Rampart);
        walls
            .map(|t| (t.x - p[0]).hypot(t.z - p[1]) - t.w / 2.0)
            .fold(f32::MAX, f32::min)
    };
    assert!(wall(6.0) < 4.0, "{}", wall(6.0));
    assert!(wall(-12.0) > 8.0, "{}", wall(-12.0));
    let from = town.visit("gandew-goodbye-cliff").unwrap().0;
    assert!(town.solids.clear(from, 0.35));
}
