//! What the walk finds wrong on the maps, for the website's page of findings: what [`town::check`] sees in each town, the
//! towns that can't be raised, and the ways that don't agree from one map to the next.

use crate::check::Raised;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use town::{Flaw, Town};

/// One way out of a town.
struct Way {
    id: String,
    /// Does it only join a road between two other towns? They need not name every lane that comes to it.
    joins: bool,
    leads: Vec<String>,
    line: u32,
}

/// What came of one town: what is wrong in it, by kind, and its ways out, to compare with the other towns'.
pub struct Seen {
    found: Vec<(&'static str, Value)>,
    ways: Option<Vec<Way>>,
}

/// Every kind of finding, in the order of the page. `src/pages/findings.astro` has the words for each.
const KINDS: [&str; 10] = [
    "scale",
    "shut",
    "water",
    "path",
    "street",
    "door",
    "unreached",
    "no-way",
    "no-map",
    "one-way",
];

fn layout(id: &str) -> String {
    format!("drafts/layouts/{id}.json")
}

/// Notes what is wrong in one town.
pub fn see(id: &str, raised: &Raised) -> Seen {
    let Ok(town) = &raised.town else {
        let found = vec![(
            "scale",
            json!({ "place": id, "file": layout(id), "line": 0 }),
        )];
        return Seen { found, ways: None };
    };
    let found = raised.found.iter().map(|f| {
        let source = town.source(f.source);
        let mut one = json!({
            "place": id, "item": source.item, "what": source.label,
            "file": town.file(f.source), "line": source.origin.line,
        });
        if let Some(spot) = town.see(f.source).filter(|_| raised.ready()) {
            one["spot"] = json!(address(spot));
        }
        (code(f.flaw), one)
    });
    Seen {
        found: found.collect(),
        ways: Some(ways(town)),
    }
}

fn code(flaw: Flaw) -> &'static str {
    match flaw {
        Flaw::Shut => "shut",
        Flaw::Water => "water",
        Flaw::Path => "path",
        Flaw::Street => "street",
        Flaw::Unreached => "unreached",
        Flaw::Door => "door",
    }
}

/// A spot as the walk's address has it: metres east and south, and degrees.
fn address((at, yaw): ([f32; 2], f32)) -> String {
    format!("{:.1},{:.1},{:.0}", at[0], at[1], yaw.to_degrees())
}

fn ways(town: &Town) -> Vec<Way> {
    let way = |e: &town::Mark| Way {
        id: e.id.clone(),
        joins: e.kind == "lane",
        leads: e.leads.clone(),
        line: town.source(e.source).origin.line,
    };
    town.exits.iter().map(way).collect()
}

/// Everything that is wrong, by kind, every kind in alphabetical order of the places. `names` has the names on the
/// world map, for the places that no town's file has, and `past` is what lies past its edge.
pub fn all(
    towns: BTreeMap<String, Seen>,
    names: &HashMap<String, String>,
    past: &HashSet<String>,
) -> Value {
    let mut out: BTreeMap<&str, Vec<Value>> = KINDS.iter().map(|k| (*k, vec![])).collect();
    let mut tell = |kind: &'static str, one: Value| {
        out.get_mut(kind).expect("every kind is in KINDS").push(one);
    };
    for (id, seen) in &towns {
        for (kind, one) in &seen.found {
            tell(kind, one.clone());
        }
        let Some(ways) = &seen.ways else { continue };
        if ways.is_empty() {
            tell(
                "no-way",
                json!({ "place": id, "file": layout(id), "line": 0 }),
            );
        }
        for way in ways {
            for to in &way.leads {
                let kind = match towns.get(to) {
                    None if !past.contains(to) => "no-map",
                    Some(Seen {
                        ways: Some(back), ..
                    }) if !way.joins && !back.iter().any(|w| w.leads.contains(id)) => "one-way",
                    _ => continue,
                };
                tell(
                    kind,
                    json!({
                        "place": id, "item": way.id, "to": to, "to_name": names.get(to),
                        "file": layout(id), "line": way.line,
                    }),
                );
            }
        }
    }
    json!(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn town(ways: &[(&str, &[&str])]) -> Seen {
        let way = |(id, leads): &(&str, &[&str])| Way {
            id: (*id).into(),
            joins: id.starts_with("lane"),
            leads: leads.iter().map(|l| (*l).into()).collect(),
            line: 7,
        };
        Seen {
            found: vec![],
            ways: Some(ways.iter().map(way).collect()),
        }
    }

    #[test]
    fn ways_have_to_agree() {
        let towns = [
            (
                "a",
                town(&[("road-1", &["b", "c"]), ("road-2", &["nowhere"])]),
            ),
            ("b", town(&[("lane-1", &["a"])])),
            ("c", town(&[])),
            // A lane that joins the road from a to b, and a road past the edge of the map.
            ("d", town(&[("lane-2", &["a", "b"]), ("road-3", &["past"])])),
        ];
        let past = HashSet::from(["past".to_string()]);
        let names = HashMap::from([("nowhere".to_string(), "Nowhere".to_string())]);
        let all = all(
            towns.map(|(id, t)| (id.to_string(), t)).into(),
            &names,
            &past,
        );
        let places = |kind: &str| -> Vec<String> {
            let list = all[kind].as_array().unwrap().iter();
            list.map(|f| format!("{} {}", f["place"], f["to"]).replace('"', ""))
                .collect()
        };
        assert_eq!(places("one-way"), ["a c"]);
        assert_eq!(places("no-map"), ["a nowhere"]);
        assert_eq!(all["no-map"][0]["to_name"], "Nowhere");
        assert_eq!(places("no-way"), ["c null"]);
        assert_eq!(all["one-way"][0]["line"], 7);
        assert_eq!(all.as_object().unwrap().len(), KINDS.len());
    }
}
