//! Is a raised town whole? Can one walk to everything in it?

use crate::geometry::V2;
use crate::ground::Kind;
use crate::raise::{BODY, Town};
use crate::thing::{SourceId, Stand};

/// Something about a town that somebody should look at in the Atlas, or in this engine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// True when the town can't be shown until it is fixed.
    pub stops: bool,
    /// The item it is about.
    pub source: SourceId,
    /// What is wrong, in words.
    pub what: String,
}

/// How wide a square of the walking check is.
const STEP: f32 = 1.0;
/// How near one has to get to a spot to be at it.
const NEAR: f32 = 4.0;

/// Looks for what is wrong with a town.
pub fn check(town: &Town) -> Vec<Finding> {
    let mut found = vec![];
    for t in &town.things {
        let Stand::Building(b) = t.stand else {
            continue;
        };
        if t.lot.is_some() || b.stilts {
            continue;
        }
        let kind = town.ground.at(t.x, t.z);
        let wrong = match kind {
            k if k.wet() => "stands in the water",
            Kind::Street => "stands on a street",
            _ => continue,
        };
        found.push(Finding {
            stops: false,
            source: t.source,
            what: format!("{} {wrong}", town.source(t.source).item),
        });
    }
    let reached = walk_everywhere(town);
    let size = reached.iter().filter(|r| **r).count();
    if size < 500 {
        found.push(Finding {
            stops: true,
            source: 0,
            what: format!("a visitor who starts here can only reach {size} square metres"),
        });
        return found;
    }
    for m in town.exits.iter().chain(&town.spots) {
        if !near_reached(town, &reached, m.at) {
            found.push(Finding {
                stops: false,
                source: m.source,
                what: format!("{} ({}) can't be reached on foot", m.id, m.name),
            });
        }
    }
    found
}

fn grid(town: &Town) -> (usize, usize) {
    let g = &town.ground;
    (
        (g.w as f32 * g.cell / STEP) as usize,
        (g.h as f32 * g.cell / STEP) as usize,
    )
}

fn walk_everywhere(town: &Town) -> Vec<bool> {
    let (w, h) = grid(town);
    let g = &town.ground;
    let spot = |i: usize| -> V2 {
        [
            g.x0 + ((i % w) as f32 + 0.5) * STEP,
            g.z0 + ((i / w) as f32 + 0.5) * STEP,
        ]
    };
    let mut reached = vec![false; w * h];
    let square = |at: V2| {
        let (i, j) = ((at[0] - g.x0) / STEP, (at[1] - g.z0) / STEP);
        (i >= 0.0 && j >= 0.0 && (i as usize) < w && (j as usize) < h)
            .then_some(j as usize * w + i as usize)
    };
    let mut next: Vec<usize> = square(town.start.0).into_iter().collect();
    if let Some(first) = next.first() {
        reached[*first] = true;
    }
    while let Some(i) = next.pop() {
        // Whoever comes to a passage goes on at its other end.
        if let Some(there) = town.through(spot(i)).and_then(|p| square(p.to.0)) {
            if !reached[there] {
                reached[there] = true;
                next.push(there);
            }
            continue;
        }
        let (x, y) = (i % w, i / w);
        for (ok, n) in [
            (x > 0, i.wrapping_sub(1)),
            (x + 1 < w, i + 1),
            (y > 0, i.wrapping_sub(w)),
            (y + 1 < h, i + w),
        ] {
            if !ok || reached[n] {
                continue;
            }
            let p = spot(n);
            if g.at(p[0], p[1]).walkable() && town.solids.clear(p, BODY) {
                reached[n] = true;
                next.push(n);
            }
        }
    }
    reached
}

fn near_reached(town: &Town, reached: &[bool], at: V2) -> bool {
    let (w, h) = grid(town);
    let n = (NEAR / STEP) as i64;
    let (i, j) = (
        ((at[0] - town.ground.x0) / STEP) as i64,
        ((at[1] - town.ground.z0) / STEP) as i64,
    );
    (j - n..=j + n).any(|y| {
        (i - n..=i + n).any(|x| {
            x >= 0
                && y >= 0
                && (x as usize) < w
                && (y as usize) < h
                && reached[y as usize * w + x as usize]
        })
    })
}
