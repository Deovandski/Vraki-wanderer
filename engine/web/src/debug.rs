//! The debug screen: how the engine is doing, where one is, and where the thing one looks at comes from.

use crate::Wanderer;
use atlas::Sort;
use look::{Hit, pick};
use town::{Bay, Furniture, Source, Stand, Town};

/// One line: what it is, and what it says.
type Line = (&'static str, String);

/// Everything the debug screen shows, as lines of `side`, `name`, `words`, divided by tabs. The page only sets them out.
pub fn screen(w: &Wanderer) -> String {
    let Some(scene) = &w.scene else {
        return String::new();
    };
    let town = &scene.town;
    let camera = w.camera();
    let feet = w.walker.at.map(|v| v as f32);
    let floor = town.room_at(feet);
    let storey = floor.map_or(0.0, |n| town.storey(n));
    let [x, z] = town.really_at(w.walker.at);
    let map = w
        .on_the_world_map()
        .unwrap_or_else(|| town.plan.on_map(x, z, w.heavens.metres_per_pixel));
    let unit = town.plan.layout(x, z);
    let degrees = w.walker.yaw.to_degrees().rem_euclid(360.0);
    let open = w.open_country(scene);
    let kind = match open.out(w.walker.at) {
        Some(field) => field.kind(w.walker.at),
        None => town.ground.at(x as f32, z as f32),
    };
    let (triangles, draws, kept) = w.painted();
    let mut left: Vec<Line> = vec![
        ("painter", w.painter_name().into()),
        ("picture", format!("{} x {}", w.width, w.quality.lines)),
        ("one sees", format!("{:.0} m on a clear day", camera.far)),
        ("triangles", format!("{triangles} in {draws} draws")),
        ("squares", format!("{kept} kept of {}", scene.squares())),
        ("raised in", format!("{:.0} ms", w.raised_in)),
        ("", String::new()),
        (
            "place",
            town.name
                .clone()
                .map_or_else(|| town.id.clone(), |n| format!("{n} ({})", town.id)),
        ),
        ("position", {
            let up = w.riding().map_or_else(
                || walk::Land::height(&open, w.walker.at) + storey + w.walker.up as f32,
                |on| on[1],
            );
            let up = w.walker.flight.map_or(up, |f| f.height as f32);
            let up = if up > 0.0 {
                format!(", {up:.0} up")
            } else {
                String::new()
            };
            format!("{x:.1} east, {z:.1} south{up}")
        }),
    ];
    if let Some(room) = floor.map(|n| &town.rooms[n]) {
        let name = Some(&room.name).filter(|name| !name.is_empty());
        let name = name.map_or(String::new(), |name| format!(" ({name})"));
        let up = w.walker.up;
        left.push((
            "floor",
            format!(
                "{}{name}, {storey:.1} m up, feet {up:.2} m over it",
                room.id
            ),
        ));
        // The floor's own plan, in the units that the Atlas's files have.
        if let Some(pin) = town.pin(w.walker.at).filter(|pin| pin.view != town.id) {
            let [x, y] = pin.at;
            left.push(("on the plan", format!("{x:.1}, {y:.1} of {}", pin.view)));
        }
    }
    left.extend(w.told_of_the_land());
    left.extend([
        ("in the layout", format!("{:.2}, {:.2}", unit[0], unit[1])),
        ("on the map", format!("{:.3}, {:.3}", map[0], map[1])),
        (
            "scale",
            format!(
                "{} m a unit{}",
                town.plan.metres,
                town.plan.ruled.map_or(String::new(), |r| format!(" ({r})"))
            ),
        ),
        ("facing", format!("{} ({degrees:.0}°)", compass(degrees))),
        ("pace", {
            let on = w.walker.flight.map_or(String::new(), |f| {
                format!(" and {:.1} up, on a Big Winga", f.rise())
            });
            format!("{:.1} m/s{on}", w.walker.pace())
        }),
        (
            "ground",
            if w.flies() {
                format!("{}, far below", kind.name())
            } else if floor.is_some() {
                "a floor".into()
            } else {
                format!("{}, a cell of {:.2} m", kind.name(), town.ground.cell)
            },
        ),
        (
            "clock",
            format!(
                "{}, day {}, {}",
                w.clock.time(),
                w.clock.day + 1,
                w.heavens.calendar.words(w.date())
            ),
        ),
        ("sky", {
            let h = w.over();
            let (sun, moon, lit) = (h.sun.height, h.moon.height, h.lit * 100.0);
            format!("sun {sun:.0}° high, moon {moon:.0}° high and {lit:.0}% lit")
        }),
        (
            "weather",
            w.weather(w.date())
                .map_or("not on the world map".to_string(), |now| {
                    let fog = now.fog && now.sort != Sort::Fog;
                    format!(
                        "{}{}, {:.0} °C, {:.0}% humid",
                        now.sort.name(),
                        if fog { " and fog" } else { "" },
                        now.degrees,
                        now.humidity
                    )
                })
                + &w.asked.map_or(String::new(), |s| {
                    format!(" (shown: {}, from the address)", s.name())
                })
                + if w.indoors() { ", outside" } else { "" },
        ),
        ("wind", {
            let wind = w.wind(w.date()).unwrap_or_default();
            wind.from().map_or("calm".to_string(), |side| {
                format!("{:.0} km/h from the {side}", wind.speed())
            })
        }),
        ("season", {
            let (turn, snow) = w.season();
            let (from, to) = (turn.from.name(), turn.to.name());
            let season = if from == to {
                to.to_string()
            } else {
                format!("{from} to {to}, {:.0}%", turn.part * 100.0)
            };
            format!("{season}, {:.0}% white", snow * 100.0)
        }),
        ("things", format!("{}", town.things.len())),
        (
            "people",
            format!(
                "{} within {:.0} m",
                w.people(w.walker.at.map(|v| v as f32)).len(),
                w.people_far
            ),
        ),
        (
            "animals",
            format!(
                "{} within {:.0} m",
                w.animals(w.walker.at.map(|v| v as f32)).len(),
                w.people_far
            ),
        ),
    ]);
    let mut out = String::new();
    let mut tell = |side: &str, lines: Vec<Line>| {
        for (name, words) in lines {
            out += &format!("{side}\t{name}\t{}\n", words.replace(['\t', '\n'], " "));
        }
    };
    tell("left", left);
    if let Some(hit) = pick(town, &camera, [0.0, 0.0], &w.textures) {
        tell("right", looked_at(town, hit));
    }
    out
}

fn looked_at(town: &Town, hit: Hit) -> Vec<Line> {
    let (source, what, far, extra) = match hit {
        Hit::Thing(t, far) => {
            let what = match t.stand {
                Stand::Building(b) if b.gothic.is_some() => "a building of Forway's own".into(),
                Stand::Building(b) => {
                    format!("a building, {} roof, {:?} walls", b.roof.name(), b.wall).to_lowercase()
                }
                Stand::Lighthouse => "a lighthouse".into(),
                Stand::Tower(_) => "a tower".into(),
                Stand::Ruin => "a ruin".into(),
                Stand::Rampart => "a stretch of wall".into(),
                Stand::Gatehouse => "a gate".into(),
                Stand::Embassy => "an embassy of Forway".into(),
                Stand::Palace => "Forway's palace".into(),
                Stand::BrickCastle => "a castle of red brick".into(),
                Stand::Hive => "the Sweetlake Sting Hive".into(),
                Stand::Nest => "a nest of Sweet Stings".into(),
                Stand::Pyramid => "a pyramid".into(),
                Stand::SmartLadies => "the statue of the Smart Ladies".into(),
                Stand::Arch => "an arch".into(),
                Stand::MillWheel => "a mill wheel".into(),
                Stand::GrandHall => "the Grand Hall".into(),
                Stand::Crag { .. } | Stand::Brink { .. } => "the mountain".into(),
                Stand::MountainDoor => "a way into the mountain".into(),
                Stand::GreatDoor => "the main door of the mountain".into(),
                Stand::CaveWall | Stand::CaveRoof | Stand::CaveSpike => {
                    "the rock of the mountain".into()
                }
                Stand::Seats => "the seats of an arena".into(),
                Stand::Atrium | Stand::HallWall => "the inside of the mountain".into(),
                Stand::LiftShaft => "the shaft of the elevators".into(),
                Stand::Lift => "an elevator".into(),
                Stand::Ferry => "a boat".into(),
                Stand::Room { .. } | Stand::Storey(_) => "a room".into(),
                Stand::Steps { .. } | Stand::Railing { .. } => "stairs".into(),
                Stand::Slab { .. } | Stand::Face(_) => "a floor".into(),
                Stand::Wall(_) => "a wall".into(),
                Stand::Fitting { model, .. } => format!(
                    "a model of the Atlas, {}",
                    town.models[usize::from(model)].shape.id
                ),
                Stand::Panel(_, Bay::Door) => "a door".into(),
                Stand::Panel(..) => "a wall".into(),
                Stand::Flight { .. } => "stairs".into(),
                Stand::Furniture(Furniture::Quests) => "quest boards".into(),
                Stand::Furniture(f) => format!("a {f:?}").to_lowercase(),
                Stand::Piece(p) => format!("a {:?}", p.kind).to_lowercase(),
                Stand::Stairs { up: true } => "stairs up".into(),
                Stand::Stairs { up: false } => "stairs down".into(),
                Stand::GreatTree => "a great tree".into(),
                Stand::Castle(roof) => format!("a castle, {} roofs", roof.name()),
                Stand::TastyleafTree => "the Tastyleaf Tree".into(),
                Stand::BrickTower => "a round tower of red brick".into(),
                Stand::GateTower => "a gate tower".into(),
                Stand::CastleHouse => "the castle's house".into(),
                Stand::CastleTower => "a castle tower".into(),
                Stand::Chimney => "a chimney".into(),
                Stand::Fountain => "a fountain".into(),
                Stand::Model(n) => {
                    format!(
                        "a model of the Atlas, {}",
                        town.models[usize::from(n)].shape.id
                    )
                }
                Stand::Shop(n) => format!("the front of a shop, {}", town.fronts[usize::from(n)].0),
                Stand::Stall(n) => format!("a market stall, {}", town.fronts[usize::from(n)].0),
                Stand::Sight(s) => s.name().into(),
                Stand::Sprite(s) => format!("a flat picture, {s:?}").to_lowercase(),
            };
            (t.source, what, far, t.lot.map(|l| l.to_string()))
        }
        Hit::Ground(p, far) => {
            let kind = town.ground.at(p[0], p[1]);
            (
                town.laid_by(p),
                format!("the ground: {}", kind.name()),
                far,
                None,
            )
        }
    };
    let s: &Source = town.source(source);
    let mut lines: Vec<Line> = vec![("looking at", what), ("away", format!("{far:.1} m"))];
    if s.part.is_some() {
        lines.push(("item", s.item.clone()));
    }
    lines.push(("which is", s.label.clone()));
    if let Some(lot) = extra {
        lines.push(("lot", lot));
    }
    if !s.origin.basis.is_empty() {
        lines.push(("basis", s.origin.basis.clone()));
    }
    if !s.origin.source.is_empty() {
        lines.push(("the Atlas says", s.origin.source.clone()));
    }
    if let Some(rule) = s.rule {
        lines.push(("made here", rule.into()));
    }
    let line = if s.origin.line > 0 {
        format!("#L{}", s.origin.line)
    } else {
        String::new()
    };
    lines.push(("file", format!("{}{line}", town.file(source))));
    lines
}

fn compass(degrees: f64) -> &'static str {
    const NAMES: [&str; 8] = [
        "north",
        "north east",
        "east",
        "south east",
        "south",
        "south west",
        "west",
        "north west",
    ];
    NAMES[((degrees / 45.0).round() as usize) % 8]
}
