//! The four quarters of Forway, inside its outer ring.
//!
//! Each has a colour, as the four pillars of every embassy do: brown, red, blue and green, clockwise from the north west.
//! The Atlas names the ring and the roofs (`drafts/pixel.json`) and paints the ground between the houses in the quarter's
//! colour. So does this engine, once the houses stand and what is left between them is known.

use crate::Dice;
use crate::geometry::{V2, inside, middle};
use crate::ground::Kind;
use crate::raise::Raising;
use crate::thing::{Roof, Source, Stand};
use atlas::Origin;

/// Where a town's quarters are, and what they are roofed with.
pub(crate) struct Quarters {
    ring: Vec<V2>,
    at: V2,
    roofs: [Option<Roof>; 4],
}

impl Raising<'_> {
    /// The town's quarters, when the Atlas gives it some.
    pub(crate) fn quarters(&self) -> Option<Quarters> {
        let q = self.look.quarters.as_ref()?;
        let ring = self.streets.iter().find(|s| s.id == q.inside)?.line.clone();
        // They meet at the palace. The Atlas takes the middle of the ring's corners, which on its small picture is the same.
        let palace = self.things.iter().find(|t| t.stand == Stand::Palace);
        Some(Quarters {
            at: palace.map_or_else(|| middle(&ring), |t| [t.x, t.z]),
            ring,
            roofs: [0, 1, 2, 3].map(|n| Roof::named(&q.roofs[n])),
        })
    }
}

impl Quarters {
    /// The roof of a house that stands here: the quarter's own on two houses of three, the town's on the third.
    /// Nothing for a house outside the ring.
    pub fn roof(&self, m: V2, town: Roof, dice: &mut Dice) -> Option<Roof> {
        let own = self.roofs[quarter(m, self.at)]?;
        inside(&self.ring, m).then(|| *dice.pick(&[own, own, town]))
    }
}

/// Which quarter a spot is in, clockwise from the north west, seen from the middle.
fn quarter(p: V2, at: V2) -> usize {
    match (p[0] < at[0], p[1] < at[1]) {
        (true, true) => 0,
        (false, true) => 1,
        (false, false) => 2,
        (true, false) => 3,
    }
}

/// The part of an area that lies in one of the quarters around a spot.
pub(crate) fn part(area: &[V2], at: V2, n: usize) -> Vec<V2> {
    let (east, south) = [(false, false), (true, false), (true, true), (false, true)][n];
    let mut left = area.to_vec();
    for (axis, after) in [(0, east), (1, south)] {
        // How far a corner is on the side that stays.
        let far = |p: V2| (p[axis] - at[axis]) * if after { 1.0 } else { -1.0 };
        let corners = std::mem::take(&mut left);
        for (i, &a) in corners.iter().enumerate() {
            let b = corners[(i + 1) % corners.len()];
            let (fa, fb) = (far(a), far(b));
            if fa >= 0.0 {
                left.push(a);
            }
            if (fa >= 0.0) != (fb >= 0.0) {
                left.push(crate::geometry::along(a, b, fa / (fa - fb)));
            }
        }
    }
    left
}

/// Paves what lies between the houses and the streets of the quarters.
pub(crate) fn pave(r: &mut Raising<'_>) {
    let Some(q) = r.quarters() else {
        return;
    };
    for (n, kind) in Kind::QUARTERS.into_iter().enumerate() {
        let source = r.add_source(Source {
            part: None,
            item: "quarters".into(),
            label: kind.name().into(),
            origin: Origin::default(),
            rule: Some("paved wherever no house and no street is"),
            file: Some("drafts/pixel.json".into()),
        });
        let open = |k: Kind| k == Kind::Floor || (k.country() && k.walkable());
        r.lay_area(source, &part(&q.ring, q.at, n), kind, &open);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_parts_make_the_whole() {
        let square = [[-2.0, -2.0], [4.0, -2.0], [4.0, 4.0], [-2.0, 4.0]];
        let size = |a: &[V2]| {
            let twice: f32 = (0..a.len())
                .map(|i| (a[i], a[(i + 1) % a.len()]))
                .map(|(a, b)| a[0] * b[1] - b[0] * a[1])
                .sum();
            twice.abs() / 2.0
        };
        let sizes = [0, 1, 2, 3].map(|n| size(&part(&square, [0.0, 0.0], n)));
        assert_eq!(sizes, [4.0, 8.0, 16.0, 8.0]);
    }
}
