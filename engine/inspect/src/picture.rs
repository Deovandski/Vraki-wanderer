//! Pictures of a town, painted without a graphics card.

use crate::files::Files;
use look::{Camera, LINES, Light, Scene};
use soft::Soft;
use std::fs::File;
use std::io::BufWriter;
use std::path::Path;
use std::time::Instant;

const WIDTH: usize = 320;
/// How many times larger the file is than the picture.
const TIMES: usize = 3;

/// Where a picture is taken.
pub enum From<'a> {
    Start,
    Door(&'a str),
    /// Metres east and south, and degrees.
    Spot([f32; 3]),
}

/// Paints one town into a file.
pub fn paint(folder: &Path, id: &str, file: &str, from: From) -> Result<(), String> {
    let town = Files::open(folder)?.raise(id)?;
    let ([x, z], yaw) = match from {
        From::Start => town.start,
        From::Door(door) => town
            .arrive(door)
            .ok_or(format!("{id} has no way in by {door}"))?,
        From::Spot([x, z, yaw]) => ([x, z], yaw.to_radians()),
    };
    let env = |name: &str, usual: f32| {
        std::env::var(name)
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(usual)
    };
    let camera = Camera {
        eye: [x, env("EYE", 1.7), z],
        yaw,
        pitch: env("PITCH", 0.0),
        shape: WIDTH as f32 / LINES as f32,
        far: env("FAR", 420.0),
    };
    let scene = Scene::new(town);
    let mut soft = Soft::new(WIDTH);
    let light = Light::at(env("HOUR", 12.0));
    soft.paint(&scene, &camera, &light);
    let started = Instant::now();
    soft.paint(&scene, &camera, &light);
    println!(
        "{file}: {id} from {x:.0}, {z:.0}, {} triangles in sight, painted in {:.1} ms",
        soft.triangles,
        started.elapsed().as_secs_f32() * 1000.0
    );
    write(file, &soft.picture).map_err(|e| format!("{file}: {e}"))
}

fn write(file: &str, picture: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    let mut large = Vec::with_capacity(picture.len() * TIMES * TIMES);
    for line in picture.as_chunks::<{ WIDTH * 4 }>().0 {
        for _ in 0..TIMES {
            for pixel in line.as_chunks::<4>().0 {
                for _ in 0..TIMES {
                    large.extend(&pixel[..3]);
                }
            }
        }
    }
    let out = BufWriter::new(File::create(file)?);
    let mut png = png::Encoder::new(out, (WIDTH * TIMES) as u32, (LINES * TIMES) as u32);
    png.set_color(png::ColorType::Rgb);
    png.write_header()?.write_image_data(&large)?;
    Ok(())
}
