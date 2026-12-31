//! Out of the town: the land around it, and the way to the next one.

use crate::{FAR, Painter, Wanderer, words};
use atlas::{Climate, View};
use land::{Around, Land, Outline, PIECE};
use look::{Roofs, Scene};
use town::{Kind, Town};
use walk::{Field, NEAR_THE_EDGE, Open, Sky, Spot};
use wasm_bindgen::prelude::*;

/// How far one sees with a graphics card, in metres: "We can definitely do 3x distance view" (Deovandski, 2026-12-31, by
/// what his phone showed). The processor paints as far as before.
const FAR_OUT: f32 = 3.0 * FAR;
/// A town is raised when its ground is this much farther away than one sees, in metres.
const BEFORE: f64 = 260.0;
/// So much nearer another town has to be than the one that is raised already.
const NEARER: f64 = 150.0;
/// How near one comes to a circle on the way, on foot and in the air, in metres.
const AT_A_CIRCLE: [f64; 2] = [45.0, 140.0];
/// How much of a day it takes from one circle to the next. In the air it is half of one, as the Atlas has it for the
/// Winga mail (`world/travel.json`).
const DAYS: [f64; 2] = [1.0, 0.5];
/// How many cells the map of the land has, and how wide one is, in metres.
const MAP: [usize; 2] = [170, 120];
const MAP_CELL: f64 = 7.0;

/// A town that is raised, and nobody is there yet.
pub struct Next {
    pub scene: Scene,
    pub view: Option<View>,
    pub climate: Option<(Spot, Climate)>,
}

/// How high everything is for whoever flies over it.
pub struct Heights<'a> {
    pub open: Open<'a>,
    pub roofs: &'a Roofs,
}

impl Sky for Heights<'_> {
    fn open(&self, at: Spot) -> bool {
        let here = at.map(|v| v as f32);
        match self.open.field {
            Some(field) => {
                field.outside(at) && field.land.holds(field.seat.there(at))
                    || !field.outside(at) && self.open.town.under_the_sky(here)
            }
            None => self.open.town.open_sky(here),
        }
    }

    fn top(&self, at: Spot, body: f64) -> f64 {
        let roof = f64::from(self.roofs.top(at.map(|v| v as f32), body as f32));
        match self.open.out(at) {
            Some(field) => field.top(at, body).max(roof),
            None => roof,
        }
    }

    fn floor(&self, at: Spot) -> f64 {
        self.open.out(at).map_or(0.0, |field| field.height(at))
    }

    fn ground(&self, at: Spot) -> Spot {
        let out = self.open.out(at).and_then(|field| field.landing(at, 0.5));
        out.unwrap_or_else(|| self.open.town.landing(at.map(|v| v as f32)).map(f64::from))
    }
}

#[wasm_bindgen]
impl Wanderer {
    /// Takes the land between the towns: the file `land.json` of `inspect pack`. Without it a town ends at its edge.
    pub fn spread(&mut self, outline: &str) -> Result<(), JsValue> {
        let outline: Outline = serde_json::from_str(outline)
            .map_err(|e| JsValue::from_str(&format!("land.json: {e}")))?;
        self.land = Some(Land::new(
            outline,
            &self.heavens.ground,
            &self.country.scenery,
        ));
        Ok(())
    }

    /// The town that one is at, or that is the nearest.
    pub fn place(&self) -> String {
        self.scene
            .as_ref()
            .map_or(String::new(), |s| s.town.id.clone())
    }

    /// The town that should be raised next, because one comes near it. The page fetches its files for
    /// [`Wanderer::prepare`]. Nothing most of the time.
    pub fn wants(&self) -> String {
        let Some((land, there)) = self.land.as_ref().zip(self.on_the_land()) else {
            return String::new();
        };
        let raised = self.next.as_ref().map(|n| n.scene.town.id.as_str());
        let have = self.coming.as_ref().map(|c| c.id.as_str()).or(raised);
        let here = self.place();
        let off = |id: &str| land.seat(id).map(|s| s.off(there));
        let reach = f64::from(self.sees_as_far_as(0.0)) + BEFORE;
        let others = land.seats().iter().filter(|s| {
            !s.site.closed
                && s.site.id != here
                && Some(s.site.id.as_str()) != have
                && Some(s.site.id.as_str()) != raised
        });
        let nearest = others.map(|s| (s.off(there), &s.site.id));
        let nearest = nearest.min_by(|a, b| a.0.total_cmp(&b.0));
        let already = have.and_then(off).unwrap_or(f64::INFINITY);
        nearest
            .filter(|(away, _)| *away < reach && *away < already - NEARER)
            .map_or_else(String::new, |n| n.1.clone())
    }

    /// The town inside a mountain whose foot one stands at, on one's own feet. One goes in by its gate.
    pub fn enters(&self) -> String {
        const REACH: f64 = 4.0;
        if self.flies() || self.ride.is_some() || self.drive.is_some() {
            return String::new();
        }
        let Some((land, there)) = self.land.as_ref().zip(self.on_the_land()) else {
            return String::new();
        };
        let mut closed = land.seats().iter().filter(|s| s.site.closed);
        closed
            .find(|s| s.off(there) < REACH)
            .map_or_else(String::new, |s| s.site.id.clone())
    }

    /// Is one out on the land, beyond the ground of the town?
    pub fn outside(&self) -> bool {
        let scene = self.scene.as_ref();
        scene.is_some_and(|s| self.open_country(s).out(self.walker.at).is_some())
    }

    /// The land around the walker from above, who is in the middle of it: like [`Wanderer::ground_map`].
    pub fn land_map(&self) -> Vec<u8> {
        let Some(scene) = &self.scene else {
            return vec![];
        };
        let Some(field) = self.open_country(scene).field else {
            return vec![];
        };
        let mut out = Vec::with_capacity(8 + MAP[0] * MAP[1] * 4);
        out.extend(MAP.iter().flat_map(|n| (*n as u32).to_le_bytes()));
        let next = self.next.as_ref().map(|n| &n.scene.town);
        let next = next.and_then(|t| Some((t, field.land.seat(&t.id)?)));
        for j in 0..MAP[1] {
            for i in 0..MAP[0] {
                let off = [(i, MAP[0]), (j, MAP[1])]
                    .map(|(n, all)| (n as f64 + 0.5 - all as f64 / 2.0) * MAP_CELL);
                let at = [self.walker.at[0] + off[0], self.walker.at[1] + off[1]];
                let there = field.seat.there(at);
                let kind = if !field.outside(at) {
                    scene.town.ground.at(at[0] as f32, at[1] as f32)
                } else if let Some((town, seat)) = next.filter(|n| n.1.off(there) < 0.0) {
                    let own = seat.own(there);
                    town.ground.at(own[0] as f32, own[1] as f32)
                } else if let Some(piece) = self.around.at(there) {
                    let from = piece.corner();
                    piece.kind(there[0] - from[0], there[1] - from[1])
                } else {
                    let map = there.map(|v| v / land::SCALE);
                    Kind::of_letter(self.country.scenery.at(map))
                };
                let c = look::palette::ground(kind)[0];
                out.extend([(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]);
            }
        }
        out
    }
}

impl Wanderer {
    /// Everything about a town that was raised.
    pub(crate) fn settle(&self, town: Town, view: Option<View>) -> Result<Next, JsValue> {
        let climate = match self.heavens.spots.get(&town.id) {
            Some((at, zone)) => Some((
                *at,
                self.heavens.weathers.place(&town.id, zone).map_err(words)?,
            )),
            None => None,
        };
        let mut scene = Scene::new(town);
        scene.meet(&self.bodies);
        Ok(Next {
            scene,
            view,
            climate,
        })
    }

    /// A town with the land around it. A town inside a mountain has none.
    pub(crate) fn open_country<'a>(&'a self, scene: &'a Scene) -> Open<'a> {
        let land = self.land.as_ref();
        let seat = land.and_then(|l| l.seat(&scene.town.id));
        let field = land.zip(seat.filter(|s| !s.site.closed));
        Open {
            town: &scene.town,
            field: field.map(|(land, seat)| Field {
                land,
                scenery: &self.country.scenery,
                around: &self.around,
                seat,
                out: scene.town.out,
            }),
        }
    }

    /// Where one is on the land. Nothing inside a mountain.
    pub(crate) fn on_the_land(&self) -> Option<Spot> {
        let scene = self.scene.as_ref()?;
        let field = self.open_country(scene).field?;
        Some(field.seat.there(scene.town.really_at(self.walker.at)))
    }

    /// Where one is on the world map, in its pixels, for somebody out on the land.
    pub(crate) fn on_the_world_map(&self) -> Option<Spot> {
        let there = self.on_the_land().filter(|_| self.outside())?;
        Some(there.map(|v| v / land::SCALE))
    }

    /// How far one sees with the eyes this high over the ground.
    pub(crate) fn sees_as_far_as(&self, eye: f32) -> f32 {
        let scene = self.scene.as_ref();
        let field = scene.and_then(|s| self.open_country(s).field);
        let Some(field) = field else {
            return look::far(eye, self.far);
        };
        let ground = field.height(self.walker.at).max(0.0) as f32;
        let ground = if field.outside(self.walker.at) {
            ground
        } else {
            0.0
        };
        let usual = look::far(eye - ground, self.far);
        match self.painter {
            Painter::Gl(_) => usual.max(FAR_OUT),
            Painter::Soft(..) => usual,
        }
    }

    /// Raises the land around the walker: a piece in every frame, or at once all that is near.
    pub(crate) fn spread_out(&mut self, at_once: bool) {
        let far = f64::from(self.sees_as_far_as(0.0));
        let Some((land, there)) = self.land.as_ref().zip(self.on_the_land()) else {
            self.around = Around::default();
            return;
        };
        let scenery = &self.country.scenery;
        if at_once {
            let near = far.min(f64::from(FAR));
            self.around.keep(land, scenery, there, near, usize::MAX);
        }
        self.around.keep(land, scenery, there, far, 1);
    }

    /// What comes of having gone on: more land, a day for every circle, and the next town.
    pub(crate) fn get_on(&mut self) {
        self.pass_by();
        self.went();
        self.spread_out(false);
        self.count_circles();
        self.cross_over();
        self.come_on();
    }

    /// Tells the town whether one is out on the land, after a step.
    pub(crate) fn went(&mut self) {
        let Some(scene) = &self.scene else { return };
        let field = self.open_country(scene).field;
        let off = field.map_or(0.0, |f| f.off(self.walker.at));
        // Farther out nobody comes from one to the other on their feet.
        if off < NEAR_THE_EDGE {
            self.set_out(off > 0.0);
        }
    }

    /// The same for somebody who is put at a spot.
    pub(crate) fn is_put(&mut self, at: Spot) {
        self.set_out(false);
        let Some(scene) = &self.scene else { return };
        let off = self.open_country(scene).field.map_or(0.0, |f| f.off(at));
        let room = scene.town.room_at(at.map(|v| v as f32));
        self.set_out(off > 0.0 && room.is_none());
    }

    /// Takes somebody to a spot of the town. Out on the land its rooms have to be found too.
    pub(crate) fn find_in_town<T>(&mut self, go: impl FnOnce(&mut Wanderer) -> T) -> T {
        let was = (self.walker.at, self.set_out(false));
        let found = go(self);
        if self.walker.at == was.0 {
            self.set_out(was.1);
        } else {
            self.is_put(self.walker.at);
        }
        found
    }

    /// Changes whether one is out there, and says what it was.
    pub(crate) fn set_out(&mut self, out: bool) -> bool {
        let town = self.scene.as_mut().map(|s| &mut s.town.out);
        town.is_some_and(|before| std::mem::replace(before, out))
    }

    fn count_circles(&mut self) {
        if !self.outside() {
            return;
        }
        let Some((land, there)) = self.land.as_ref().zip(self.on_the_land()) else {
            return;
        };
        let how = usize::from(self.flies());
        let far = |c: &land::Circle| (c.at[0] - there[0]).hypot(c.at[1] - there[1]);
        let here = land.circles().iter().find(|c| far(c) < AT_A_CIRCLE[how]);
        let Some(circle) = here.map(|c| c.id).filter(|id| self.stage.0 != Some(*id)) else {
            return;
        };
        self.stage = (Some(circle), self.stage.1 + DAYS[how]);
        if self.stage.1 >= 1.0 {
            self.stage.1 -= 1.0;
            self.clock.pass(24.0);
            self.company.skip(1.0);
        }
    }

    /// Whoever is nearer to the next town than to this one is at that one from now on. Nothing jumps: only the metres
    /// are counted from another spot.
    fn cross_over(&mut self) {
        let Some((land, there)) = self.land.as_ref().zip(self.on_the_land()) else {
            return;
        };
        let (Some(here), Some(next)) = (&self.scene, &self.next) else {
            return;
        };
        let (Some(from), Some(to)) = (land.seat(&here.town.id), land.seat(&next.scene.town.id))
        else {
            return;
        };
        if to.off(there) >= from.off(there) || from.off(there) <= 0.0 {
            return;
        }
        let up = from.level - to.level;
        self.walker.at = to.own(there);
        if let Some(flight) = &mut self.walker.flight {
            flight.height += up;
        }
        let Some(next) = self.next.take() else { return };
        let left = Next {
            scene: next.scene,
            view: next.view,
            climate: next.climate,
        };
        let old = Next {
            scene: match self.scene.replace(left.scene) {
                Some(scene) => scene,
                None => return,
            },
            view: std::mem::replace(&mut self.view, left.view),
            climate: std::mem::replace(&mut self.climate, left.climate),
        };
        self.next = Some(old);
        self.roofs = Roofs::default();
        self.dressed_at = None;
        match &mut self.painter {
            Painter::Gl(gl) => gl.cross(),
            Painter::Soft(soft, _) => soft.cross(),
        }
    }

    /// What one reads out on the land.
    pub(crate) fn signpost(&self) -> String {
        let field = |s| self.open_country(s).field;
        let Some(field) = self.scene.as_ref().and_then(field) else {
            return String::new();
        };
        let vista = look::Vista {
            around: &self.around,
            seat: field.seat,
        };
        look::read_beside_the_road(&vista, &self.camera()).unwrap_or_default()
    }

    /// What one stands at, out on the land: a circle on a road.
    pub(crate) fn near_out_there(&self) -> String {
        const REACH: f64 = 25.0;
        let Some((land, there)) = self.land.as_ref().zip(self.on_the_land()) else {
            return String::new();
        };
        let far = |c: &land::Circle| (c.at[0] - there[0]).hypot(c.at[1] - there[1]);
        let here = land.circles().iter().find(|c| far(c) < REACH);
        here.map_or_else(String::new, |c| {
            format!("circle-{}\t{}\tcircle\t", c.id, c.id)
        })
    }

    /// The lines of the debug screen about the land.
    pub(crate) fn told_of_the_land(&self) -> Vec<(&'static str, String)> {
        let Some((land, there)) = self.land.as_ref().zip(self.on_the_land()) else {
            return vec![];
        };
        let scenery = &self.country.scenery;
        let map = there.map(|v| v / land::SCALE);
        let [i, j] = there.map(|v| (v / PIECE).floor() as i32);
        let high = land.height(scenery, there);
        let real = self.heavens.metres_per_pixel / 1000.0;
        let far = |at: Spot| (at[0] - there[0]).hypot(at[1] - there[1]) / land::SCALE * real;
        let circle = land.circles().iter().map(|c| (far(c.at), c.id));
        let circle = circle.min_by(|a, b| a.0.total_cmp(&b.0));
        let next = land.seats().iter().filter(|s| s.site.id != self.place());
        let next = next.map(|s| (far(s.at), &s.site.id));
        let next = next.min_by(|a, b| a.0.total_cmp(&b.0));
        let row = (map[1] / 2.0).floor();
        let mut lines = vec![
            (
                "land",
                format!(
                    "square {i}, {j}, {} raised, {high:.0} m over the sea",
                    self.around.len()
                ),
            ),
            ("on the road", self.company.words(land, there)),
            (
                "country",
                format!(
                    "{}, row {row} of drafts/scenery.json; the shape of the hills is this engine's own",
                    Kind::of_letter(scenery.at(map)).name()
                ),
            ),
        ];
        if let Some((km, id)) = circle {
            lines.push(("nearest circle", format!("{id}, {km:.0} km on the Atlas")));
        }
        if let Some(coming) = &self.coming {
            lines.push((
                "on its way",
                format!("{}, a little in every frame", coming.id),
            ));
        }
        if let Some((km, id)) = next {
            lines.push((
                "nearest other town",
                format!("{id}, {km:.0} km on the Atlas"),
            ));
        }
        lines
    }
}
