//! A town with the land around it, as one land to walk on.

use crate::{Land, Spot};
use land::{Around, Piece, Seat};
use town::{Kind, Solid, Town};

/// The land around a town, in the metres of that town. Its height is counted from the town's.
#[derive(Clone, Copy)]
pub struct Field<'a> {
    /// All of the land.
    pub land: &'a land::Land,
    /// What the Atlas says the ground is.
    pub scenery: &'a atlas::Scenery,
    /// The pieces that are raised.
    pub around: &'a Around,
    /// Where the town lies on it.
    pub seat: &'a Seat,
    /// Is somebody out there ([`Town::out`])?
    pub out: bool,
}

/// So near a town, in metres, there is only land beyond its edge. Farther out its floors over the ground lie in the same
/// place, and which of the two it is depends on where one came from.
pub const NEAR_THE_EDGE: f64 = 300.0;

impl Field<'_> {
    /// Is a spot outside the ground of the town, and not in a room that lies beside it?
    pub fn outside(&self, at: Spot) -> bool {
        let off = self.off(at);
        off > 0.0 && (self.out || off < NEAR_THE_EDGE)
    }

    /// How far a spot is from the ground of the town: less than nothing on it.
    pub fn off(&self, at: Spot) -> f64 {
        self.seat.off(self.seat.there(at))
    }

    fn piece(&self, at: Spot) -> Option<(&Piece, Spot)> {
        let there = self.seat.there(at);
        let piece = self.around.at(there)?;
        let from = piece.corner();
        Some((piece, [there[0] - from[0], there[1] - from[1]]))
    }

    /// How high the ground is over the ground of the town.
    pub fn height(&self, at: Spot) -> f64 {
        let high = match self.piece(at) {
            Some((piece, [x, z])) => piece.height(x, z),
            None => self.land.height(self.scenery, self.seat.there(at)),
        };
        high - self.seat.level
    }

    /// What one walks on there.
    pub fn kind(&self, at: Spot) -> Kind {
        match self.piece(at) {
            Some((piece, [x, z])) => piece.kind(x, z),
            None => self.land.kind(self.scenery, self.seat.there(at)),
        }
    }

    /// The nearest tree that somebody this wide touches: its middle, how thick it is there, and how high it stands.
    fn tree(&self, at: Spot, body: f64) -> Option<(Spot, f64, f64)> {
        let (piece, [x, z]) = self.piece(at)?;
        let trees = piece.things.iter().filter_map(|(t, high)| {
            let off = [f64::from(t.x) - x, f64::from(t.z) - z];
            // Most of them are far away.
            if off.iter().any(|v| v.abs() > 2.0 + body) {
                return None;
            }
            let Some(Solid::Round { r, .. }) = Solid::of(t) else {
                return None;
            };
            let foot = f64::from(r);
            let far = off[0].hypot(off[1]);
            let top = f64::from(high + t.high) - self.seat.level;
            (far < foot + body).then_some((far, ([at[0] + off[0], at[1] + off[1]], foot, top)))
        });
        trees.min_by(|a, b| a.0.total_cmp(&b.0)).map(|t| t.1)
    }

    /// Whatever people have built around here that one bumps into, in the metres of the town, and how high its top is.
    fn built(&self, at: Spot, body: f64) -> impl Iterator<Item = (Spot, Solid, f64)> {
        // The largest of them is an inn.
        const REACH: f64 = 12.0;
        let all = self.land.built(self.seat.there(at), REACH + body);
        all.flat_map(|b| {
            let from = self.seat.own(b.at);
            let high = b.high - self.seat.level;
            b.solids()
                .map(move |(s, top)| (from, s, high + f64::from(top)))
        })
    }

    /// Where somebody has to go who stands in a wall.
    fn out_of_a_wall(&self, at: Spot, body: f64) -> Option<Spot> {
        self.built(at, body).find_map(|(from, solid, _)| {
            let own = [0, 1].map(|i| (at[i] - from[i]) as f32);
            let to = solid.push_out(own, body as f32)?;
            Some([0, 1].map(|i| from[i] + f64::from(to[i])))
        })
    }

    /// How high the ground is here, or the crown of a tree over it, or a roof.
    pub fn top(&self, at: Spot, body: f64) -> f64 {
        let ground = self.height(at);
        let built = self.built(at, body).filter_map(|(from, solid, top)| {
            let own = [0, 1].map(|i| (at[i] - from[i]) as f32);
            // An inn has its roof over that, and a tower its mirror.
            (solid.push_out(own, body as f32 + 0.5)).map(|_| top + 4.5)
        });
        let ground = built.fold(ground, f64::max);
        let Some((piece, [x, z])) = self.piece(at) else {
            return ground;
        };
        let crowns = piece.things.iter().filter_map(|(t, high)| {
            let reach = f64::from(t.w) * 0.35 + body;
            let near = (f64::from(t.x) - x).abs() < reach && (f64::from(t.z) - z).abs() < reach;
            near.then(|| f64::from(high + t.high) - self.seat.level)
        });
        crowns.fold(ground, f64::max)
    }

    /// Can one stand here?
    pub fn free(&self, at: Spot, body: f64) -> bool {
        self.kind(at).walkable()
            && self.tree(at, body).is_none()
            && self.out_of_a_wall(at, body).is_none()
    }

    /// The nearest spot out here where one can stand, looking outwards in rings.
    pub fn landing(&self, at: Spot, body: f64) -> Option<Spot> {
        let rings = (0..400).map(|n| f64::from(n) * 2.0);
        rings.into_iter().find_map(|far| {
            (0..24)
                .map(|n| f64::from(n) * std::f64::consts::TAU / 24.0)
                .map(|a| [at[0] + a.sin() * far, at[1] - a.cos() * far])
                .find(|q| self.outside(*q) && self.free(*q, body))
        })
    }
}

/// A town, and the land around it where there is one.
#[derive(Clone, Copy)]
pub struct Open<'a> {
    /// The town.
    pub town: &'a Town,
    /// Nothing for a town inside a mountain.
    pub field: Option<Field<'a>>,
}

impl<'a> Open<'a> {
    /// The land here, when one is outside the ground of the town.
    pub fn out(&self, at: Spot) -> Option<&Field<'a>> {
        self.field.as_ref().filter(|f| f.outside(at))
    }
}

impl Land for Open<'_> {
    fn holds(&self, at: Spot) -> bool {
        match self.out(at) {
            Some(field) => field.kind(at).walkable(),
            None => Land::holds(self.town, at),
        }
    }

    fn height(&self, at: Spot) -> f32 {
        match self.out(at) {
            Some(field) => field.height(at) as f32,
            None => Land::height(self.town, at),
        }
    }

    fn step(&self, at: Spot, from: f64) -> f64 {
        match self.out(at) {
            Some(_) => 0.0,
            None => Land::step(self.town, at, from),
        }
    }

    fn push_out(&self, at: Spot, up: f64, body: f64) -> Option<Spot> {
        let Some(field) = self.out(at) else {
            return Land::push_out(self.town, at, up, body);
        };
        if let Some(to) = field.out_of_a_wall(at, body) {
            return Some(to);
        }
        let (tree, foot, _) = field.tree(at, body)?;
        let off = [at[0] - tree[0], at[1] - tree[1]];
        let far = off[0].hypot(off[1]).max(1e-6);
        let to = foot + body + 1e-6;
        Some([tree[0] + off[0] / far * to, tree[1] + off[1] / far * to])
    }

    fn climbs(&self, at: Spot, up: f64) -> Option<(Spot, f64)> {
        match self.out(at) {
            Some(_) => None,
            None => Land::climbs(self.town, at, up),
        }
    }
}
