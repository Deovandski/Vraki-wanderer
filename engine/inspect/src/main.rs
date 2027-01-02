//! The engine on a command line.
//!
//! ```sh
//! inspect check <atlas>                                  raise every town, say what is wrong with each
//! inspect picture <atlas> <town> <file.png> [x z yaw]    paint a town, from its start or from a spot in it
//! inspect picture <atlas> <town> <file.png> <view> [x y yaw]   from a spot of a plan, such as sanbi-castle-1, in its units
//! inspect picture <atlas> <town> <file.png> <door>       from a road, by the place it leads to, or from a building's door;
//!                                                        with `/inside` after the building's id, from inside it
//!                                                        with `/door` or `/way-out`, right before its door
//! inspect land <atlas> <file.png> [x z metres]            the land from above: all of it, or so many metres around a spot
//! inspect copy <clone> <atlas>                           bring this repository's copy of the Atlas up to date
//! inspect facts <atlas> <file.json>                      what this engine adds to the Atlas at its named places
//! inspect pack <atlas> <folder>                          the files the website needs, with a list of the places
//! ```

use files::Files;
use std::path::Path;
use std::process::ExitCode;

#[cfg(test)]
mod bands;
mod check;
mod copy;
#[cfg(test)]
mod distance;
#[cfg(test)]
mod doorways;
mod facts;
mod files;
mod findings;
#[cfg(test)]
mod hearing;
#[cfg(test)]
mod hills;
#[cfg(test)]
mod homes;
#[cfg(test)]
mod indoors;
mod land_map;
#[cfg(test)]
mod models;
#[cfg(test)]
mod out;
mod pack;
mod picture;
#[cfg(test)]
mod stairs;
mod unread;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = match words[..] {
        ["check", folder] => Files::open(Path::new(folder)).and_then(|f| check::tell(&f)),
        ["copy", from, to] => copy::copy(Path::new(from), Path::new(to)),
        ["land", folder, file] => land_map::whole(Path::new(folder), file),
        ["land", folder, file, x, z, wide] => {
            numbers([x, z, wide]).and_then(|spot| land_map::part(Path::new(folder), file, spot))
        }
        ["facts", folder, out] => facts::tell(Path::new(folder), Path::new(out)),
        ["pack", from, to] => pack::pack(Path::new(from), Path::new(to)),
        ["picture", folder, id, file] => {
            picture::paint(Path::new(folder), id, file, picture::From::Start)
        }
        ["picture", folder, id, file, door] => {
            picture::paint(Path::new(folder), id, file, picture::From::Door(door))
        }
        ["picture", folder, id, file, x, z, yaw] => numbers([x, z, yaw]).and_then(|spot| {
            picture::paint(Path::new(folder), id, file, picture::From::Spot(spot))
        }),
        ["picture", folder, id, file, view, x, y, yaw] => numbers([x, y, yaw]).and_then(|spot| {
            picture::paint(Path::new(folder), id, file, picture::From::View(view, spot))
        }),
        _ => Err(
            "usage: inspect check|picture|copy|facts|pack …, see engine/inspect/src/main.rs".into(),
        ),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn numbers(words: [&str; 3]) -> Result<[f32; 3], String> {
    let mut out = [0.0; 3];
    for (o, w) in out.iter_mut().zip(words) {
        *o = w.parse().map_err(|_| format!("{w} is not a number"))?;
    }
    Ok(out)
}
