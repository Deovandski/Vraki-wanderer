//! Pictures of a town, painted without a graphics card.

use crate::files::Files;
use atlas::{Season, Sort, Turn, Wind};
use land::Around;
use look::{
    Air, Beyond, Camera, Dress, LINES, Light, Mesh, Moving, Myself, Ridden, Scene, Watching,
};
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

/// Before the door of a house, in the street or in its room, looking at it.
fn at_the_door(town: &town::Town, id: &str, side: usize) -> Option<([f32; 2], f32)> {
    let door = town.doors.iter().find(|d| town.rooms[d.room].id == id)?;
    let (at, yaw) = door.sides[side].stand;
    Some((at, yaw + std::f32::consts::PI))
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
        // `benti/<n>`: before the Benti that is the nearest to where a walk begins, or the next one, or AROUND it.
        From::Door(door) if door.starts_with("benti/") => {
            let n: usize = door[6..].parse().map_err(|_| "which Benti?")?;
            let from = town.start.0;
            let [seconds, hour] = [env_or("SECONDS", 0.0), env_or("HOUR", 12.0)];
            let mut all = town.animals(from, 70.0, seconds.into(), hour);
            all.retain(|b| b.animal == town::Animal::Benti);
            let off = |b: &town::Beast| (b.at[0] - from[0]).hypot(b.at[1] - from[1]);
            all.sort_by(|a, b| off(a).total_cmp(&off(b)));
            let b = all.get(n).ok_or(format!("{id} has no Benti {n} now"))?;
            println!("a Benti at {b:?}");
            let (s, c) = env_or("AROUND", 0.0).to_radians().sin_cos();
            let way = [b.way[0] * c - b.way[1] * s, b.way[0] * s + b.way[1] * c];
            let near = env_or("NEAR", 0.6);
            (
                [0, 1].map(|k| b.at[k] + way[k] * near),
                (-way[0]).atan2(way[1]),
            )
        }
        From::Door(door) => town
            .visit(door)
            .or_else(|| town.arrive(door))
            .or_else(|| town.enter(door.strip_suffix("/inside")?))
            .or_else(|| at_the_door(&town, door.strip_suffix("/door")?, 0))
            .or_else(|| at_the_door(&town, door.strip_suffix("/way-out")?, 1))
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
    // HOME_FLOOR opens the home that is the nearest, and looks into it from the street with 0, or into the floor with this
    // number: from as far to its right and its back as ACROSS and ALONG say, -1 to 1, and TURN degrees away from its back.
    let (mut town, mut x, mut z, mut yaw) = (town, x, z, yaw);
    if let Ok(Ok(floor)) = std::env::var("HOME_FLOOR").map(|v| v.parse::<usize>()) {
        let far = |t: &town::Thing| (t.x - x).hypot(t.z - z);
        let homes = (0..town.things.len()).filter(|n| town.home_at(&town.things[*n]));
        let home = homes.min_by(|a, b| far(&town.things[*a]).total_cmp(&far(&town.things[*b])));
        let door = town.open_home(home.ok_or("no home is there")?);
        let door = town.doors[door.ok_or("it doesn't open")?].clone();
        town.open_all();
        yaw = door.into[0].atan2(-door.into[1]) + env("TURN", 0.0).to_radians();
        [x, z] = door.sides[0].at;
        [x, z] = if floor == 0 {
            let far = env("ALONG", -3.0);
            [x + door.into[0] * far, z + door.into[1] * far]
        } else {
            let room = town.rooms.get(door.room + floor - 1);
            let t = room.ok_or("it has fewer floors")?.floor();
            let (into, right) = (door.into, [-door.into[1], door.into[0]]);
            let half = |way: town::V2| {
                let (s, c) = t.turn.sin_cos();
                let [u, v] = [way[0] * c + way[1] * s, way[1] * c - way[0] * s];
                (u * t.w / 2.0).hypot(v * t.d / 2.0)
            };
            let [a, b] = [
                env("ACROSS", 0.0) * half(right),
                env("ALONG", -0.8) * half(into),
            ];
            [
                t.x + right[0] * a + into[0] * b,
                t.z + right[1] * a + into[1] * b,
            ]
        };
    }
    // OUTLINE names the file that `inspect pack` wrote of the land. Then the land is around the town, as in the walk.
    let land = match std::env::var("OUTLINE") {
        Ok(_) => Some(files.land()?),
        Err(_) => None,
    };
    let seat = land.as_ref().and_then(|l| l.seat(id));
    let seat = seat.filter(|s| !s.site.sealed());
    let there = seat.map(|s| s.there([x, z].map(f64::from)));
    let outside = seat.zip(there).filter(|(s, at)| s.off(*at) > 0.0);
    // Nobody flies inside a mountain, so whoever does is over it.
    let flies = std::env::var("WINGA").is_ok();
    let inside = town.ground.index(x, z).is_some() && town.under_the_mountain([x, z]);
    let outside = outside.filter(|_| flies || !inside);
    // On a step, whoever comes from as high as UP says.
    let up = match (&land, outside) {
        (Some(land), Some((seat, at))) => (land.height(files.scenery(), at) - seat.level) as f32,
        _ => town.height([x, z]) + town.step([x, z], env("UP", 0.0)) + town.rise([x, z]),
    };
    let looks_down =
        outside.is_none() && town.height([x, z]) + town.step([x, z], env("UP", 0.0)) > 0.0;
    town.out = outside.is_some() || town.cave && town.before_the_mountain([x, z]);
    let here = [x, z];
    let [x, z] = town.sees_from([x, z].map(f64::from)).map(|v| v as f32);
    let mut camera = Camera {
        eye: [x, up + env("EYE", 1.7), z],
        yaw,
        pitch: env("PITCH", if looks_down { -0.35 } else { 0.0 }),
        shape: WIDTH as f32 / LINES as f32,
        far: env("FAR", if looks_down { 840.0 } else { 420.0 }),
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
        camera.eye[1] = up + high + wings.seat as f32;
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
    // OPEN says how much of a second ago somebody opened the door that one looks at.
    if let Ok(Ok(ago)) = std::env::var("OPEN").map(|v| v.parse::<f32>()) {
        let door = town.door_before(here, yaw).ok_or("no door is there")?;
        town.use_door(door, here);
        town.swing(here, ago);
    }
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
    let light = Light::of(&sky, &over, &air, day);
    scene.dark = light.night > 0.5;
    let lights = if ridden.is_none() && scene.town.under_the_mountain(here) {
        Light::cave().with_rooms()
    } else {
        light.with_rooms()
    };
    // Summer, as the Atlas's own pictures, unless SEASON names another one. SNOW says how white it is.
    let name = std::env::var("SEASON").unwrap_or("summer".into());
    let season = Season::ALL.into_iter().find(|s| s.name() == name);
    let season = season.ok_or(format!("there is no season called {name}"))?;
    let snow = f64::from(env("SNOW", 0.0));
    let dress = Dress::of(Turn::whole(season), snow, &files.look(id));
    soft.wear(&dress, &dress.textures());
    let seconds = f64::from(env("SECONDS", 0.0));
    let hour = env("HOUR", 12.0);
    let own = scene.town.room_around(camera.eye).is_some();
    let (out, mut rooms) = scene.beyond_the_doors(&camera);
    let out = if own { out } else { Some(here) };
    rooms.extend(own.then_some(here));
    let see = Watching {
        camera: &camera,
        bodies: &scene.bodies,
    };
    let within = |at: town::V2| scene.town.people(at, 160.0, seconds, hour);
    let inside: Vec<town::Person> = rooms.into_iter().flat_map(within).collect();
    let mut moving = Moving {
        street: Mesh::default(),
        rooms: Mesh::of_people(&inside, &see),
    };
    if let Some(at) = out {
        let mut people = scene.town.people(at, 160.0, seconds, hour);
        let mut beasts = scene.town.animals(at, 160.0, seconds, hour);
        if season == Season::Winter {
            people.extend(scene.town.with_roundies(at, 160.0, hour));
            beasts.extend(scene.town.roundies(at, 160.0, seconds));
        }
        moving.street = Mesh::of_people(&people, &see);
        let street = &mut moving.street;
        street.swarming(&scene.town.stings(at, 160.0, seconds, hour), [x, z]);
        street.beasts(&beasts, [x, z]);
        street.boats(&scene.town.boats(at, 400.0, seconds), [x, z]);
        let summer = season == Season::Summer;
        street.bathing(&scene.town.bathers(at, 160.0, hour, summer), &see);
        street.watching(&scene.town.crowd(at, 160.0, hour), &see);
        if let Some(line) = scene.town.line() {
            let riders = scene.town.riders(seconds, hour);
            street.zip_line(line, &riders, camera.eye, camera.far);
        }
        scene.rising(street, &camera, air.wind, seconds);
        street.on_hills(&scene.town);
        scene.falling(street, &air, &camera, seconds);
    }
    let mut leaves = Moving::default();
    for (people, up) in scene.beyond_the_well(camera.eye, 160.0, seconds, hour) {
        leaves.rooms.higher(Mesh::of_people(&people, &see), up);
    }
    scene.doors(&mut leaves, &camera);
    moving.rooms.corners.append(&mut leaves.rooms.corners);
    moving.rooms.on_hills(&scene.town);
    leaves.street.on_hills(&scene.town);
    moving.street.corners.append(&mut leaves.street.corners);
    if let Some(me) = &me {
        let mine = if own {
            &mut moving.rooms
        } else {
            &mut moving.street
        };
        mine.myself(me, Some(&steed), &camera);
    }
    let mut around = Around::default();
    let mut other = None;
    if let (Some(land), Some(at)) = (&land, there) {
        let far = f64::from(camera.far);
        let started = Instant::now();
        around.keep(land, files.scenery(), at, far, usize::MAX);
        println!(
            "{} pieces of land in {:.1} ms",
            around.len(),
            started.elapsed().as_secs_f32() * 1000.0
        );
        let next = land.seats().iter().filter(|s| s.site.id != id);
        let next = next.filter(|s| !s.site.sealed() && s.off(at) < far);
        let next = next.min_by(|a, b| a.off(at).total_cmp(&b.off(at)));
        other = next
            .map(|s| files.raise(&s.site.id))
            .transpose()?
            .map(Scene::new);
    }
    let seat = seat.filter(|_| !scene.town.under_the_mountain(here));
    let beyond = match (&land, seat) {
        (Some(land), Some(seat)) => Beyond::new(land, &around, seat, other.as_ref()),
        _ => Beyond::default(),
    };
    soft.paint(&scene, &moving, &camera, &lights, &beyond);
    let started = Instant::now();
    soft.paint(&scene, &moving, &camera, &lights, &beyond);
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
