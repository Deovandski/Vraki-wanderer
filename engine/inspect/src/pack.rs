//! Packs the Atlas's files for the website: the same files under the same names, a list of the places, and how many days
//! it is from each to each, and what is wrong with the maps.

use crate::check::{Raised, every};
use crate::files::{Files, MADE};
use crate::findings;
use atlas::Listed;
use land::Site;
use roads::Roads;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::iter::once;
use std::path::Path;

/// Where the people of each town are.
const PEOPLE: &str = "people/towns";

pub fn pack(atlas: &Path, to: &Path) -> Result<(), String> {
    let files = Files::open(atlas)?;
    let world = files.world()?;
    let text = files.text("version.json")?;
    let version: Value = serde_json::from_str(&text).map_err(|e| format!("version.json: {e}"))?;
    let towns = every(&files, |id, r| {
        let on_map = world
            .places
            .iter()
            .chain(&world.unnamed)
            .find(|p| p.id == id);
        let picture = atlas.join(format!("views/pixel/{id}.png")).exists();
        let mut place = place(id, &r, on_map, picture);
        let models = models(&files, &r);
        if !models.is_empty() {
            place["models"] = json!(models);
        }
        let outfits = r.town.iter().flat_map(|t| &t.outfits);
        let ids: BTreeSet<&String> = outfits.flat_map(|o| o.models()).collect();
        let folk: Vec<&Listed> = ids
            .into_iter()
            .filter_map(|id| files.index().of(id))
            .collect();
        if !folk.is_empty() {
            place["folk"] = json!(folk);
        }
        if r.town.as_ref().is_ok_and(|t| !t.named.is_empty()) {
            place["people"] = json!(true);
        }
        let site = r.ready().then(|| r.town.as_ref().ok().map(Site::of));
        (place, findings::see(id, &r), site.flatten())
    })?;
    let (mut places, mut seen) = (BTreeMap::new(), BTreeMap::new());
    let mut sites = vec![];
    for (id, (place, found, site)) in towns {
        sites.extend(site);
        places.insert(id.clone(), place);
        seen.insert(id, found);
    }
    if to.exists() {
        fs::remove_dir_all(to).map_err(|e| format!("{}: {e}", to.display()))?;
    }
    for (id, place) in &places {
        if place["ready"] == true {
            for name in [
                format!("drafts/layouts/{id}.json"),
                format!("views/{id}.json"),
                format!("views/pixel/{id}.png"),
            ] {
                carry(atlas, to, &name)?;
            }
        }
    }
    for m in &files.index().models {
        for file in once(&m.file).chain(m.light.as_ref().map(|l| &l.file)) {
            carry(atlas, to, &format!("{MADE}/{file}"))?;
        }
    }
    for (id, place) in &places {
        if place["ready"] == true {
            let homes = files.folk().places.iter();
            let within = homes.filter(|h| h.within.as_ref() == Some(id));
            let here: Vec<&str> = once(id.as_str())
                .chain(within.map(|h| h.id.as_str()))
                .collect();
            let roster = files.roster().of(&here);
            if place["people"] == true {
                let folder = to.join(PEOPLE);
                fs::create_dir_all(&folder).map_err(|e| format!("{PEOPLE}: {e}"))?;
                write(&folder, &format!("{id}.json"), &json!(roster))?;
            }
        }
    }
    for file in files.list("people/profiles") {
        carry(atlas, to, &file)?;
    }
    carry(atlas, to, "drafts/scenery.json")?;
    carry(atlas, to, "drafts/pixel.json")?;
    carry(atlas, to, "world/waypoints.json")?;
    let ready: Vec<&String> = places
        .iter()
        .filter(|(_, p)| p["ready"] == true)
        .map(|(id, _)| id)
        .collect();
    let roads = Roads::new(&world, &files.paths()?, &files.travel_rules()?);
    let days: Vec<Vec<u32>> = ready
        .iter()
        .map(|from| {
            let days = roads.days_from(from);
            ready
                .iter()
                .map(|to| days.get(to.as_str()).copied().unwrap_or(0))
                .collect()
        })
        .collect();
    write(to, "days.json", &json!({ "places": ready, "days": days }))?;
    let zones = files.zones()?;
    let spots: BTreeMap<&str, _> = world
        .places
        .iter()
        .chain(&world.unnamed)
        .map(|p| (p.id.as_str(), json!([[p.x, p.y], zones.at([p.x, p.y])])))
        .collect();
    let country = json!({
        "weathers": files.weathers()?,
        "ground": files.ground()?,
        "spots": spots,
        "seasons": files.seasons()?,
        "sky": files.sky()?,
        "calendar": files.calendar()?,
        "year": files.roster().year,
        "names": world.names(),
        "sides": files.sides(),
        "crowd": files.crowd(),
        "houses": files.houses(),
        "homes": files.homes(),
        "shops": files.shops(),
        "things": files.things(),
        "rows": files.rows(),
        "creatures": files.creatures(),
        "folk": files.folk(),
        "faces": files.faces(),
        "steep": files.steep(),
        "metres_per_pixel": world.metres_per_pixel(),
    });
    write(to, "country.json", &country)?;
    write(to, "heights.json", &json!(files.heights()?))?;
    // The land between the towns: where each lies, what is at its edge, and the roads.
    write(to, "land.json", &json!(files.outline_of(sites)?))?;
    write(
        to,
        "findings.json",
        &findings::all(seen, &world.names(), &world.off_the_map()),
    )?;
    let ready = ready.len();
    let index = json!({
        "atlas": { "repo": version["repo"], "commit": version["commit"], "date": version["date"] },
        "map": { "size": world.size },
        "ride": ride(&files)?,
        "places": places.into_values().collect::<Vec<_>>(),
    });
    fs::write(to.join("places.json"), index.to_string())
        .map_err(|e| format!("places.json: {e}"))?;
    println!("{ready} towns are packed");
    Ok(())
}

fn place(id: &str, r: &Raised, on_map: Option<&atlas::MapPlace>, picture: bool) -> Value {
    let mut out = json!({ "id": id, "ready": r.ready() });
    if let Some(p) = on_map {
        out["name"] = json!(p.name);
        out["kind"] = json!(p.kind);
        out["at"] = json!([p.x, p.y]);
    }
    match &r.town {
        Ok(t) if r.ready() => {
            out["picture"] = json!(picture);
            let leads: Vec<&String> = t.exits.iter().flat_map(|e| &e.leads).collect();
            out["leads"] = json!(leads);
        }
        _ => out["why"] = json!(r.why_not()),
    }
    out
}

/// The Atlas's models that a town needs, as its index has them.
fn models<'a>(files: &'a Files, r: &Raised) -> Vec<&'a Listed> {
    let models = r.town.iter().flat_map(|t| &t.models);
    let ids: BTreeSet<&str> = models.map(|m| m.shape.id.as_str()).collect();
    ids.iter().filter_map(|id| files.index().of(id)).collect()
}

/// The models that somebody needs to ride.
fn ride(files: &Files) -> Result<Vec<&Listed>, String> {
    let steed = files.steed()?;
    let shapes = [&steed.model, &steed.gear];
    Ok(shapes
        .into_iter()
        .filter_map(|s| files.index().of(&s.id))
        .collect())
}

fn write(to: &Path, name: &str, what: &Value) -> Result<(), String> {
    fs::write(to.join(name), what.to_string()).map_err(|e| format!("{name}: {e}"))
}

/// Copies one file, if there is one.
fn carry(from: &Path, to: &Path, name: &str) -> Result<(), String> {
    let (from, to) = (from.join(name), to.join(name));
    if !from.exists() {
        return Ok(());
    }
    fs::create_dir_all(to.parent().expect("a file is in a folder"))
        .and_then(|()| fs::copy(&from, &to))
        .map_err(|e| format!("{}: {e}", to.display()))?;
    Ok(())
}
