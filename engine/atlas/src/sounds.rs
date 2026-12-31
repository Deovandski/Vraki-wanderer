//! `sounds/sounds.json`: every sound there is, and what each is heard for.

use crate::{Refused, read_format};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// Which sounds stand for something that is heard, and how far it carries.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cue {
    /// What is heard, like `step/stone`.
    pub cue: String,
    /// The ids of its sounds. One that is there twice comes twice as often.
    pub sounds: Vec<String>,
    /// How loud it is right beside one, from 0 to 1.
    pub gain: f32,
    /// As many metres away it is half as loud.
    pub near: f32,
    /// From there on nobody hears it.
    pub far: f32,
}

/// A bird that nobody sees.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Wild {
    /// What one hears of it.
    pub cue: String,
    /// The grounds that it lives by: `woods`, `green`, `water` or `town`.
    pub on: Vec<String>,
    /// From which hour of the day to which.
    pub hours: [f32; 2],
    /// It calls once in so many seconds, where that ground is all around.
    pub every: f32,
}

/// A sound, as far as the engine has to know it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sound {
    /// Its id.
    pub id: String,
    /// Where each of its takes begins in its file, and how long it is, in seconds.
    #[serde(default)]
    pub takes: Vec<[f32; 2]>,
    /// The same for the piece that goes round, for one that goes on and on.
    #[serde(default, rename = "loop")]
    pub round: Option<[f32; 2]>,
}

/// All of them.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Sounds {
    #[serde(default)]
    format: u32,
    /// What there is.
    pub sounds: Vec<Sound>,
    /// What it stands for.
    pub heard: Vec<Cue>,
    /// Who calls without being seen.
    #[serde(default)]
    pub wild: Vec<Wild>,
}

/// The grounds that somebody can live by.
pub const GROUNDS: [&str; 4] = ["woods", "green", "water", "town"];

impl Sounds {
    /// Reads the file.
    pub fn read(file: &str, text: &str) -> Result<Sounds, Refused> {
        let all: Sounds = read_format(file, text, 1)?;
        let no = |what: String| Err(Refused(format!("{file}: {what}")));
        for s in &all.sounds {
            if s.takes.is_empty() == s.round.is_none() {
                return no(format!("{} needs either takes or a loop", s.id));
            }
        }
        let ids: HashSet<&str> = all.sounds.iter().map(|s| s.id.as_str()).collect();
        for c in &all.heard {
            if let Some(id) = c.sounds.iter().find(|id| !ids.contains(id.as_str())) {
                return no(format!("{} has no sound {id}", c.cue));
            }
            if c.sounds.is_empty() || c.near <= 0.0 || !(0.0..=1.0).contains(&c.gain) {
                return no(format!("nobody can hear {}", c.cue));
            }
        }
        for w in &all.wild {
            if all.cue(&w.cue).is_none() {
                return no(format!("nobody knows what {} is", w.cue));
            }
            if let Some(on) = w.on.iter().find(|on| !GROUNDS.contains(&on.as_str())) {
                return no(format!("{} lives on {on}, which is no ground", w.cue));
            }
            if w.every <= 0.0 {
                return no(format!("{} never stops", w.cue));
            }
        }
        Ok(all)
    }

    /// What something sounds like.
    pub fn cue(&self, name: &str) -> Option<&Cue> {
        self.heard.iter().find(|c| c.cue == name)
    }

    /// One of the sounds.
    pub fn sound(&self, id: &str) -> Option<&Sound> {
        self.sounds.iter().find(|s| s.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = r#"{"format": 1,
        "sounds": [{"id": "step", "takes": [[0.1, 0.3]]}, {"id": "sea", "loop": [0.1, 9]}],
        "heard": [{"cue": "step/stone", "sounds": ["step"], "gain": 0.4, "near": 4, "far": 30}],
        "wild": [{"cue": "step/stone", "on": ["woods"], "hours": [5, 20], "every": 9}]}"#;

    #[test]
    fn a_cue_finds_its_sound() {
        let all = Sounds::read("sounds.json", FILE).unwrap();
        let cue = all.cue("step/stone").unwrap();
        assert_eq!(all.sound(&cue.sounds[0]).unwrap().takes.len(), 1);
    }

    #[test]
    fn what_nobody_could_play_is_refused_by_name() {
        for (from, to, says) in [
            (r#"["step"]"#, r#"["stomp"]"#, "stomp"),
            (r#""loop": [0.1, 9]"#, r#""takes": []"#, "sea"),
            ("woods", "clouds", "clouds"),
            (r#""format": 1"#, r#""format": 7"#, "format 7"),
        ] {
            let why = Sounds::read("sounds.json", &FILE.replace(from, to)).unwrap_err();
            assert!(
                why.0.contains(says) && why.0.contains("sounds.json"),
                "{why:?}"
            );
        }
    }
}
