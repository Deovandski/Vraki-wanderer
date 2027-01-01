//! Turns a little on the spot, and looks at whether the pattern of a roof stays where it is.

use crate::files::Files;
use land::Around;
use look::{Beyond, Camera, Light, Lights, Moving, Scene};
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
            quality: look::Quality::USUAL,
        };
        soft.paint(
            &scene,
            &Moving::default(),
            &camera,
            &lights,
            &Beyond::default(),
        );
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

/// Nor over the hills, where the ground is slanted.
#[test]
fn no_bands_crawl_over_the_land_either() {
    const WIDE: usize = 320;
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../atlas");
    let files = Files::open(&folder).unwrap();
    let scene = Scene::new(files.raise("old-fuhrair").unwrap());
    let land = files.land().unwrap();
    let seat = land.seat("old-fuhrair").unwrap();
    let at = [-540.0, 1500.0];
    let mut around = Around::default();
    around.keep(&land, files.scenery(), seat.there(at), 420.0, usize::MAX);
    let up = land.height(files.scenery(), seat.there(at)) - seat.level;
    let mut soft = Soft::new(WIDE);
    let lights = Lights {
        street: Light::indoors(),
        rooms: Light::indoors(),
    };
    let mut pictures = (0..12u8).map(|n| {
        let camera = Camera {
            eye: [at[0] as f32, up as f32 + 1.7, at[1] as f32],
            yaw: (180.0 + f32::from(n) * 0.05).to_radians(),
            pitch: 0.0,
            shape: 1.6,
            far: 420.0,
            quality: look::Quality::USUAL,
        };
        let beyond = Beyond::new(&land, &around, seat, None);
        soft.paint(&scene, &Moving::default(), &camera, &lights, &beyond);
        // The hills in the distance.
        let lines = soft.picture.as_chunks::<{ WIDE * 4 }>().0;
        lines[55..104].iter().flatten().copied().collect()
    });
    let mut last: Vec<u8> = pictures.next().unwrap();
    let mut most = 0.0f32;
    for now in pictures {
        let pairs = now.iter().zip(&last);
        let sum: u32 = pairs.map(|(a, b)| u32::from(a.abs_diff(*b))).sum();
        most = most.max(sum as f32 / (now.len() * 3 / 4) as f32);
        last = now;
    }
    // With one spot of the pattern for every dot it was 1.1.
    assert!(most < 0.8, "a dot changes by {most} of 255");
}
