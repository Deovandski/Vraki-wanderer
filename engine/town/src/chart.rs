//! Where a spot is in the Atlas's own numbers, and back.
//!
//! A town is in the units of its layout. Inside Sanbi Castle's walls, and in the rooms that the Atlas has a plan of, a
//! spot is in the units of that plan. This is how one says where somebody stood to see a picture of the novels
//! (`world/waypoints.json` in the Atlas).

use crate::geometry::{V2, inside};
use crate::thing::Thing;
use crate::{Room, Town};

/// A view of the Atlas, and how it lies in the town.
#[derive(Debug, Clone)]
pub struct Chart {
    /// Its id.
    pub view: String,
    /// The middle of the view, in its own units, and where that is in the town, in metres.
    pub(crate) middle: [V2; 2],
    /// How far it is turned.
    pub(crate) turn: f32,
    /// Metres in a unit, to the right and to the back. Nothing for a building that is cut open: its plan has no depth.
    pub(crate) unit: [Option<f32>; 2],
    /// How far it reaches from its middle, in units.
    pub(crate) half: V2,
    /// What has an id in it: rooms, with their outlines. A floor of a building that is cut open has none.
    pub(crate) rooms: Vec<(String, Vec<V2>)>,
}

/// A spot as the Atlas has it.
#[derive(Debug, Clone, PartialEq)]
pub struct Pin {
    /// Whose units `at` is in: a layout, or a second view of a place.
    pub view: String,
    /// The room, or the floor.
    pub room: Option<String>,
    /// Where it is.
    pub at: [f64; 2],
}

impl Chart {
    /// A spot of the town, in the view's units.
    fn pin(&self, p: V2) -> Pin {
        let (s, c) = self.turn.sin_cos();
        let d = [p[0] - self.middle[1][0], p[1] - self.middle[1][1]];
        let own = [d[0] * c + d[1] * s, d[1] * c - d[0] * s];
        let at = [0, 1].map(|i| {
            let far = self.unit[i].map_or(0.0, |unit| own[i] / unit);
            self.middle[0][i] + far.clamp(-self.half[i], self.half[i])
        });
        let room = self.rooms.iter().find(|(_, area)| match area.as_slice() {
            [] => true,
            area => inside(area, at),
        });
        Pin {
            view: self.view.clone(),
            room: room.map(|(id, _)| id.clone()),
            at: at.map(f64::from),
        }
    }

    /// Where a spot of the view is in the town.
    pub(crate) fn spot(&self, at: [f64; 2]) -> V2 {
        let own = [0, 1].map(|i| {
            let far = at[i] as f32 - self.middle[0][i];
            self.unit[i].map_or(0.0, |unit| far * unit)
        });
        let (s, c) = self.turn.sin_cos();
        [
            self.middle[1][0] + own[0] * c - own[1] * s,
            self.middle[1][1] + own[0] * s + own[1] * c,
        ]
    }

    fn has(&self, p: V2) -> bool {
        let own = self.spot([0, 1].map(|i| f64::from(self.middle[0][i])));
        let far = [0, 1].map(|i| (p[i] - own[i]).abs() / self.unit[i].unwrap_or(1.0));
        // An oval with full corners, as the castle's walls: a power of 3 where a circle has 2.
        (far[0] / self.half[0]).powi(3) + (far[1] / self.half[1]).powi(3) < 1.0
    }
}

/// The chart of a floor seen from above.
pub(crate) fn of_plan(view: &str, base: &Thing, rooms: Vec<(String, Vec<V2>)>) -> Option<Chart> {
    let corners = || rooms.iter().flat_map(|r| r.1.iter());
    let low = corners().fold([f32::MAX; 2], |a, p| [a[0].min(p[0]), a[1].min(p[1])]);
    let high = corners().fold([f32::MIN; 2], |a, p| [a[0].max(p[0]), a[1].max(p[1])]);
    let half = [0, 1].map(|i| (high[i] - low[i]) / 2.0);
    (half[0] > 0.0 && half[1] > 0.0).then(|| Chart {
        view: view.to_string(),
        middle: [[low[0] + half[0], low[1] + half[1]], [base.x, base.z]],
        turn: base.turn,
        unit: [Some(base.w / 2.0 / half[0]), Some(base.d / 2.0 / half[1])],
        half,
        rooms,
    })
}

/// The chart of one floor of a building that is cut open: how far to the right, and the line that feet stand on.
pub(crate) fn of_cut(base: &Thing, floor: &atlas::Floor, wide: V2) -> Chart {
    let half = (wide[1] - wide[0]).max(1.0) / 2.0;
    Chart {
        view: floor.view.clone(),
        middle: [[wide[0] + half, floor.y], [base.x, base.z]],
        turn: base.turn,
        unit: [Some(base.w / 2.0 / half), None],
        half: [half, 0.0],
        rooms: vec![(floor.id.clone(), vec![])],
    }
}

impl Town {
    fn room_with(&self, pin: &Pin) -> Option<&Room> {
        self.rooms.iter().find(|r| {
            let chart = r.chart.as_ref();
            chart.is_some_and(|c| {
                // A plan of a floor is a view of its own. Floors that are cut open share one.
                let cut = c.unit[1].is_none();
                c.view == pin.view
                    && (!cut || c.rooms.iter().any(|r| Some(&r.0) == pin.room.as_ref()))
            })
        })
    }

    /// A spot in the Atlas's own numbers. Nothing for a floor that it has no plan of.
    pub fn pin(&self, p: [f64; 2]) -> Option<Pin> {
        let near = p.map(|v| v as f32);
        if let Some(n) = self.room_at(near) {
            let room = &self.rooms[n];
            if let Some(chart) = &room.chart {
                return Some(chart.pin(near));
            }
            if room.away != [0.0; 2] {
                return None;
            }
        } else if let Some(grounds) = self.grounds.as_ref().filter(|g| g.has(near)) {
            return Some(grounds.pin(near));
        }
        Some(Pin {
            view: self.id.clone(),
            room: None,
            at: self.plan.layout(p[0], p[1]),
        })
    }

    /// Where a spot of the Atlas is here. Nothing when it is in a view that the town doesn't have.
    pub fn unpin(&self, pin: &Pin) -> Option<V2> {
        if pin.view == self.id {
            return Some(self.plan.ground(pin.at));
        }
        if let Some(grounds) = self.grounds.as_ref().filter(|g| g.view == pin.view) {
            return Some(grounds.spot(pin.at));
        }
        Some(self.room_with(pin)?.chart.as_ref()?.spot(pin.at))
    }

    /// Where one stands who has just come in to a room of a view, and which way one looks.
    pub fn enter_view(&self, pin: &Pin) -> Option<(V2, f32)> {
        let id = &self.room_with(pin)?.id;
        self.enter(id)
    }
}
