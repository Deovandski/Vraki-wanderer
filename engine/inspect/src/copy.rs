//! The daily copy: takes the files this engine reads out of a clone of the Atlas.
//!
//! It copies and never runs anything of the Atlas. A file that this engine can't read stops the whole copy, so what is
//! in `atlas/` always goes together and always works.

use crate::check::every;
use crate::files::Files;
use crate::unread::withhold;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::process::Command;

/// What is copied: a folder of the Atlas, and which files in it.
const WANTED: [(&str, Which); 16] = [
    (
        "models",
        Which::Named(&["houses.json", "homes.json", "creatures.json", "kinds.json"]),
    ),
    ("shops", Which::Named(&["shops.json"])),
    ("life", Which::Named(&["life.json"])),
    ("models/made", Which::Ending(".glb")),
    (
        "models/made",
        Which::Named(&[
            "index.json",
            "street-lamps.json",
            "folk.json",
            "roster.json",
        ]),
    ),
    ("models/places", Which::Ending(".json")),
    ("drafts/layouts", Which::Ending(".json")),
    (
        "drafts",
        Which::Named(&["scenery.json", "pixel.json", "sides.json"]),
    ),
    ("people/profiles", Which::Ending(".json")),
    ("daylight", Which::Named(&["daylight.json"])),
    // The examples are what this engine's own version of the steps is held to.
    (
        "weather",
        Which::Named(&["weather.json", "ground.json", "examples.json"]),
    ),
    ("elevation/made", Which::Named(&["elevation.json"])),
    ("seasons", Which::Named(&["seasons.json", "examples.json"])),
    ("views", Which::Ending(".json")),
    ("views/pixel", Which::Ending(".png")),
    (
        "world",
        Which::Named(&[
            "world-map.json",
            "paths.json",
            "travel.json",
            "calendar.json",
            "zones.json",
            "waypoints.json",
        ]),
    ),
];

enum Which {
    Ending(&'static str),
    Named(&'static [&'static str]),
}

type Copies = BTreeMap<String, Vec<u8>>;

/// Brings `to` up to date with the clone `from`, and prints what changed, in Markdown.
pub fn copy(from: &Path, to: &Path) -> Result<(), String> {
    let new = collect(from)?;
    if new.is_empty() {
        return Err(format!("{}: no file of the Atlas here", from.display()));
    }
    let old = if to.exists() {
        collect(to)?
    } else {
        Copies::new()
    };
    let changed: Vec<&String> = new.keys().filter(|k| old.get(*k) != new.get(*k)).collect();
    let gone: Vec<&String> = old.keys().filter(|k| !new.contains_key(*k)).collect();
    if changed.is_empty() && gone.is_empty() {
        println!("Nothing changed in Vraki Atlas.");
        return Ok(());
    }

    // Read before anything is written: a file nobody can read ends it here.
    let after = ready(from)?;
    // Only its towns: a copy from before this engine read some new file lacks that file.
    let before = if old.is_empty() {
        BTreeSet::new()
    } else {
        towns(&Files::open(to)?)?
    };

    for name in &changed {
        let path = to.join(name);
        let folder = path.parent().expect("a file is in a folder");
        fs::create_dir_all(folder)
            .and_then(|()| fs::write(&path, &new[*name]))
            .map_err(|e| format!("{}: {e}", path.display()))?;
    }
    for name in &gone {
        let path = to.join(name);
        fs::remove_file(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    let version = serde_json::json!({
        "_about": "Which version of Vraki Atlas the files in this folder are. Made by `inspect copy`; never edited by hand.",
        "repo": "https://github.com/Deovandski/vraki-atlas",
        "commit": git(from, "%H")?,
        "date": git(from, "%cs")?,
    });
    let text = serde_json::to_string_pretty(&version).expect("four words are JSON") + "\n";
    fs::write(to.join("version.json"), text).map_err(|e| format!("version.json: {e}"))?;

    list("New or changed", &changed);
    list("Gone", &gone);
    list(
        "Towns one can walk in now",
        &after.difference(&before).collect::<Vec<_>>(),
    );
    list(
        "**Towns one can't walk in any more**",
        &before.difference(&after).collect::<Vec<_>>(),
    );
    let files = Files::open(to)?;
    let unknown = files
        .houses()
        .unknown()
        .into_iter()
        .map(|id| format!("{id} (models/houses.json)"));
    let homes = files.homes().unknown().into_iter();
    let unknown = unknown.chain(homes.map(|id| format!("{id} (models/homes.json)")));
    let unknown: Vec<String> = unknown.collect();
    list(
        "Left out, because this engine doesn't know the words yet",
        &unknown.iter().collect::<Vec<_>>(),
    );
    println!("{} towns are ready.", after.len());
    Ok(())
}

fn collect(folder: &Path) -> Result<Copies, String> {
    let mut out = Copies::new();
    for (sub, which) in WANTED {
        let Ok(list) = fs::read_dir(folder.join(sub)) else {
            continue;
        };
        for file in list.filter_map(Result::ok) {
            let Ok(name) = file.file_name().into_string() else {
                continue;
            };
            let wanted = match which {
                Which::Ending(e) => name.ends_with(e),
                Which::Named(names) => names.contains(&name.as_str()),
            };
            // A link in the clone could lead anywhere on this computer, so only plain files count.
            if wanted && file.file_type().is_ok_and(|t| t.is_file()) {
                let bytes = fs::read(file.path()).map_err(|e| format!("{sub}/{name}: {e}"))?;
                out.insert(format!("{sub}/{name}"), bytes);
            }
        }
    }
    withhold(&mut out)?;
    Ok(out)
}

fn ready(folder: &Path) -> Result<BTreeSet<String>, String> {
    let files = Files::open(folder)?;
    files.world()?;
    files.paths()?;
    files.travel_rules()?;
    files.sky()?;
    files.calendar()?;
    files.weathers()?;
    files.ground()?;
    files.heights()?;
    files.zones()?;
    towns(&files)
}

fn towns(files: &Files) -> Result<BTreeSet<String>, String> {
    let all = every(files, |_, r| r.ready())?;
    Ok(all
        .into_iter()
        .filter_map(|(id, yes)| yes.then_some(id))
        .collect())
}

fn list(title: &str, names: &[&String]) {
    const MOST: usize = 40;
    if names.is_empty() {
        return;
    }
    println!("{title} ({}):\n", names.len());
    for n in names.iter().take(MOST) {
        println!("- `{n}`");
    }
    if names.len() > MOST {
        println!("- and {} more", names.len() - MOST);
    }
    println!();
}

fn git(folder: &Path, what: &str) -> Result<String, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(folder)
        .args(["log", "-1", &format!("--format={what}")])
        .output()
        .map_err(|e| format!("git: {e}"))?;
    let word = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if word.is_empty() {
        return Err(format!("{}: not a clone of the Atlas", folder.display()));
    }
    Ok(word)
}
