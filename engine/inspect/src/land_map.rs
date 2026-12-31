//! The land from above, to see how it comes out.

use crate::files::Files;
use land::Land;
use std::fs::File;
use std::io::BufWriter;
use std::path::Path;
use std::time::Instant;

const WIDTH: usize = 900;

/// All of it.
pub fn whole(folder: &Path, file: &str) -> Result<(), String> {
    let files = Files::open(folder)?;
    let world = files.world()?;
    let metres = world.size[0] * land::SCALE;
    let high = (WIDTH as f64 * world.size[1] / world.size[0]) as usize;
    draw(&files, file, [0.0, 0.0], metres / WIDTH as f64, high)
}

/// So many metres around a spot.
pub fn part(folder: &Path, file: &str, [x, z, wide]: [f32; 3]) -> Result<(), String> {
    let files = Files::open(folder)?;
    let from = [x, z].map(|v| f64::from(v - wide / 2.0));
    draw(&files, file, from, f64::from(wide) / WIDTH as f64, WIDTH)
}

fn draw(files: &Files, file: &str, from: [f64; 2], step: f64, high: usize) -> Result<(), String> {
    let started = Instant::now();
    let land = files.land()?;
    let scenery = files.scenery();
    println!(
        "{} towns, {} ways, {} bridges, the longest of {:.0} m, ready in {} ms",
        land.seats().len(),
        land.ways().len(),
        land.ways().iter().map(|w| w.bridges.len()).sum::<usize>(),
        (land.ways().iter().flat_map(|w| &w.bridges)).fold(0.0, |m: f64, b| m.max(b[1] - b[0])),
        started.elapsed().as_millis()
    );
    let started = Instant::now();
    let mut picture = vec![0u8; WIDTH * high * 3];
    let rows = picture.chunks_mut(WIDTH * 3).enumerate();
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    let rows = std::sync::Mutex::new(rows);
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                loop {
                    let next = rows.lock().expect("no thread stops here").next();
                    let Some((j, row)) = next else { break };
                    line(&land, scenery, row, from, step, j);
                }
            });
        }
    });
    println!("{file}: drawn in {} ms", started.elapsed().as_millis());
    save(file, &picture, high).map_err(|e| format!("{file}: {e}"))
}

fn line(
    land: &Land,
    scenery: &atlas::Scenery,
    row: &mut [u8],
    from: [f64; 2],
    step: f64,
    j: usize,
) {
    for (i, pixel) in row.as_chunks_mut::<3>().0.iter_mut().enumerate() {
        let at = [
            from[0] + (i as f64 + 0.5) * step,
            from[1] + (j as f64 + 0.5) * step,
        ];
        let c = look::palette::rgb(look::palette::ground(land.kind(scenery, at))[0]);
        let e = step.max(6.0);
        let rise = land.height(scenery, at) - land.height(scenery, [at[0] + e, at[1] + e]);
        let mut shade = (1.0 - rise / e * 1.2).clamp(0.55, 1.3) as f32;
        let inside = land.nearest(at).is_some_and(|n| n.1 < 0.0);
        if inside {
            shade = 1.15;
        }
        *pixel = c.map(|v| (v * shade * 255.0).min(255.0) as u8);
        if inside {
            pixel[0] = pixel[0].saturating_add(40);
        }
    }
}

fn save(file: &str, picture: &[u8], high: usize) -> Result<(), Box<dyn std::error::Error>> {
    let out = BufWriter::new(File::create(file)?);
    let mut png = png::Encoder::new(out, WIDTH as u32, high as u32);
    png.set_color(png::ColorType::Rgb);
    png.write_header()?.write_image_data(picture)?;
    Ok(())
}
