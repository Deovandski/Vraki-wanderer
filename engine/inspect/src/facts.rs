//! What this engine adds to the Atlas by itself: every thing that stands at a named place, or in one of its rooms, with
//! the Atlas's own ids, so that the Atlas can take over whatever is a fact about Vraki.
//!
//! What a town's own rules scatter (wild trees, lamps, houses without a name) is not in it, because no single one of
//! those is a fact. `docs/atlas/rules.json` has the rules.

use crate::check;
use crate::files::Files;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use town::{Room, SourceId, Stand, Thing, Town};

/// To a centimetre, or to a degree with `by` 1.
fn round(v: f32, by: f64) -> f64 {
    let whole = (f64::from(v) * by).round() / by;
    // No minus before a zero.
    whole + 0.0
}

/// Its name in the code, and what else the code says about it: `Cog { teeth: 10 }` is a `Cog` with `teeth: 10`.
fn kind(stand: Stand) -> (String, Option<String>) {
    let whole = match stand {
        Stand::Sight(s) => format!("{s:?}"),
        Stand::Furniture(f) => format!("{f:?}"),
        Stand::Piece(p) => format!("{:?}", p.kind),
        other => format!("{other:?}"),
    };
    let end = whole.find([' ', '(']).unwrap_or(whole.len());
    let more = whole[end..].trim_matches([' ', '{', '}', '(', ')']);
    // A building says its name twice.
    let more = more.strip_prefix("Building { ").unwrap_or(more);
    (
        whole[..end].into(),
        (!more.is_empty()).then(|| more.trim().into()),
    )
}

/// One thing, seen from another one: how far to the right of its middle and how far behind that it stands, for somebody
/// who looks at its front.
fn seen_from(t: &Thing, from: &Thing) -> Value {
    let (dx, dz) = (t.x - from.x, t.z - from.z);
    let (s, c) = from.turn.sin_cos();
    let (right, behind) = (-(dx * c + dz * s), dz * c - dx * s);
    let turn = (t.turn - from.turn).to_degrees().rem_euclid(360.0);
    let (name, more) = kind(t.stand);
    let size = [t.w, t.d, t.high].map(|v| round(v, 100.0));
    let mut one = json!({
        "kind": name,
        "at": [round(right, 100.0), round(behind, 100.0)],
        "turn": round(turn, 1.0) % 360.0,
        "size": size,
    });
    if let Some(more) = more {
        one["with"] = json!(more);
    }
    one
}

/// The things of every named place of a town, in the order in which they were stood up.
fn places(town: &Town) -> Vec<Value> {
    let mut by: BTreeMap<SourceId, Vec<&Thing>> = BTreeMap::new();
    for t in &town.things {
        // The Atlas has those already.
        if matches!(t.stand, Stand::Model(_)) {
            continue;
        }
        let source = town.source(t.source);
        let named = source.part == Some(atlas::Part::Places) || source.file.is_some();
        if named && source.rule.is_none() && t.lot.is_none() {
            by.entry(t.source).or_default().push(t);
        }
    }
    // What a shop looks like is the Atlas's.
    by.retain(|_, things| !things.iter().any(|t| matches!(t.stand, Stand::Shop(_))));
    by.into_iter()
        .map(|(id, things)| {
            let source = town.source(id);
            let first = things[0];
            json!({
                "town": town.id, "item": source.item, "what": source.label,
                "file": town.file(id), "line": source.origin.line,
                "from": [round(first.x, 100.0), round(first.z, 100.0)],
                "turn": round(first.turn.to_degrees().rem_euclid(360.0), 1.0) % 360.0,
                "things": things.iter().map(|t| seen_from(t, first)).collect::<Vec<_>>(),
            })
        })
        .collect()
}

/// The furniture on one floor of a great building. Every embassy is the same, so Sanbi's stands for all of them, and
/// what is in every other house goes by a rule.
fn room(town: &Town, room: &Room) -> Option<Value> {
    let (house, floor) = room.id.split_once('/')?;
    if floor == "upstairs" || (house.ends_with("-embassy") && town.id != "sanbi") {
        return None;
    }
    // A roof that one steps out on has nothing on it.
    if room.things.is_empty() {
        return None;
    }
    let first = &room.floor();
    let inside = room.things.iter().filter(|t| {
        // What the Atlas has a model of it knows already.
        let shell = matches!(
            t.stand,
            Stand::Panel(..)
                | Stand::Slab { .. }
                | Stand::Wall(_)
                | Stand::Face(_)
                | Stand::Fitting { .. }
        ) || matches!(t.stand, Stand::Piece(p) if p.look == town::Look::Rod);
        !shell && !matches!(t.stand, Stand::Room { .. })
    });
    Some(json!({
        "town": town.id, "room": room.id, "what": room.name, "people": room.people.len(),
        "size": [round(first.w, 100.0), round(first.d, 100.0), round(first.high, 100.0)],
        "things": inside.map(|t| seen_from(t, first)).collect::<Vec<_>>(),
    }))
}

/// Writes them down, one place to a line.
pub fn tell(folder: &Path, out: &Path) -> Result<(), String> {
    let files = Files::open(folder)?;
    let towns = check::every(&files, |_, raised| {
        raised.town.ok().map(|town| {
            let rooms = town.rooms.iter().filter_map(|r| room(&town, r)).collect();
            (places(&town), rooms)
        })
    })?;
    let (mut all, mut inside): (Vec<Value>, Vec<Value>) = (vec![], vec![]);
    for (places, rooms) in towns.into_values().flatten() {
        let _: &Vec<Value> = &rooms;
        all.extend(places);
        inside.extend(rooms);
    }
    let lines = |list: &[Value]| -> String {
        let lines: Vec<String> = list.iter().map(|v| format!("  {v}")).collect();
        lines.join(",\n")
    };
    let kinds: BTreeSet<&str> = all
        .iter()
        .chain(&inside)
        .filter_map(|p| p["things"].as_array())
        .flatten()
        .filter_map(|t| t["kind"].as_str())
        .collect();
    let text = format!(
        "{{\n \"places\": [\n{}\n ],\n \"rooms\": [\n{}\n ]\n}}\n",
        lines(&all),
        lines(&inside)
    );
    std::fs::write(out, &text).map_err(|e| format!("{}: {e}", out.display()))?;
    println!(
        "{} places and {} rooms, with {} kinds of things: {}",
        all.len(),
        inside.len(),
        kinds.len(),
        kinds.into_iter().collect::<Vec<_>>().join(" ")
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_of_thing_says_what_it_is() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/atlas");
        let read = |name: &str| -> Value {
            let text = std::fs::read_to_string(folder.join(name)).expect(name);
            serde_json::from_str(&text).expect(name)
        };
        let (placed, kinds) = (read("placed.json"), read("kinds.json"));
        let things = ["places", "rooms"]
            .into_iter()
            .filter_map(|part| placed[part].as_array())
            .flatten()
            .filter_map(|p| p["things"].as_array())
            .flatten();
        let used: BTreeSet<&str> = things.filter_map(|t| t["kind"].as_str()).collect();
        let said = kinds["kinds"].as_object().expect("a list of kinds");
        let said: BTreeSet<&str> = said.keys().map(String::as_str).collect();
        assert_eq!(used, said);
    }
}
