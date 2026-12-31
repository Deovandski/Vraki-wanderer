//! Turns a little on the spot, and looks at whether the pattern of a roof stays where it is.

use crate::files::Files;
use look::{Camera, Light, Lights, Moving, Scene};
use soft::Soft;
use std::path::Path;

#[test]
fn no_bands_crawl_over_a_roof_as_one_turns() {
    const WIDE: usize = 320;
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../atlas");
    let scene = Scene::new(Files::open(&folder).unwrap().raise("sanbi").unwrap());
    let mut soft = Soft::new(WIDE);
    let lights = Lights {
        street: Light::indoors(),
        rooms: Light::indoors(),
    };
    // From the fountain, turning by a fifth of a dot from one picture to the next.
    let mut pictures = (0..12u8).map(|n| {
        let camera = Camera {
            eye: [306.5, 1.7, 200.0],
            yaw: (168.0 + f32::from(n) * 0.05).to_radians(),
            pitch: 0.0,
            shape: 1.6,
            far: 420.0,
        };
        soft.paint(&scene, &Moving::default(), &camera, &lights);
        // Only the castle's roof.
        let lines = soft.picture.as_chunks::<{ WIDE * 4 }>().0;
        let roof = lines[20..46].iter();
        roof.flat_map(|l| l[60 * 4..240 * 4].to_vec()).collect()
    });
    let mut last: Vec<u8> = pictures.next().unwrap();
    let mut most = 0.0f32;
    for now in pictures {
        let sum: u32 = now
            .iter()
            .zip(&last)
            .map(|(a, b)| u32::from(a.abs_diff(*b)))
            .sum();
        // A quarter of the numbers are always 255.
        most = most.max(sum as f32 / (now.len() * 3 / 4) as f32);
        last = now;
    }
    // With one texel for every dot it was 5.
    assert!(most < 3.0, "a dot changes by {most} of 255");
}
