//! Ways that take one somewhere else at once: a way into a mountain, an elevator, stairs. The doors of houses aren't among
//! them: one opens those by hand (`doors.rs`).
//!
//! The ground of a town is flat, so whatever lies above or below it lies beside it here, and a passage joins the two.
//! Whoever walks over its line stands at its other end, and the time the way takes has gone by.

use crate::geometry::V2;
use crate::raise::Town;
use crate::thing::SourceId;

/// One way through, in one direction. The way back is another one.
#[derive(Debug, Clone, PartialEq)]
pub struct Passage {
    /// What it is: `into`, `out`, `elevator`, `stairs-up`, `stairs-down`, `ferry`, `upstairs`,
    /// `downstairs`, `lookout`, `lookout-down`, `terrace`, `terrace-in`, or
    /// `outside` for the way out of a mountain that a whole town lies in.
    pub kind: &'static str,
    /// The name of where it leads.
    pub name: String,
    /// The middle of the line one walks over.
    pub at: V2,
    /// Which way one walks over it, one metre long.
    pub way: V2,
    /// Half as long as the line is.
    pub half: f32,
    /// Where one stands then, and which way one looks.
    pub to: (V2, f32),
    /// How long it takes, in hours.
    pub hours: f32,
    /// Where it comes from.
    pub source: SourceId,
}

/// How far behind its line a passage still takes one.
const DEEP: f32 = 3.0;

impl Passage {
    /// Is somebody at this spot on their way through?
    pub fn takes(&self, p: V2) -> bool {
        let d = [p[0] - self.at[0], p[1] - self.at[1]];
        let on = d[0] * self.way[0] + d[1] * self.way[1];
        let aside = d[0] * self.way[1] - d[1] * self.way[0];
        (0.0..DEEP).contains(&on) && aside.abs() <= self.half
    }
}

impl Town {
    /// The passage that takes whoever stands here.
    pub fn through(&self, p: V2) -> Option<&Passage> {
        // A door's line reaches through the wall, but only who stands on its own side comes to it.
        self.passages
            .iter()
            .find(|w| w.takes(p) && self.room_at(w.at) == self.room_at(p))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_who_walks_over_the_line_is_taken() {
        let w = Passage {
            kind: "into",
            name: String::new(),
            at: [10.0, 5.0],
            way: [0.0, -1.0],
            half: 2.0,
            to: ([0.0, 0.0], 0.0),
            hours: 0.0,
            source: 0,
        };
        assert!(w.takes([11.5, 4.9]));
        assert!(!w.takes([11.5, 5.1]), "before it");
        assert!(!w.takes([12.5, 4.5]), "beside it");
        assert!(!w.takes([10.0, 1.0]), "far behind it");
    }
}
