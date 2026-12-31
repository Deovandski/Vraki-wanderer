//! Pictures of a town, painted without a graphics card.

use crate::files::Files;
use atlas::{Season, Sort, Turn, Wind};
use look::{Air, Camera, Dress, LINES, Light, Mesh, Myself, Ridden, Scene, Watching};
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
    /// A view of the Atlas, a spot in its own units, and degrees.
    View(&'a str, [f32; 3]),
}

fn env_or(name: &str, usual: f32) -> f32 {
    let said = std::env::var(name).ok();
    said.and_then(|v| v.parse().ok()).unwrap_or(usual)
}

/// Paints one town into a file.
pub fn paint(folder: &Path, id: &str, file: &str, from: From) -> Result<(), String> {
    let files = Files::open(folder)?;
    let mut town = files.raise(id)?;
    // MONTH, from 0, is for those who are somewhere only for some days.
    town.date = [files.roster().year, env_or("MONTH", 0.0) as i32, 1];
    let ([x, z], yaw) = match from {
        From::Start => town.start,
        // `who/<id>`: before somebody with a name, a few steps away.
        From::Door(door) if door.starts_with("who/") => {
            let who = &door[4..];
            let [seconds, hour] = [env_or("SECONDS", 0.0), env_or("HOUR", 12.0)];
            town.face_to_face(who, seconds.into(), hour, env_or("NEAR", 1.4))
                .ok_or(format!("{who} isn't in {id} now"))?
        }
        From::Door(door) => town
            .visit(door)
            .or_else(|| town.arrive(door))
            .or_else(|| town.enter(door.strip_suffix("/inside")?))
            .ok_or(format!("{id} has no way in by {door}"))?,
        From::Spot([x, z, yaw]) => ([x, z], yaw.to_radians()),
        From::View(view, [x, y, yaw]) => {
            let pin = town::Pin {
                view: view.into(),
                room: None,
                at: [x, y].map(f64::from),
            };
            let at = town.unpin(&pin).ok_or(format!("{id} has no {view}"))?;
            (at, yaw.to_radians())
        }
    };
    let env = env_or;
    // On a step, whoever comes from as high as UP says.
    let up = town.height([x, z]) + town.step([x, z], env("UP", 0.0));
    let here = [x, z];
    let [x, z] = town.sees_from([x, z].map(f64::from)).map(|v| v as f32);
    let mut camera = Camera {
        eye: [x, up + env("EYE", 1.7), z],
        yaw,
        pitch: env("PITCH", if up > 0.0 { -0.35 } else { 0.0 }),
        shape: WIDTH as f32 / LINES as f32,
        far: env("FAR", if up > 0.0 { 840.0 } else { 420.0 }),
    };
    // RIDE says how many seconds somebody has been on the zip line.
    let ride = std::env::var("RIDE").ok().and_then(|v| v.parse().ok());
    if let Some(on) = ride.and_then(|since| town.line()?.at(since)) {
        camera.eye = [on[0], on[1] - 1.0, on[2]];
    }
    // ME shows one's own hands and feet, that many steps into the walk. WINGA is how high one is on a Big Winga, BEAT how
    // far its wings are in their beat, and HEADING how many degrees it points away from where one looks.
    let me = std::env::var("ME").ok().and_then(|v| v.parse().ok());
    let steed = files.steed()?;
    let ridden = std::env::var("WINGA").ok().and_then(|v| v.parse().ok());
    if let Some(high) = ridden {
        let wings = walk::Wings::of(&steed).ok_or("the Atlas doesn't say how it flies")?;
        camera.eye[1] = high + wings.seat as f32;
        camera.far = look::far(camera.eye[1], 420.0);
    }
    let me = (me.is_some() || ridden.is_some()).then(|| Myself {
        steps: me.unwrap_or(0.0),
        pace: 1.0,
        ridden: ridden.map(|high: f32| Ridden {
            heading: yaw + env("HEADING", 0.0).to_radians(),
            beat: env("BEAT", 0.1),
            effort: env("EFFORT", 0.7),
            spread: if high > 0.0 { 1.0 } else { 0.0 },
        }),
    });
    let [x, _, z] = camera.eye;
    let plan = town.plan;
    let mut scene = Scene::new(town);
    scene.town.today = env("DAY", 0.0) as i64;
    scene.meet(&files.bodies());
    let mut soft = Soft::new(WIDTH);
    // The night of a full moon, unless DAYS says how many days later.
    let sky = files.sky()?;
    let per_pixel = files.world()?.metres_per_pixel();
    let day = sky.full_moon + f64::from(env("DAYS", 0.0) + env("HOUR", 12.0) / 24.0);
    // A clear day, unless WEATHER names another one.
    let air = match std::env::var("WEATHER") {
        Ok(word) => Sort::ALL
            .into_iter()
            .find(|s| s.name() == word)
            .map(|s| Air::of(s, false))
            .ok_or(format!("there is no weather called {word}"))?,
        Err(_) => Air::CLEAR,
    };
    // No wind, unless EAST and SOUTH say how many km/h it goes that way.
    let air = air.blown(Wind {
        east: f64::from(env("EAST", 0.0)),
        south: f64::from(env("SOUTH", 0.0)),
    });
    camera.far *= air.far;
    let over = sky.over(day, plan.on_map(f64::from(x), f64::from(z), per_pixel));
    let mut light = Light::of(&sky, &over, &air, day);
    scene.dark = light.night > 0.5;
    if ridden.is_none() && scene.town.indoors(here) {
        let room = scene.town.room_around(camera.eye).is_some();
        light = if room {
            Light::indoors()
        } else {
            Light::cave()
        };
    }
    // Summer, as the Atlas's own pictures, unless SEASON names another one. SNOW says how white it is.
    let name = std::env::var("SEASON").unwrap_or("summer".into());
    let season = Season::ALL.into_iter().find(|s| s.name() == name);
    let season = season.ok_or(format!("there is no season called {name}"))?;
    let snow = f64::from(env("SNOW", 0.0));
    let dress = Dress::of(Turn::whole(season), snow, &files.look(id));
    soft.wear(&dress, &dress.textures());
    let seconds = f64::from(env("SECONDS", 0.0));
    let mut people = scene.town.people(here, 160.0, seconds, env("HOUR", 12.0));
    let mut beasts = scene.town.animals(here, 160.0, seconds, env("HOUR", 12.0));
    if season == Season::Winter {
        people.extend(scene.town.with_roundies(here, 160.0, env("HOUR", 12.0)));
        beasts.extend(scene.town.roundies(here, 160.0, seconds));
    }
    let see = Watching {
        camera: &camera,
        bodies: &scene.bodies,
    };
    let mut moving = Mesh::of_people(&people, &see);
    let stings = scene.town.stings(here, 160.0, seconds, env("HOUR", 12.0));
    moving.swarming(&stings, [x, z]);
    moving.beasts(&beasts, [x, z]);
    moving.boats(&scene.town.boats(here, 400.0, seconds), [x, z]);
    let summer = season == Season::Summer;
    let bathers = scene.town.bathers(here, 160.0, env("HOUR", 12.0), summer);
    moving.bathing(&bathers, &see);
    moving.watching(&scene.town.crowd(here, 160.0, env("HOUR", 12.0)), &see);
    if let Some(line) = scene.town.line() {
        let riders = scene.town.riders(seconds, env("HOUR", 12.0));
        moving.zip_line(line, &riders, camera.eye, camera.far);
    }
    scene.rising(&mut moving, &camera, air.wind, seconds);
    for (people, up) in scene.beyond_the_well(camera.eye, 160.0, seconds, env("HOUR", 12.0)) {
        moving.higher(Mesh::of_people(&people, &see), up);
    }
    scene.swing(camera.eye, 1.0);
    moving.doors(&scene);
    moving.falling(&air, camera.eye, seconds);
    if let Some(me) = &me {
        moving.myself(me, Some(&steed), &camera);
    }
    soft.paint(&scene, &moving, &camera, &light);
    let started = Instant::now();
    soft.paint(&scene, &moving, &camera, &light);
    println!(
        "{file}: {id} from {x:.0}, {z:.0}, {:.0} degrees, {} triangles in sight, painted in {:.1} ms",
        yaw.to_degrees(),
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
