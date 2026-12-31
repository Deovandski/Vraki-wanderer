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
    pub(crate) fn pin(&self, p: V2) -> Pin {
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

/// The chart of a floor seen from above. `all` are the outlines on every floor of its building: one floor can have fewer
/// rooms than the next.
pub(crate) fn of_plan(
    view: &str,
    base: &Thing,
    rooms: Vec<(String, Vec<V2>)>,
    all: &[&Vec<V2>],
) -> Option<Chart> {
    let corners = || all.iter().flat_map(|r| r.iter());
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

    /// Where one stands to see a room of a view, and which way one looks: in a corner of it when the Atlas has its outline,
    /// or else where one comes in to its floor.
    pub fn enter_view(&self, pin: &Pin) -> Option<(V2, f32)> {
        let room = self.room_with(pin)?;
        let chart = room.chart.as_ref()?;
        let area = chart.rooms.iter().find(|r| Some(&r.0) == pin.room.as_ref());
        area.and_then(|(_, area)| self.corner(room, chart, area))
            .or_else(|| self.enter(&room.id))
    }

    /// The spot in an outline of a plan that is farthest from its middle and from where one sees it, and the way to look at that.
    fn corner(&self, room: &Room, chart: &Chart, area: &[V2]) -> Option<(V2, f32)> {
        const STEPS: u8 = 16;
        let ends = |i: usize| {
            let all = area.iter().map(|p| p[i]);
            all.fold([f32::MAX, f32::MIN], |a, v| [a[0].min(v), a[1].max(v)])
        };
        let (u, v) = (ends(0), ends(1));
        let on = |[a, b]: V2, n: u8| a + (b - a) * (f32::from(n) + 0.5) / f32::from(STEPS);
        let spot = |p: V2| chart.spot(p.map(f64::from));
        let middle = spot([u, v].map(|e| (e[0] + e[1]) / 2.0));
        let far = |p: &V2| (p[0] - middle[0]).hypot(p[1] - middle[1]);
        let free = |steps: u8| {
            (0..STEPS)
                .flat_map(|i| (0..STEPS).map(move |j| (i, j)))
                .map(|(i, j)| [on(u, i), on(v, j)])
                .filter(|p| inside(area, *p))
                .map(spot)
                // And not where a step to any side leads up the stairs or out of the door.
                .filter(|p| {
                    let step = |n: u8| (f32::from(n) * std::f32::consts::FRAC_PI_4).sin_cos();
                    let around = |far: f32, n: u8| [p[0] + step(n).0 * far, p[1] + step(n).1 * far];
                    let mut steps = (0..8).flat_map(|n| [0.0, 0.7, 1.4].map(|far| around(far, n)));
                    room.holds(*p) && steps.all(|q| self.through(q).is_none() && !self.at_a_door(q))
                })
                // With nothing right before one's eyes: 3.5 metres, and less in a small room.
                .filter(|p| {
                    let way = [0, 1].map(|i| (middle[i] - p[i]) / far(p).max(0.1));
                    let ahead = |n: u8| [0, 1].map(|i| p[i] + way[i] * f32::from(n) * 0.5);
                    let clear = (1..steps).all(|n| self.push_out(ahead(n), 0.1).is_none());
                    self.push_out(*p, 0.35).is_none() && clear
                })
                .max_by(|a, b| far(a).total_cmp(&far(b)))
        };
        let best = [8, 5, 3, 1].into_iter().find_map(free)?;
        Some((best, (middle[0] - best[0]).atan2(best[1] - middle[1])))
    }
}
