//! Keeps what happens in the novels that aren't out yet out of this repository.
//!
//! The Atlas has everything that the World Lore says about its people, and some of it is about volume 4. This repository
//! is public, so such a line isn't copied, in any language. When the volume is out, [`OUT`] is the one thing to change.

use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};

/// The last volume that everybody can read.
const OUT: u32 = 3;
const FOLDER: &str = "people/profiles/";

/// Takes the lines about later volumes out of the profiles.
pub fn withhold(files: &mut BTreeMap<String, Vec<u8>>) -> Result<(), String> {
    let read = |files: &BTreeMap<String, Vec<u8>>, name: &str| -> Result<Value, String> {
        serde_json::from_slice(&files[name]).map_err(|e| format!("{name}: {e}"))
    };
    let names: Vec<String> = files
        .keys()
        .filter(|k| k.starts_with(FOLDER))
        .cloned()
        .collect();
    let english = format!("{FOLDER}en.json");
    if !names.contains(&english) {
        // Without the English lines nobody knows which of the others to leave out.
        for name in &names {
            files.remove(name);
        }
        return Ok(());
    }
    let mut all = read(files, &english)?;
    let mut late: BTreeSet<(String, String)> = BTreeSet::new();
    let people = all["people"].as_array_mut();
    for p in people.ok_or(format!("{english}: \"people\" is no list"))? {
        let id = p["id"].as_str().unwrap_or_default().to_string();
        if let Some(lines) = p["lines"].as_array_mut() {
            lines.retain(|l| {
                let is_late = is_late(l["text"].as_str().unwrap_or_default());
                if is_late {
                    late.insert((id.clone(), l["id"].as_str().unwrap_or_default().into()));
                }
                !is_late
            });
        }
    }
    files.insert(english.clone(), written(&all));
    for name in names.iter().filter(|n| **n != english) {
        let mut all = read(files, name)?;
        for p in all["people"].as_array_mut().into_iter().flatten() {
            let id = p["id"].as_str().unwrap_or_default().to_string();
            for part in ["lines", "names"] {
                if let Some(lines) = p[part].as_object_mut() {
                    lines.retain(|line, _| !late.contains(&(id.clone(), line.clone())));
                }
            }
        }
        files.insert(name.clone(), written(&all));
    }
    Ok(())
}

/// Does a line speak of a volume that isn't out? "Vol 4", "Vols. 2-5", "volume 3 and 4", or "the future books".
fn is_late(text: &str) -> bool {
    let text = text.to_lowercase();
    let later = [
        "future book",
        "future volume",
        "later volume",
        "next volume",
    ];
    if later.iter().any(|w| text.contains(w)) {
        return true;
    }
    text.match_indices("vol").any(|(at, _)| {
        if text[..at].ends_with(|c: char| c.is_alphanumeric()) {
            return false;
        }
        let rest = &text[at + 3..];
        let rest = rest.strip_prefix("ume").unwrap_or(rest);
        let rest = rest.strip_prefix('s').unwrap_or(rest);
        let mut number = String::new();
        let mut words = rest.split_inclusive(|c: char| !c.is_ascii_digit());
        // The numbers right after it, up to the first word that isn't one between numbers.
        words.any(|part| {
            let (digits, other) = match part.char_indices().last() {
                Some((n, c)) if !c.is_ascii_digit() => (&part[..n], Some(c)),
                _ => (part, None),
            };
            number.push_str(digits);
            let n: Option<u32> = number.parse().ok();
            if other.is_some() {
                number.clear();
            }
            n.is_some_and(|n| n > OUT && n < 100) && {
                let before = &rest[..rest.find(digits).unwrap_or(0)];
                before
                    .split(|c: char| !c.is_alphabetic())
                    .all(|w| ["", "and", "to", "or", "through"].contains(&w))
            }
        })
    })
}

/// One person to a line, as the Atlas writes them.
fn written(all: &Value) -> Vec<u8> {
    let empty = Map::new();
    let keys = all.as_object().unwrap_or(&empty);
    let mut out = String::from("{");
    for (n, (key, v)) in keys.iter().enumerate() {
        let comma = if n > 0 { "," } else { "" };
        out += &format!("{comma}\n \"{key}\": ");
        let lines: Vec<String> = match v {
            Value::Array(list) => list.iter().map(Value::to_string).collect(),
            Value::Object(map) => map
                .iter()
                .map(|(k, v)| format!("{}: {v}", Value::from(k.as_str())))
                .collect(),
            other => {
                out += &other.to_string();
                continue;
            }
        };
        let [open, close] = if v.is_array() { ['[', ']'] } else { ['{', '}'] };
        out += &format!("{open}\n  {}\n {close}", lines.join(",\n  "));
    }
    (out + "\n}\n").into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_about_a_later_volume_is_known() {
        for late in [
            "In Vol 4 somebody sings.",
            "as of Vol. 4: a singer",
            "Vols 2-5",
            "volumes 3 and 4",
            "In the future books it rains.",
        ] {
            assert!(is_late(late), "{late}");
        }
        for out in [
            "Since Vol 1, she has 4 cats.",
            "Vol 3, Chapter 7",
            "a volcano with 12 springs",
            "revolves 5 times",
            "They were 44 in 1039.",
        ] {
            assert!(!is_late(out), "{out}");
        }
    }

    #[test]
    fn such_a_line_goes_in_every_language() {
        let en = r#"{"format": 1, "people": [{"id": "a", "name": "A", "lines": [{"id": "x", "text": "Sings."}, {"id": "y", "text": "Sings in Vol 4."}]}]}"#;
        let de = r#"{"format": 1, "people": [{"id": "a", "name": "A", "names": {"y": "Was"}, "lines": {"x": "Singt.", "y": "Singt in Band 4."}}]}"#;
        let files = [("en", en), ("de", de)];
        let mut files: BTreeMap<String, Vec<u8>> = files
            .map(|(l, t)| (format!("{FOLDER}{l}.json"), t.as_bytes().to_vec()))
            .into();
        withhold(&mut files).unwrap();
        for (name, bytes) in &files {
            let text = String::from_utf8_lossy(bytes);
            assert!(
                text.contains("Sing") && !text.contains('4') && !text.contains("Was"),
                "{name}: {text}"
            );
        }
        let before = files.clone();
        withhold(&mut files).unwrap();
        assert_eq!(before, files, "and a second time changes nothing");
    }
}
