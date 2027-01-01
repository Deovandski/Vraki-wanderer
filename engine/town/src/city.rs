//! Fills a city with houses.
//!
//! The Atlas draws only a city's major roads, on purpose: "all of them are the major roads. so it's actually much bigger
//! city" (Deovandski, 2026-12-24). Its own pictures fill the blocks between them for a map seen from above, where one
//! pixel is many metres. Here the same blocks are filled again at the size one walks through.
//!
//! A lot is named by its street, its side, its row and its number, and that name decides everything about it. When a
//! street of the Atlas moves, its own houses move along and the rest of the city stays as it was.
//!
//! Where the Atlas says how a town builds (`style.rs`), its lots follow that: in line and all alike, or a bit out of line,
//! wall to wall, and with so many floors.

use crate::Dice;
use crate::geometry::{V2, along, gap, length};
use crate::ground::Kind;
use crate::quarters::Quarters;
use crate::raise::{Raising, Street};
use crate::steps::pause;
use crate::style::some;
use crate::thing::{Building, Lot, SourceId, Stand, Thing, Wall};

/// How far along a street a block goes, and the lane that ends it.
const BLOCK: f32 = 62.0;
const LANE: f32 = 4.0;
/// How deep a row of lots is, and how many rows go back from a street.
const ROW: f32 = 10.5;
const ROWS: u8 = 8;
/// How large a house is where the Atlas doesn't say: the least and the most, along its street and from front to back.
const WIDE: V2 = [7.5, 11.5];
const DEEP: V2 = [8.0, 9.6];
/// The same where all are alike.
const ALIKE: V2 = [(BLOCK - LANE) / 6.0, 9.0];
/// The most lots a row of one block can have; a lot's number counts through all the blocks before it.
const MOST_IN_BLOCK: u16 = 12;

/// Which cells are taken.
struct Taken(Vec<bool>);

pub(crate) async fn fill(r: &mut Raising<'_>) {
    let full = r.look.houses.unwrap_or(1.0);
    if full <= 0.0 {
        return;
    }
    let quarters = r.quarters();
    pause().await;
    let mut taken = Taken(
        r.ground
            .kinds
            .iter()
            .map(|k| !k.country() || k.wet() || *k == Kind::Cliff)
            .collect(),
    );
    for (at, far) in &r.kept {
        let g = &r.ground;
        let from = |v: f32, edge: f32| (((v - far - edge) / g.cell).max(0.0)) as usize;
        let to = |v: f32, edge: f32| (((v + far - edge) / g.cell).max(0.0)) as usize + 1;
        for z in from(at[1], g.z0)..to(at[1], g.z0).min(g.h) {
            for x in from(at[0], g.x0)..to(at[0], g.x0).min(g.w) {
                let index = z * g.w + x;
                taken.0[index] |= gap(g.spot(index), *at) < *far;
            }
        }
    }
    pause().await;
    for t in r.things.clone() {
        taken.take(r, [t.x, t.z], [t.w + 4.0, t.d.max(t.w * 0.2) + 4.0], t.turn);
    }
    if r.habits.strict.is_some() {
        // Wall to wall, nobody would squeeze through to a dock: its way to the street stays free.
        for p in &r.layout.places {
            let at = r.plan.ground(p.at);
            if let Some((street, ..)) = r.nearest_street(at) {
                let (m, long) = (along(at, street, 0.5), gap(at, street));
                let turn = (street[1] - at[1]).atan2(street[0] - at[0]);
                taken.take(r, m, [long + 4.0, 5.0], turn);
            }
        }
    }
    let mut streets: Vec<Street> = r
        .streets
        .iter()
        .filter(|s| s.is_street() && s.kind != "main-road" && !r.look.bare.contains(&s.id))
        .cloned()
        .collect();
    streets.sort_by(|a, b| a.id.cmp(&b.id));
    let sources: Vec<SourceId> = streets
        .iter()
        .map(|s| {
            let mut source = r.source_of(s.source);
            source.rule = Some("a house on a lot of this street, placed by this engine");
            r.add_source(source)
        })
        .collect();
    // Row by row through the whole city, so that a street's first row is never taken by another street's back row.
    for row in 0..ROWS {
        for (street, source) in streets.iter().zip(&sources) {
            for left in [true, false] {
                pause().await;
                fill_row(r, &mut taken, street, *source, left, row, (full, &quarters)).await;
            }
        }
    }
    for street in &streets {
        for left in [true, false] {
            pause().await;
            lay_lanes(r, &taken, street, left);
        }
    }
}

/// How far along a street a block of this town goes. Where all houses are alike, as many of them as come nearest to a usual
/// block fill it to the millimetre.
fn block_of(r: &Raising<'_>) -> f32 {
    match r.habits.wide {
        Some([wide, _]) if r.habits.strict == Some(true) => {
            ((BLOCK - LANE) / wide).round().max(1.0) * wide + LANE
        }
        _ => BLOCK,
    }
}

/// How far the middle of a row is from the middle of the street. Two rows stand back to back, then comes a lane.
fn row_offset(street: &Street, row: u8) -> f32 {
    street.half + 3.0 + ROW / 2.0 + f32::from(row) * ROW + f32::from(row / 2) * LANE
}

async fn fill_row(
    r: &mut Raising<'_>,
    taken: &mut Taken,
    street: &Street,
    source: SourceId,
    left: bool,
    row: u8,
    (full, quarters): (f32, &Option<Quarters>),
) {
    let family = Dice::new(&format!("{}/{}/lots", r.layout.id, street.id));
    let long = length(&street.line);
    let off = row_offset(street, row) * if left { -1.0 } else { 1.0 };
    let whole = block_of(r);
    for block in 0..(long / whole).ceil() as u16 {
        if block % 8 == 7 {
            pause().await;
        }
        let mut at = f32::from(block) * whole + LANE / 2.0;
        let end = (at + whole - LANE).min(long);
        // The ground of the house before, which the next one may touch where they stand wall to wall.
        let mut before: Vec<usize> = vec![];
        for n in 0..MOST_IN_BLOCK {
            let number = block * MOST_IN_BLOCK + n;
            let mut dice = family.numbered([i64::from(left), i64::from(row), i64::from(number)]);
            let strict = r.habits.strict == Some(true);
            // What the Atlas tells has dice of its own, so that a town without it stays as it is.
            let mut own = family.numbered([i64::from(left) + 2, i64::from(row), i64::from(number)]);
            let (mut w, mut d) = (some(WIDE, &mut dice), some(DEEP, &mut dice));
            if strict {
                [w, d] = ALIKE;
            }
            if r.habits.wide.is_some() || r.habits.deep.is_some() {
                let mut size = own.numbered([1, 0, 0]);
                w = r.habits.wide.map_or(w, |told| some(told, &mut size));
                // The rows are only so far apart.
                d = r
                    .habits
                    .deep
                    .map_or(d, |told| some(told, &mut size))
                    .min(ROW - 0.6);
            }
            // Those that are alike fill a block to the millimetre, but for the last bit of a number.
            let slack = if strict { 0.01 } else { 0.0 };
            if at + w > end + slack {
                break;
            }
            let (on, way) = spot_on(&street.line, at + w / 2.0);
            let garden = !dice.chance(0.94 * full);
            let mut m = [on[0] - way[1] * off, on[1] + way[0] * off];
            let glued = own.chance(r.habits.glued(m));
            at += w + if glued { 0.0 } else { 0.6 };
            if garden && !(glued && own.chance(full)) {
                before.clear();
                continue;
            }
            let mut turn = way[1].atan2(way[0]);
            if r.habits.strict == Some(false) {
                // A bit out of line: a step back from the street, and where it touches nobody a little askew.
                let back = own.between(-0.4, 1.4) * if left { -1.0 } else { 1.0 };
                m = [m[0] - way[1] * back, m[1] + way[0] * back];
                if !glued {
                    turn += own.between(-0.07, 0.07);
                }
            }
            if !taken.free(r, m, [w, d], turn, &before) {
                before.clear();
                continue;
            }
            before.clear();
            if glued {
                before.extend(cells(r, m, [w, d], turn).flatten());
            }
            taken.take(r, m, [w, d], turn);
            pave_around(r, m, [w, d], turn);
            let mut floors = if row < 3 && dice.chance(0.3) { 2 } else { 1 };
            if let Some(told) = r.habits.storeys(m, &mut own) {
                floors = told;
            }
            if r.plan.terraces.is_some() {
                floors += 1; // "Tall, boarded" (the Atlas's `towerHouse`): there is little room on a step.
            }
            // The front row's doors are on the street, and every other row's on the lane it has.
            let to_street = row == 0 || row.is_multiple_of(2);
            let stand = Stand::Building(Building {
                roof: quarters
                    .as_ref()
                    .and_then(|q| q.roof(m, r.roofs[0], &mut dice))
                    .unwrap_or_else(|| {
                        if strict {
                            r.roofs[0]
                        } else {
                            *dice.pick(&r.roofs)
                        }
                    }),
                wall: if strict {
                    Wall::White
                } else {
                    r.wall(&mut dice)
                },
                door: if to_street != left { 0 } else { 2 },
                floors,
                stilts: false,
                lamp: r.door_lamps(),
                gothic: None,
            });
            r.things.push(Thing {
                stand,
                x: m[0],
                z: m[1],
                w,
                d,
                turn,
                high: r.habits.high(floors, &mut own),
                source,
                lot: Some(Lot { left, row, number }),
            });
        }
    }
}

/// The lanes between the blocks and behind every second row, wherever no house stands.
fn lay_lanes(r: &mut Raising<'_>, taken: &Taken, street: &Street, left: bool) {
    let side = if left { -1.0 } else { 1.0 };
    let long = length(&street.line);
    let deepest = row_offset(street, ROWS - 1);
    let lane = |k: Kind| matches!(k, Kind::Floor).then_some(Kind::Lane);
    let mut spots = vec![];
    let whole = block_of(r);
    for block in 0..=(long / whole).ceil() as u16 {
        let (on, way) = spot_on(&street.line, (f32::from(block) * whole).min(long));
        let mut far = street.half;
        while far < deepest {
            spots.push([on[0] - way[1] * far * side, on[1] + way[0] * far * side]);
            far += 1.5;
        }
    }
    for row in (1..ROWS).step_by(2) {
        let off = (row_offset(street, row) + (ROW + LANE) / 2.0) * side;
        let mut at = 0.0;
        while at < long {
            let (on, way) = spot_on(&street.line, at);
            spots.push([on[0] - way[1] * off, on[1] + way[0] * off]);
            at += 1.5;
        }
    }
    for p in spots {
        if r.ground.index(p[0], p[1]).is_some_and(|i| !taken.0[i]) {
            r.ground.round(p, 1.4, &lane);
        }
    }
}

/// A spot this far along a line, and which way it runs there.
fn spot_on(line: &[V2], mut at: f32) -> (V2, V2) {
    let mut last = (line[0], [1.0, 0.0]);
    for s in line.windows(2) {
        let long = gap(s[0], s[1]);
        if long < 1e-4 {
            continue;
        }
        let way = [(s[1][0] - s[0][0]) / long, (s[1][1] - s[0][1]) / long];
        last = (s[1], way);
        if at <= long {
            return (along(s[0], s[1], at / long), way);
        }
        at -= long;
    }
    last
}

fn cells(r: &Raising<'_>, m: V2, [w, d]: V2, turn: f32) -> impl Iterator<Item = Option<usize>> {
    let step = r.ground.cell * 0.8;
    let (s, c) = turn.sin_cos();
    let (nx, nz) = ((w / step).ceil() as i32, (d / step).ceil() as i32);
    (0..=nz).flat_map(move |j| {
        (0..=nx).map(move |i| {
            let u = w * (i as f32 / nx as f32 - 0.5);
            let v = d * (j as f32 / nz as f32 - 0.5);
            r.ground.index(m[0] + u * c - v * s, m[1] + u * s + v * c)
        })
    })
}

impl Taken {
    /// Is its ground free, but for what the house before it has?
    fn free(&self, r: &Raising<'_>, m: V2, size: V2, turn: f32, before: &[usize]) -> bool {
        cells(r, m, size, turn).all(|i| i.is_some_and(|i| !self.0[i] || before.contains(&i)))
    }

    fn take(&mut self, r: &Raising<'_>, m: V2, size: V2, turn: f32) {
        for i in cells(r, m, size, turn).flatten() {
            self.0[i] = true;
        }
    }
}

/// Trodden ground around a house, so the blocks aren't meadows.
fn pave_around(r: &mut Raising<'_>, m: V2, [w, d]: V2, turn: f32) {
    let around: Vec<usize> = cells(r, m, [w + 6.0, d + 6.0], turn).flatten().collect();
    for i in around {
        if r.ground.kinds[i].country() && r.ground.kinds[i].walkable() {
            r.ground.kinds[i] = Kind::Floor;
        }
    }
}
