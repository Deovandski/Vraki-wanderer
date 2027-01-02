//! The texts of the shaders, put together from the files in `shaders/`. Nothing here needs a graphics card, so CI can write all
//! of them down and compile them.

use crate::extras::{SEES, Sees};
use look::{Extras, LAMP_REACHES, LAMPS};
use town::Kind;

/// The two halves of a program.
pub struct Pair {
    pub vertex: String,
    pub fragment: String,
}

const PATTERN: &str = include_str!("shaders/pattern.glsl");
const SKY: &str = include_str!("shaders/sky.glsl");
const WHOLE: &str = include_str!("shaders/ground.vert");
const THINGS: [&str; 2] = [
    include_str!("shaders/things.vert"),
    include_str!("shaders/things.frag"),
];

/// A shader with what these extras add to it, after the line with its version. Without any it is as it was.
fn shader(parts: &[&str], extras: &Extras, more: &[&str]) -> String {
    seen(parts, extras, more, &SEES[0])
}

/// The same for another picture of the sun than the near one.
fn seen(parts: &[&str], extras: &Extras, more: &[&str], sees: &Sees) -> String {
    const VERSION: &str = "#version 300 es\n";
    let text = parts.concat().replace(VERSION, "");
    let wet = [Kind::Water, Kind::HotWater, Kind::Shallows, Kind::Spring];
    let wet = wet.map(|k| format!("(k) == {}", k as u8)).join(" || ");
    let some = *extras != Extras::default();
    let values = format!(
        "#define SHADOWS_REACH {:?}\n#define SHADOWS_DEEP {:?}\n\
         #define LAMP_REACHES {LAMP_REACHES:?}\n#define WET(k) ({wet})\n",
        sees.reach, sees.deep,
    );
    let lamps = format!("#define LAMPS {}\n", LAMPS[usize::from(extras.farther)]);
    let [_, far] = &SEES;
    let farther = format!(
        "#define FAR_SHADOWS_REACH {:?}\n#define FAR_SHADOWS_DEEP {:?}\n",
        far.reach, far.deep
    );
    let named = [
        (some, "#define EXTRAS\n"),
        (some || !more.is_empty(), &values),
        (extras.shadows, "#define SHADOWS\n"),
        (extras.shadows && extras.farther, &farther),
        (extras.water, "#define WATER\n"),
        (extras.lamps, &lamps),
        (extras.corners, "#define CORNERS\n"),
        (extras.glow, "#define GLOW\n"),
        (extras.afterwards(), "#define AFTER\n"),
    ];
    let named = named.iter().filter(|n| n.0).map(|n| n.1);
    let more = more.iter().map(|m| format!("#define {m}\n"));
    let named: String = named.map(String::from).chain(more).collect();
    [VERSION, &named, &text].concat()
}

/// The lines that only the extras need, or nothing.
fn more(extras: &Extras) -> &'static str {
    if *extras == Extras::default() {
        ""
    } else {
        include_str!("shaders/extras.glsl")
    }
}

/// The sky and the ground of a town.
pub fn ground(extras: &Extras) -> Pair {
    let own = include_str!("shaders/ground.frag");
    Pair {
        vertex: WHOLE.into(),
        fragment: shader(&[PATTERN, SKY, own, more(extras)], extras, &[]),
    }
}

/// The ground of the land.
pub fn land(extras: &Extras) -> Pair {
    let sky = if extras.water { SKY } else { "" };
    let own = include_str!("shaders/land.frag");
    Pair {
        vertex: shader(&[include_str!("shaders/land.vert")], extras, &[]),
        fragment: shader(&[PATTERN, sky, own, more(extras)], extras, &[]),
    }
}

/// What stands on both. None of it is water, but where the ground has an extra, its two halves have to fit.
pub fn things(extras: &Extras) -> Pair {
    let dry = Extras {
        water: false,
        ..*extras
    };
    let wet_only = dry == Extras::default() && extras.water;
    let some: &[&str] = if wet_only { &["EXTRAS"] } else { &[] };
    Pair {
        vertex: shader(&[THINGS[0]], &dry, some),
        fragment: shader(&[THINGS[1], more(extras)], &dry, some),
    }
}

/// The same as the sun sees it.
pub fn casts(sees: &Sees) -> Pair {
    let [vertex, fragment] = THINGS.map(|t| seen(&[t], &Extras::default(), &["CASTS"], sees));
    Pair { vertex, fragment }
}

fn whole(text: &str, extras: &Extras) -> Pair {
    Pair {
        vertex: WHOLE.into(),
        fragment: shader(&[text], extras, &[]),
    }
}

/// How dark the corners are.
pub fn corners(extras: &Extras) -> Pair {
    whole(include_str!("shaders/corners.frag"), extras)
}

/// The glow.
pub fn blur(extras: &Extras) -> Pair {
    whole(include_str!("shaders/blur.frag"), extras)
}

/// The picture on the page.
pub fn finish(extras: &Extras) -> Pair {
    whole(include_str!("shaders/finish.frag"), extras)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every shader that the painter can ask for. `SHADERS=somewhere` writes them there, for CI to compile.
    #[test]
    fn every_shader_is_put_together() {
        let to = std::env::var_os("SHADERS").map(std::path::PathBuf::from);
        let mut all = vec![
            ("casts".to_string(), casts(&SEES[0])),
            ("casts-far".to_string(), casts(&SEES[1])),
        ];
        for bits in 0..64 {
            let e = Extras::of(bits);
            let named = |name: &str| format!("{name}-{bits}");
            all.extend([
                (named("ground"), ground(&e)),
                (named("land"), land(&e)),
                (named("things"), things(&e)),
            ]);
            if e.afterwards() {
                all.extend([
                    (named("corners"), corners(&e)),
                    (named("blur"), blur(&e)),
                    (named("finish"), finish(&e)),
                ]);
            }
        }
        for (name, pair) in &all {
            for (half, text) in [("vert", &pair.vertex), ("frag", &pair.fragment)] {
                assert!(text.starts_with("#version 300 es\n"), "{name}.{half}");
                assert_eq!(text.matches("#version").count(), 1, "{name}.{half}");
                if let Some(to) = &to {
                    std::fs::write(to.join(format!("{name}.{half}")), text).expect("a folder");
                }
            }
        }
    }

    #[test]
    fn without_extras_the_shaders_have_none_of_them() {
        let none = Extras::default();
        for pair in [ground(&none), land(&none), things(&none)] {
            assert!(!(pair.vertex + &pair.fragment).contains("#define"));
        }
    }
}
