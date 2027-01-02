//! The engine in a browser. The page makes one [`Wanderer`], gives it the Atlas's files, and asks it for a picture every
//! frame. The page owns the keys, the thumbs and the words; everything about the world is in here.

mod clock;
mod coming;
mod company;
mod debug;
mod extras;
mod gl;
mod heard;
mod out;
mod rides;
mod shaders;
mod trip;

use atlas::{
    Calendar, Climate, Creatures, Crowd, Faces, Folk, Ground, Homes, Houses, Listed, Looks, Model,
    Roster, Rows, Scenery, Season, Seasons, Shops, Sides, Sky, Sort, Things, Turn, View, Weather,
    Weathers, Wind,
};
use coming::Coming;
use gl::GlPainter;
use land::{Around, Distance, Land};
use look::{
    Air, Beyond, Bodies, Camera, Dress, Light, Mesh, Moving, Myself, Quality, Ridden, Roofs, Scene,
    Watching, textures,
};
use out::{Heights, Next};
use serde_json::json;
use soft::Soft;
use std::collections::HashMap;
use std::sync::Arc;
use town::{BIG_WINGA, Country, Mark, Shape, Steed};
use walk::{Clock, Intent, Purse, Sky as _, Walker, Wings};
use wasm_bindgen::prelude::*;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, ImageData};

/// Who paints: WebGL on one canvas, or the processor on another.
enum Painter {
    Gl(Box<GlPainter>),
    Soft(Box<Soft>, CanvasRenderingContext2d),
}

/// The engine: a country, the town one is in, and somebody walking through it.
#[wasm_bindgen]
pub struct Wanderer {
    painter: Painter,
    country: Arc<Country>,
    heavens: Heavens,
    scene: Option<Scene>,
    /// The land between the towns, once the page has given it.
    land: Option<Land>,
    /// Its pieces around the walker.
    around: Around,
    /// The land beyond them, in wide tiles.
    distance: Distance,
    /// The time that a frame has for what isn't there yet.
    spare: clock::Spare,
    /// The town that one comes to, raised before one is there. After that it is the one that one left.
    next: Option<Next>,
    /// The one after that, as far as it is raised.
    coming: Option<Coming>,
    /// The circle that one was at last, and how much of a day the way took since the last one.
    stage: (Option<u32>, f64),
    /// The people whose models were brought.
    bodies: Bodies,
    view: Option<View>,
    walker: Walker,
    /// Seconds since the walker let go of the frame at the top of a zip line, while they are on it.
    ride: Option<f32>,
    /// On a wagon or a boat of the kingdom.
    drive: Option<rides::Drive>,
    shores: rides::Shores,
    journey: trip::Way,
    purse: Purse,
    company: company::Company,
    /// How high everything is, for whoever flies over it.
    roofs: Roofs,
    clock: Clock,
    textures: Vec<u8>,
    width: usize,
    raised_in: f64,
    /// How far one sees inside a mountain, and with the software painter.
    far: f32,
    /// How far one sees with a graphics card, and how far away one sees people and animals, in metres.
    sight: f32,
    people_far: f32,
    quality: Quality,
    steady: bool,
    /// Seconds since the visit began, which the people in the street go by.
    lived: f64,
    /// Whom one sees, so that nobody disappears when the hour changes.
    watched: town::Watched,
    /// Where the town is on the world map, and its climate.
    climate: Option<([f64; 2], Climate)>,
    /// A weather to look at instead of the day's.
    asked: Option<Sort>,
    /// A season to look at instead of the day's.
    asked_season: Option<Season>,
    /// The season and the snow it is painted in. Nothing for a painter that doesn't know yet.
    dress: Option<Dress>,
    /// When it last looked which one that is, in steps of a quarter of an hour.
    dressed_at: Option<i64>,
    /// Every sound there is, once the page has given them, and the ears of whoever walks.
    sounds: Option<atlas::Sounds>,
    ears: hear::Ears,
}

/// What `inspect pack` wrote about the whole world, `country.json`.
#[derive(serde::Deserialize)]
struct Heavens {
    sky: Sky,
    calendar: Calendar,
    /// The year that its people are in, which is the walk's own.
    year: i32,
    names: HashMap<String, String>,
    sides: Sides,
    /// How many walk and drive through a town.
    crowd: Crowd,
    houses: Houses,
    #[serde(default)]
    homes: Homes,
    shops: Shops,
    /// What stands where, by the id of each view (`models/places/` of the Atlas).
    things: HashMap<String, Things>,
    /// What stands in rows along the roads (`models/made/street-lamps.json`).
    rows: Rows,
    creatures: Creatures,
    /// Who lives where (`models/made/folk.json`).
    folk: Folk,
    /// What the light models of its people lack.
    faces: Faces,
    /// The towns on the side of a mountain.
    steep: std::collections::BTreeSet<String>,
    metres_per_pixel: f64,
    weathers: Weathers,
    ground: Ground,
    seasons: Seasons,
    /// Where every town is on the world map, and in which zone.
    spots: HashMap<String, ([f64; 2], String)>,
    /// The day the visit began.
    #[serde(skip)]
    first: f64,
}

/// How far one sees, in metres.
const FAR: f32 = 420.0;
/// The farthest that anybody can ask for.
const MOST_SIGHT: f32 = 10080.0;
/// How far away one stands from somebody whom an address names.
const NEAR: f32 = 1.6;
/// How far below a zip line the eyes of its rider are.
const UNDER_LINE: f32 = 1.0;
/// Who comes out on a lookout looks down at the town a little, in half pictures.
const LOOK_DOWN: f64 = -0.35;

fn words(e: atlas::Refused) -> JsValue {
    JsValue::from_str(&e.to_string())
}

impl Wanderer {
    /// What is known of the country, to add something to it. A town that is on its way was begun without that, and so it
    /// begins again when the page asks for it.
    fn learn(&mut self) -> &mut Country {
        self.coming = None;
        Arc::make_mut(&mut self.country)
    }
}

#[wasm_bindgen]
impl Wanderer {
    /// Reads what the Atlas says about the whole world. `webgl` picks the painter for this canvas. The visit begins on the
    /// Vraki day beside today's (its year on Earth, and how many days of that went by), in the year of the Atlas's people.
    #[wasm_bindgen(constructor)]
    pub fn new(
        canvas: HtmlCanvasElement,
        webgl: bool,
        scenery: &str,
        looks: &str,
        country: &str,
        year: f64,
        of: f64,
    ) -> Result<Wanderer, JsValue> {
        let mut heavens: Heavens = serde_json::from_str(country)
            .map_err(|e| JsValue::from_str(&format!("country.json: {e}")))?;
        let today = heavens.calendar.beside(year, of).floor();
        heavens.first = heavens.calendar.in_year(heavens.year, today);
        let width = canvas.width() as usize;
        canvas.set_height(Quality::USUAL.lines as u32);
        Ok(Wanderer {
            painter: painter(canvas, webgl)?,
            country: Arc::new(Country {
                scenery: Scenery::read("drafts/scenery.json", scenery).map_err(words)?,
                looks: Looks::read("drafts/pixel.json", looks).map_err(words)?,
                names: std::mem::take(&mut heavens.names),
                sides: std::mem::take(&mut heavens.sides),
                crowd: heavens.crowd.clone(),
                houses: std::mem::take(&mut heavens.houses),
                homes: std::mem::take(&mut heavens.homes),
                shops: std::mem::take(&mut heavens.shops),
                things: std::mem::take(&mut heavens.things),
                rows: std::mem::take(&mut heavens.rows),
                creatures: std::mem::take(&mut heavens.creatures),
                folk: std::mem::take(&mut heavens.folk),
                roster: Roster::default(),
                models: HashMap::new(),
                steep: std::mem::take(&mut heavens.steep),
            }),
            bodies: Bodies::new(std::mem::take(&mut heavens.faces)),
            heavens,
            scene: None,
            land: None,
            around: Around::default(),
            distance: Distance::default(),
            spare: clock::Spare::default(),
            next: None,
            coming: None,
            stage: (None, 0.0),
            view: None,
            walker: Walker::new([0.0, 0.0], 0.0),
            ride: None,
            drive: None,
            shores: rides::Shores::default(),
            journey: trip::Way::default(),
            purse: Purse::Endless,
            company: company::Company::default(),
            roofs: Roofs::default(),
            clock: Clock::default(),
            textures: textures(),
            width,
            raised_in: 0.0,
            far: FAR,
            sight: out::FAR_OUT,
            people_far: PEOPLE_FAR,
            quality: Quality::USUAL,
            steady: false,
            lived: 0.0,
            watched: town::Watched::default(),
            climate: None,
            asked: None,
            asked_season: None,
            dress: None,
            dressed_at: None,
            sounds: None,
            ears: hear::Ears::default(),
        })
    }

    /// Takes one of the Atlas's models, before the first town with it is opened: its entry in `models/made/index.json`,
    /// its file, and the file of its light model.
    pub fn bring(
        &mut self,
        listed: &str,
        model: &[u8],
        light: Option<Vec<u8>>,
    ) -> Result<(), JsValue> {
        let listed: Listed = serde_json::from_str(listed)
            .map_err(|e| JsValue::from_str(&format!("models/made/index.json: {e}")))?;
        let read = |bytes: &[u8]| Model::read(&listed.id, bytes).map_err(words);
        let shape = Shape {
            model: read(model)?,
            light: light.as_deref().map(read).transpose()?,
            id: listed.id.clone(),
            solid: listed.solid,
        };
        self.learn().models.insert(listed.id, Arc::new(shape));
        Ok(())
    }

    /// Takes the light model of one of the people, or of something that they wear, whenever it comes: until all of theirs are
    /// there, somebody is one of this engine's own humans.
    pub fn meet(&mut self, id: &str, light: &[u8]) -> Result<(), JsValue> {
        let model = Model::read(id, light).map_err(words)?;
        let figure = self.country.folk.body(id).cloned();
        self.bodies.add(id, model, figure);
        if let Some(scene) = &mut self.scene {
            scene.meet(&self.bodies);
        }
        Ok(())
    }

    /// Takes whom one can know by name in the next town, and what its people wear: its file of `people/towns/`.
    pub fn know(&mut self, roster: &str) -> Result<(), JsValue> {
        self.learn().roster = Roster::read("people/towns", roster).map_err(words)?;
        Ok(())
    }

    /// Raises a town and stands the walker in it: where `door` leads (`town::Town::arrive`), or at its start.
    /// `now` tells the time in milliseconds.
    pub fn open(
        &mut self,
        layout: &str,
        view: Option<String>,
        door: Option<String>,
        now: &js_sys::Function,
    ) -> Result<(), JsValue> {
        let time = || {
            now.call0(&JsValue::NULL)
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0)
        };
        let started = time();
        let Next {
            scene,
            view,
            climate,
        } = {
            let (layout, view) = coming::read(layout, view)?;
            let town = town::raise(&layout, view.as_ref(), &self.country).map_err(words)?;
            self.settle(town, view)?
        };
        let town = &scene.town;
        let (at, yaw) = door.and_then(|d| town.arrive(&d)).unwrap_or(town.start);
        self.walker = Walker::new(at.map(f64::from), f64::from(yaw));
        self.ride = None;
        self.drive = None;
        self.roofs = Roofs::default();
        self.climate = climate;
        self.next = None;
        self.coming = None;
        self.stage = (None, 0.0);
        match &mut self.painter {
            Painter::Gl(gl) => gl.open(&scene)?,
            Painter::Soft(soft, _) => soft.forget(),
        }
        self.scene = Some(scene);
        self.watched.forget();
        self.view = view;
        self.dressed_at = None;
        self.spread_out(true);
        self.raised_in = time() - started;
        Ok(())
    }

    /// Swaps the painter for one on another canvas. The town and the walker stay.
    pub fn repaint(&mut self, canvas: HtmlCanvasElement, webgl: bool) -> Result<(), JsValue> {
        canvas.set_width(self.width as u32);
        canvas.set_height(self.quality.lines as u32);
        self.painter = painter(canvas, webgl)?;
        if let Painter::Gl(gl) = &mut self.painter {
            gl.quality = self.quality;
        }
        self.resize(self.width);
        (self.dress, self.dressed_at) = (None, None);
        if let (Painter::Gl(gl), Some(scene)) = (&mut self.painter, &self.scene) {
            gl.open(scene)?;
            if let Some(next) = &self.next {
                gl.open_other(&next.scene)?;
            }
        }
        self.lay_again();
        Ok(())
    }

    /// Tells the engine how many pixels wide its picture is now. The page has set the canvas already.
    pub fn resize(&mut self, width: usize) {
        self.width = width;
        if let Painter::Soft(soft, _) = &mut self.painter {
            **soft = Soft::of(width, self.quality);
            (self.dress, self.dressed_at) = (None, None);
        }
    }

    /// How much work a picture may be: how many lines it has, how far one sees on a clear day, how far away one sees people
    /// and animals, how much farther than usual one sees the models themselves, and how many spots a dot of the picture
    /// takes the mean of at most. The weather takes its part of how far one sees, as always. The page has made the canvas as
    /// high as that already, and calls [`Wanderer::resize`] after this.
    pub fn graphics(&mut self, lines: usize, sight: f32, people: f32, detail: f32, taps: u8) {
        self.sight = sight.clamp(FAR, MOST_SIGHT);
        self.people_far = people.clamp(40.0, FAR);
        self.quality = Quality {
            lines: lines.clamp(100, 2160),
            detail: detail.clamp(0.25, 4.0),
            taps: taps.clamp(1, 16),
        };
        if let Painter::Gl(gl) = &mut self.painter {
            gl.quality = self.quality;
        }
        self.resize(self.width);
    }

    /// What makes the picture finer than usual, one bit for each: shadows, darker corners, water that moves, light around lamps
    /// and a glow. A painter that can't do so says why, and goes on as before.
    pub fn extras(&mut self, bits: u32) -> Result<(), JsValue> {
        match &mut self.painter {
            Painter::Gl(gl) => gl.wants(look::Extras::of(bits)),
            Painter::Soft(..) if bits == 0 => Ok(()),
            Painter::Soft(..) => Err("the software painter has no extras".into()),
        }
    }

    /// Turns the head: radians clockwise, and half pictures up.
    pub fn look(&mut self, clockwise: f64, up: f64) {
        self.walker.look(clockwise, up);
    }

    /// Keeps the view level while walking, for whoever asks their device for less motion.
    pub fn steady(&mut self, steady: bool) {
        self.steady = steady;
    }

    /// Shows one weather all the time, by its name in the Atlas's files, to look at it. Any other word gives the day's
    /// own weather back. Says whether it knows the word.
    pub fn show_weather(&mut self, name: &str) -> bool {
        self.asked = Sort::ALL.into_iter().find(|s| s.name() == name);
        self.asked.is_some()
    }

    /// Shows one season all the year, by its name in the Atlas's files, to look at it. Any other word gives the day's own
    /// season back. Says whether it knows the word.
    pub fn show_season(&mut self, name: &str) -> bool {
        self.asked_season = Season::ALL.into_iter().find(|s| s.name() == name);
        self.dressed_at = None;
        self.asked_season.is_some()
    }

    /// Lets the days go by until the middle of the next season.
    pub fn next_season(&mut self) {
        let days = self.heavens.seasons.to_next(self.date());
        self.clock.pass(days * 24.0);
    }

    /// Gets on a Big Winga, or asks it to go down and let one off. Says what became of it: `rides`, `lands`, or `no sky`
    /// where there is none to fly in: in a house, in a mountain and under a roof. "Make sure to not allow big winga inside
    /// of buildings" (Deovandski, 2026-12-30). Once in the air it goes over whatever stands there, and through no door:
    /// [`Wanderer::go`] looks for passages only for whoever walks, and [`Wanderer::use_door`] opens none for it.
    pub fn winga(&mut self) -> String {
        let Some(scene) = &self.scene else {
            return String::new();
        };
        let over = Heights {
            open: self.open_country(scene),
            roofs: &self.roofs,
        };
        if self.walker.flight.is_some() {
            let mut walker = self.walker;
            walker.dismount(&over);
            self.walker = walker;
        } else if self.ride.is_none()
            && self.drive.is_none()
            && !self.indoors()
            && over.open(self.walker.at)
            && !Roofs::covered(scene, self.walker.at.map(|v| v as f32))
            && let Some(wings) = self.steed().as_ref().and_then(Wings::of)
        {
            let ground = over.floor(self.walker.at);
            self.walker.mount(wings, ground);
        } else {
            return "no sky".into();
        }
        let lands = self.walker.flight.is_some_and(|f| f.lands());
        if lands { "lands" } else { "rides" }.into()
    }

    /// Were the models of it brought?
    pub fn knows_winga(&self) -> bool {
        self.steed().is_some()
    }

    /// Is one on a Big Winga?
    pub fn flies(&self) -> bool {
        self.walker.flight.is_some()
    }

    /// What happens to the door before the walker when somebody uses it: `open`, `shut`, or nothing when none is in reach.
    /// Where one can ride somewhere it is `board`, and on the way there `leave`.
    pub fn door(&self) -> String {
        let door = self.door_at(None);
        if door.is_none() && self.home_at(None).is_some() {
            return "open".into();
        }
        let door = door.and_then(|n| self.scene.as_ref()?.town.doors.get(n));
        door.map_or_else(|| self.hop(), |d| if d.opens() { "shut" } else { "open" })
            .into()
    }

    /// Opens a door, or shuts it: the one at a spot of the picture, from the left and from the top, from 0 to 1, or without
    /// a spot the one before the walker. Says whether there is one in reach.
    pub fn use_door(&mut self, x: Option<f64>, y: Option<f64>) -> bool {
        if self.drive.is_some() {
            if x.is_none() && self.hop() == "leave" {
                self.hop_off();
            }
            return x.is_none();
        }
        let spot = x.zip(y);
        let door = self.door_at(spot).or_else(|| {
            // Behind it there is nothing before this moment.
            let house = self.home_at(spot)?;
            let (door, square) = self.scene.as_mut()?.open_home(house)?;
            match &mut self.painter {
                Painter::Gl(p) => p.unmake(square),
                Painter::Soft(p, _) => p.unmake(square),
            }
            Some(door)
        });
        let Some(n) = door else {
            return false;
        };
        let who = self.walker.at.map(|v| v as f32);
        let through = self.scene.as_mut().and_then(|s| s.town.use_door(n, who));
        if let Some((at, yaw)) = through {
            self.put(at, yaw.into());
        }
        true
    }

    /// Lets some seconds go by. `climb` is up or down, for somebody who flies.
    pub fn go(
        &mut self,
        seconds: f64,
        ahead: f64,
        aside: f64,
        turn: f64,
        run: bool,
        climb: Option<f64>,
    ) {
        let who = self.walker.at.map(|v| v as f32);
        if let Some(scene) = &mut self.scene {
            // A slow frame lets a door swing as far as somebody walks in it.
            scene.town.swing(who, seconds.min(0.25) as f32);
        }
        let Some(scene) = &self.scene else { return };
        self.lived += seconds.min(1.0);
        if let (Some(since), Some(line)) = (self.ride, scene.town.line()) {
            // One only looks around on the way. A slow frame doesn't throw anybody ahead.
            let seconds = seconds.min(0.25);
            self.walker.look(turn * seconds, 0.0);
            let now = since + seconds as f32;
            self.ride = line.at(now).map(|[x, _, z]| {
                self.walker.at = [x, z].map(f64::from);
                now
            });
            if self.ride.is_none() {
                let (at, yaw) = line.land;
                self.walker = Walker::new(at.map(f64::from), f64::from(yaw));
            }
            self.clock.go_on(seconds);
            return;
        }
        if self.drive.is_some() {
            self.walker.look(turn * seconds.min(0.25), 0.0);
            self.go_along(seconds, run);
            self.clock.go_on(seconds.min(1.0));
            self.get_on();
            return;
        }
        let intent = Intent {
            ahead,
            aside,
            turn,
            run,
            climb: climb.unwrap_or(0.0),
        };
        if self.walker.flight.is_some() {
            let here = self.walker.at.map(|v| v as f32);
            self.roofs.measure(scene, here);
            let over = Heights {
                open: self.open_country(scene),
                roofs: &self.roofs,
            };
            let mut walker = self.walker;
            walker.fly(&over, &intent, seconds);
            self.walker = walker;
            self.clock.go_on(seconds.min(1.0));
            self.get_on();
            return;
        }
        let mut walker = self.walker;
        walker.go(&self.open_country(scene), &intent, seconds);
        self.walker = walker;
        let way = match self.open_country(scene).out(self.walker.at) {
            Some(_) => None,
            None => scene.town.through(self.walker.at.map(|v| v as f32)),
        };
        if let Some(way) = way {
            if way.kind == "ride" && !self.steady {
                self.ride = Some(0.0);
                return;
            }
            // Whoever wants less motion is down there at once.
            let (at, yaw) = way.to;
            self.walker = Walker::new(at.map(f64::from), f64::from(yaw));
            if scene.town.height(at) > 0.0 {
                self.walker.look(0.0, LOOK_DOWN);
            }
            self.clock.pass(f64::from(way.hours));
            self.is_put(self.walker.at);
        }
        self.clock.go_on(seconds.min(1.0));
        self.get_on();
    }

    /// Paints a picture.
    pub fn paint(&mut self) -> Result<(), JsValue> {
        self.wear()?;
        let air = self.air();
        let mut camera = self.camera();
        camera.far *= air.far;
        let light = Light::of(&self.heavens.sky, &self.over(), &air, self.date());
        let dark = light.night > 0.5;
        let lights = if self.under_the_mountain() {
            Light::cave().with_rooms()
        } else {
            light.with_rooms()
        };
        let me = self.myself();
        let steed = me.ridden.and_then(|_| self.steed());
        let coach = self.coach();
        let boats = self.boats();
        let others = self.others();
        let from = self.sees_from();
        let today = self.date().floor() as i64;
        let date = self.heavens.calendar.date(self.date());
        if let Some(scene) = &mut self.scene {
            scene.town.today = today;
            scene.town.date = date;
        }
        let at = self.walker.at.map(|v| v as f32);
        self.watched.look(from, camera.yaw);
        let own = self.scene.as_ref();
        let own = own.is_some_and(|s| s.town.room_around(camera.eye).is_some());
        let beyond = self.scene.as_ref();
        let (out, rooms) = beyond.map_or((None, vec![]), |s| s.beyond_the_doors(&camera));
        // Where one stands to see who is in the street: somebody in a room looks out of its door.
        let out = if own { out } else { Some(at) };
        let stings = out.map_or(vec![], |at| self.stings(at));
        let beasts = out.map_or(vec![], |at| self.animals(at));
        let abroad = out.map_or(vec![], |at| self.people(at));
        let rooms = rooms.into_iter().chain(own.then_some(at));
        let inside: Vec<town::Person> = rooms.flat_map(|at| self.people(at)).collect();
        let summer = self.in_season() == Season::Summer;
        let Some(scene) = &mut self.scene else {
            return Ok(());
        };
        scene.dark = dark;
        scene.detail = self.quality.detail;
        if let Some(next) = &mut self.next {
            next.scene.detail = self.quality.detail;
        }
        let see = Watching {
            camera: &camera,
            bodies: &scene.bodies,
        };
        let mut moving = Moving {
            street: Mesh::of_people(&abroad, &see),
            rooms: Mesh::of_people(&inside, &see),
        };
        let hour = self.clock.hour as f32;
        if let Some(at) = out {
            let street = &mut moving.street;
            street.swarming(&stings, from);
            street.beasts(&beasts, from);
            street.boats(&scene.town.boats(at, BOATS_FAR, self.lived), from);
            let bathers = scene.town.bathers(at, self.people_far, hour, summer);
            street.bathing(&bathers, &see);
            street.watching(&scene.town.crowd(at, self.people_far, hour), &see);
            if let Some(line) = scene.town.line() {
                let riders = scene.town.riders(self.lived, hour);
                street.zip_line(line, &riders, camera.eye, camera.far);
            }
            scene.rising(street, &camera, air.wind, self.lived);
            street.on_hills(&scene.town);
            // Whoever rides and the rain are as high as they are.
            for other in &others {
                other.paint(street, &see);
            }
            for coach in coach.iter().chain(&boats) {
                street.coach(coach);
            }
            scene.falling(street, &air, &camera, self.lived);
        }
        let mut leaves = Moving::default();
        scene.doors(&mut leaves, &camera);
        for (people, up) in scene.beyond_the_well(camera.eye, self.people_far, self.lived, hour) {
            leaves.rooms.higher(Mesh::of_people(&people, &see), up);
        }
        moving.rooms.corners.append(&mut leaves.rooms.corners);
        moving.rooms.on_hills(&scene.town);
        leaves.street.on_hills(&scene.town);
        moving.street.corners.append(&mut leaves.street.corners);
        // On the zip line one holds on to it, over one's head.
        if self.ride.is_none() && self.drive.is_none() {
            let mine = if own {
                &mut moving.rooms
            } else {
                &mut moving.street
            };
            mine.myself(&me, steed.as_ref(), &camera);
        }
        let seat = self.land.as_ref().and_then(|l| l.seat(&scene.town.id));
        // In the halls of a mountain one sees none of what is around it.
        let hall = (scene.town).under_the_mountain([camera.eye[0], camera.eye[2]]);
        let seat = seat.filter(|s| !s.site.sealed() && !hall);
        let mut beyond = match (&self.land, seat) {
            (Some(land), Some(seat)) => Beyond::new(
                land,
                &self.around,
                seat,
                self.next.as_ref().map(|n| &n.scene),
            ),
            _ => Beyond::default(),
        };
        if let Some(vista) = &mut beyond.land {
            vista.distance = Some(&self.distance);
            vista.finer = (self.quality.detail / 2.0).max(1.0);
        }
        if let Some((vista, land)) = beyond
            .land
            .zip(self.land.as_ref())
            .filter(|_| out.is_some())
        {
            let street = &mut moving.street;
            vista.rising(street, land, &camera, air.wind, self.lived, dark);
        }
        match &mut self.painter {
            Painter::Gl(gl) => {
                gl.seconds = self.lived;
                gl.paint(scene, &moving, &camera, &lights, &beyond, &mut self.spare)
            }
            Painter::Soft(soft, canvas) => {
                soft.paint(scene, &moving, &camera, &lights, &beyond);
                let picture = wasm_bindgen::Clamped(&soft.picture[..]);
                let image = ImageData::new_with_u8_clamped_array(picture, soft.width as u32)?;
                canvas.put_image_data(&image, 0.0, 0.0)
            }
        }
    }

    /// The lines of the debug screen: side, name and words, divided by tabs.
    pub fn debug(&self) -> String {
        debug::screen(self)
    }

    /// What the sign says that one looks at: the walk page's key for it, or nothing.
    pub fn sign(&self) -> String {
        let Some(scene) = &self.scene else {
            return String::new();
        };
        let read = look::read(&scene.town, &self.camera(), &self.textures);
        read.map_or_else(|| self.signpost(), |(_, says)| says)
    }

    /// Those in the picture whom one can know by name, the nearest first, a line each: id, name, where the top of their
    /// head is from the left and from the top, where their feet are, all from 0 to 1, how far away they are in metres, and 1 for those of the World Lore or 0 for whom the Atlas made up.
    pub fn known(&self) -> String {
        let Some(scene) = self.scene.as_ref().filter(|s| !s.town.named.is_empty()) else {
            return String::new();
        };
        let camera = self.camera();
        let (out, rooms) = scene.beyond_the_doors(&camera);
        let spots = out.into_iter().chain(rooms);
        let spots = spots.chain([self.walker.at.map(|v| v as f32)]);
        let people: Vec<town::Person> = spots.flat_map(|at| self.people(at)).collect();
        let all = look::known(&scene.town, &people, &camera, &self.textures);
        let line = |k: look::Known| {
            let named = &scene.town.named[usize::from(k.who)];
            let (x, y) = ((k.head[0] + 1.0) / 2.0, (1.0 - k.head[1]) / 2.0);
            let feet = (1.0 - k.feet) / 2.0;
            format!(
                "{}\t{}\t{x:.4}\t{y:.4}\t{feet:.4}\t{:.1}\t{}",
                named.id,
                named.name,
                k.far,
                u8::from(named.lore)
            )
        };
        all.into_iter().map(line).collect::<Vec<_>>().join("\n")
    }

    /// The doors in the picture that are near, the nearest first, a line each: where its icon is from the left and from
    /// the top, from 0 to 1, how far away it is in metres, and 1 for one that one can go in by or 0 for one that is only
    /// painted there. None while one flies or rides.
    pub fn doorways(&self) -> String {
        let Some(scene) = self.scene.as_ref() else {
            return String::new();
        };
        if self.ride.is_some() || self.drive.is_some() || self.flies() {
            return String::new();
        }
        let all = look::doorways(&scene.town, &self.camera(), &self.textures);
        let line = |d: look::Doorway| {
            let (x, y) = ((d.at[0] + 1.0) / 2.0, (1.0 - d.at[1]) / 2.0);
            format!("{x:.4}\t{y:.4}\t{:.2}\t{}", d.far, u8::from(d.goes))
        };
        all.into_iter().map(line).collect::<Vec<_>>().join("\n")
    }

    /// Where the walker is on the Atlas's picture of the town, in the picture's units, and which way it looks. Empty when
    /// there is no picture, or when the walker is before the mountain that hides the town: there the engine's own map
    /// has more to show.
    pub fn on_picture(&self) -> Vec<f64> {
        let (Some(scene), Some(view)) = (&self.scene, &self.view) else {
            return vec![];
        };
        let here = self.walker.at.map(|v| v as f32);
        if scene.town.cave && (scene.town.out || scene.town.before_the_mountain(here)) {
            return vec![];
        }
        let [x, z] = scene.town.really_at(self.walker.at);
        let [u, v] = view.picture(scene.town.plan.layout(x, z));
        vec![u, v, self.walker.yaw]
    }

    /// The same on the engine's own map of the town, [`Wanderer::ground_map`].
    pub fn on_ground_map(&self) -> Vec<f64> {
        let Some(scene) = &self.scene else {
            return vec![];
        };
        let g = &scene.town.ground;
        let [x, z] = scene.town.really_at(self.walker.at);
        let cell = f64::from(g.cell);
        let (u, v) = ((x - f64::from(g.x0)) / cell, (z - f64::from(g.z0)) / cell);
        vec![u, v, self.walker.yaw]
    }

    /// The town's own spots, one to a line: id, name, kind, then where it is on the Atlas's picture and on
    /// [`Wanderer::ground_map`], divided by tabs. Without a picture the first two numbers are the same as the others.
    pub fn spots(&self) -> String {
        let Some(scene) = &self.scene else {
            return String::new();
        };
        let (town, g) = (&scene.town, &scene.town.ground);
        let line = |m: &Mark| {
            let own = [(m.at[0] - g.x0) / g.cell, (m.at[1] - g.z0) / g.cell].map(f64::from);
            let [x, z] = town.on_the_map(m.at).map(f64::from);
            let layout = town.plan.layout(x, z);
            let [u, v] = self.view.as_ref().map_or(own, |view| view.picture(layout));
            let (x, y) = (own[0], own[1]);
            format!(
                "{}\t{}\t{}\t{u:.1}\t{v:.1}\t{x:.0}\t{y:.0}\n",
                m.id, m.name, m.kind
            )
        };
        town.spots.iter().map(line).collect()
    }

    /// Goes to one of the town's own spots and looks at it. The time it takes to walk there goes by.
    pub fn visit(&mut self, id: &str) -> bool {
        self.find_in_town(|walk| {
            const METRES_AN_HOUR: f64 = 4500.0;
            let Some((at, yaw)) = walk.scene.as_ref().and_then(|s| s.town.visit(id)) else {
                return false;
            };
            let at = at.map(f64::from);
            let here = walk.scene.as_ref();
            let here = here.map_or(walk.walker.at, |s| s.town.really_at(walk.walker.at));
            let far = (at[0] - here[0]).hypot(at[1] - here[1]);
            walk.clock.pass(far / METRES_AN_HOUR);
            walk.walker = Walker::new(at, f64::from(yaw));
            walk.ride = None;
            walk.drive = None;
            true
        })
    }

    /// The town from above, as the engine has it: width and height in the first eight bytes, then four bytes a cell.
    /// It is the minimap of a place the Atlas has no picture of, and a way to compare the two for one it has.
    pub fn ground_map(&self) -> Vec<u8> {
        let Some(scene) = &self.scene else {
            return vec![];
        };
        let g = &scene.town.ground;
        let mut out = Vec::with_capacity(8 + g.kinds.len() * 4);
        out.extend((g.w as u32).to_le_bytes());
        out.extend((g.h as u32).to_le_bytes());
        for k in &g.kinds {
            let c = look::palette::ground(*k)[0];
            out.extend([(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]);
        }
        for t in scene.town.things.iter().filter(|t| t.d > 0.0) {
            let town::Stand::Building(b) = t.stand else {
                continue;
            };
            let c = look::palette::roof(b.roof)[0];
            let (s, k) = t.turn.sin_cos();
            let steps = |v: f32| (v / g.cell * 1.5).ceil().max(1.0) as i32;
            for j in 0..=steps(t.d) {
                for i in 0..=steps(t.w) {
                    let u = t.w * (i as f32 / steps(t.w) as f32 - 0.5);
                    let v = t.d * (j as f32 / steps(t.d) as f32 - 0.5);
                    let x = (t.x + u * k - v * s - g.x0) / g.cell;
                    let z = (t.z + u * s + v * k - g.z0) / g.cell;
                    if x >= 0.0 && z >= 0.0 && (x as usize) < g.w && (z as usize) < g.h {
                        let i = 8 + (z as usize * g.w + x as usize) * 4;
                        out[i..i + 3].copy_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, c as u8]);
                    }
                }
            }
        }
        out
    }

    /// The whole country from above, one pixel for every so many cells of the Atlas's scenery: like
    /// [`Wanderer::ground_map`], the size first and then four bytes a pixel.
    pub fn country_map(&self, step: usize) -> Vec<u8> {
        let (w, h) = self.country.scenery.size();
        let step = step.max(1);
        let (across, down) = (w / step, h / step);
        let mut out = Vec::with_capacity(8 + across * down * 4);
        out.extend((across as u32).to_le_bytes());
        out.extend((down as u32).to_le_bytes());
        for j in 0..down {
            for i in 0..across {
                let letter = self
                    .country
                    .scenery
                    .cell((i * step + step / 2) as i64, (j * step + step / 2) as i64);
                let c = look::palette::ground(town::Kind::of_letter(letter))[0];
                out.extend([(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]);
            }
        }
        out
    }

    /// The nearest named spot, passage or way out within reach: its id, its name, its kind and the places it leads to,
    /// divided by tabs. Empty when there is none.
    pub fn near(&self) -> String {
        const REACH: f64 = 9.0;
        let Some(scene) = &self.scene else {
            return String::new();
        };
        // From up there one reads no sign, and no road leads away.
        let high = self.walker.flight.is_some_and(|f| f.height > 6.0);
        if self.ride.is_some() || self.drive.is_some() || high {
            return String::new();
        }
        if self.outside() {
            return self.near_out_there();
        }
        let [x, z] = self.walker.at;
        let far = |at: town::V2| (f64::from(at[0]) - x).hypot(f64::from(at[1]) - z);
        // Inside a house one only comes to its own door.
        let here = scene.town.room_at([x as f32, z as f32]);
        let marks = scene
            .town
            .exits
            .iter()
            .chain(&scene.town.spots)
            .filter(|_| here.is_none())
            .map(|m| {
                let words = || format!("{}\t{}\t{}\t{}", m.id, m.name, m.kind, m.leads.join(" "));
                (far(m.at), Box::new(words) as Box<dyn Fn() -> String>)
            });
        let ways = scene.town.passages.iter();
        let ways = ways.filter(|p| scene.town.room_at(p.at) == here).map(|p| {
            let words = || format!("\t{}\t{}\t", p.name, p.kind);
            (far(p.at), Box::new(words) as Box<dyn Fn() -> String>)
        });
        let doors = scene.town.doors.iter().filter_map(|d| {
            let (kind, side) = match (here, d.way) {
                (_, town::Way::Leaf(_)) => return None,
                (None, _) => ("indoors", 0),
                (Some(n), _) if n == d.room => ("outdoors", 1),
                _ => return None,
            };
            let words = move || format!("\t{}\t{kind}\t", d.name);
            Some((
                far(d.sides[side].at),
                Box::new(words) as Box<dyn Fn() -> String>,
            ))
        });
        // What has a name inside of a great building.
        let inside = here.iter().flat_map(|n| &scene.town.rooms[*n].marks);
        let inside = inside.map(|(name, at)| {
            let words = move || format!("\t{name}\tlandmark\t");
            (far(*at), Box::new(words) as Box<dyn Fn() -> String>)
        });
        marks
            .chain(ways)
            .chain(doors)
            .chain(inside)
            .filter(|m| m.0 < REACH)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map_or_else(String::new, |m| m.1())
    }

    /// The time of day, as `14:05`.
    pub fn time(&self) -> String {
        self.clock.time()
    }

    /// Which day of the journey it is. The first is 1.
    pub fn day(&self) -> u32 {
        self.clock.day + 1
    }

    /// Moves the clock on by some hours.
    pub fn pass(&mut self, hours: f64) {
        self.watched.forget();
        self.clock.pass(hours);
    }

    /// Where the walker is: metres east and south, radians clockwise from north. For the address of the page.
    pub fn at(&self) -> Vec<f64> {
        vec![self.walker.at[0], self.walker.at[1], self.walker.yaw]
    }

    /// Stands the walker somewhere, if one can stand there.
    pub fn stand(&mut self, x: f64, z: f64, yaw: f64) {
        let before = self.set_out(false);
        self.is_put([x, z]);
        let Some(scene) = &self.scene else { return };
        let open = self.open_country(scene);
        if !walk::Land::holds(&open, [x, z]) {
            self.set_out(before);
            return;
        }
        let up = match open.out([x, z]) {
            Some(_) => 0.0,
            None => scene.town.feet([x as f32, z as f32]),
        };
        self.walker = Walker::new([x, z], yaw).on(up.into());
        self.ride = None;
        self.drive = None;
        self.spread_out(true);
    }

    /// Stands the walker before somebody with a name, if they are in this town now.
    pub fn stand_before(&mut self, who: &str) -> bool {
        self.find_in_town(|walk| {
            let date = walk.heavens.calendar.date(walk.date());
            let Some(scene) = &mut walk.scene else {
                return false;
            };
            scene.town.date = date;
            let hour = walk.clock.hour as f32;
            let Some((at, yaw)) = scene.town.face_to_face(who, walk.lived, hour, NEAR) else {
                return false;
            };
            walk.walker = Walker::new(at.map(f64::from), yaw.into());
            walk.ride = None;
            walk.drive = None;
            true
        })
    }

    /// The picture as somebody sees it now, in the Atlas's own numbers, as its `world/waypoints.json` has them. Without a
    /// spot, `why` says what is in the way: `flies`, or `no-plan` for a floor that the Atlas has no plan of.
    pub fn shot(&self) -> String {
        let Some(scene) = &self.scene else {
            return String::new();
        };
        if self.ride.is_some() || self.drive.is_some() || self.flies() {
            return json!({ "why": "flies" }).to_string();
        }
        let Some(pin) = scene.town.pin(self.walker.at) else {
            return json!({ "why": "no-plan" }).to_string();
        };
        let round = |v: f64, to: f64| (v * to).round() / to;
        // A thousandth of a layout's unit is a few centimetres.
        let at = pin.at.map(|v| round(v, 1000.0));
        let half = f64::from(Camera::HALF);
        json!({
            "place": scene.town.id,
            "view": pin.view,
            "room": pin.room,
            "at": at,
            "eye": round(self.walker.gait.eyes.into(), 100.0),
            "bearing": round(self.walker.yaw.to_degrees().rem_euclid(360.0), 10.0) % 360.0,
            "pitch": round((self.walker.pitch * half).atan().to_degrees(), 10.0),
            "fov": round(2.0 * half.atan().to_degrees(), 10.0),
        })
        .to_string()
    }

    /// Stands the walker at a spot in the Atlas's own numbers, looking that way: degrees clockwise from north, and up.
    pub fn stand_at(
        &mut self,
        view: &str,
        room: &str,
        x: f64,
        y: f64,
        bearing: f64,
        up: f64,
    ) -> bool {
        self.find_in_town(|walk| {
            let Some(scene) = &walk.scene else {
                return false;
            };
            let pin = pin(view, room, [x, y]);
            let Some(at) = scene.town.unpin(&pin).filter(|p| scene.town.holds(*p)) else {
                return false;
            };
            walk.put(at, bearing.to_radians());
            walk.tilt(up);
            true
        })
    }

    /// Goes in to a room of a view of the Atlas, by its door or its stairs.
    pub fn enter_view(&mut self, view: &str, room: &str) -> bool {
        self.find_in_town(|walk| {
            let scene = walk.scene.as_ref();
            let Some((at, yaw)) = scene.and_then(|s| s.town.enter_view(&pin(view, room, [0.0; 2])))
            else {
                return false;
            };
            walk.put(at, yaw.into());
            true
        })
    }

    /// Looks so many degrees up.
    pub fn tilt(&mut self, up: f64) {
        let to = up.to_radians().tan() / f64::from(Camera::HALF);
        self.walker.look(0.0, to - self.walker.pitch);
    }

    /// The number of the door at a spot of the picture, or before the walker. Nobody opens one from the back of a Big Winga.
    fn door_at(&self, spot: Option<(f64, f64)>) -> Option<usize> {
        if self.ride.is_some() || self.drive.is_some() || self.flies() {
            return None;
        }
        let town = &self.scene.as_ref()?.town;
        let (at, camera) = (self.walker.at.map(|v| v as f32), self.camera());
        let (x, y) = spot.unwrap_or((0.5, 0.5));
        let way = camera.ray((x * 2.0 - 1.0) as f32, (1.0 - y * 2.0) as f32);
        let on = town.door_on(at, camera.eye, way);
        on.or_else(|| match spot {
            Some(_) => None,
            None => town.door_before(at, self.walker.yaw as f32),
        })
    }

    /// The home that has no rooms yet and whose door is there, as in [`Wanderer::door_at`]: the number of its house.
    fn home_at(&self, spot: Option<(f64, f64)>) -> Option<usize> {
        if self.walker.flight.is_some() || self.ride.is_some() || self.drive.is_some() {
            return None;
        }
        let town = &self.scene.as_ref()?.town;
        let (at, camera) = (self.walker.at.map(|v| v as f32), self.camera());
        let sight = spot.map(|(x, y)| {
            let way = camera.ray((x * 2.0 - 1.0) as f32, (1.0 - y * 2.0) as f32);
            (camera.eye, way)
        });
        town.home_before(at, self.walker.yaw as f32, sight)
    }

    fn put(&mut self, at: town::V2, yaw: f64) {
        self.walker = Walker::new(at.map(f64::from), yaw);
        self.ride = None;
        self.drive = None;
    }
}

fn pin(view: &str, room: &str, at: [f64; 2]) -> town::Pin {
    town::Pin {
        view: view.into(),
        room: (!room.is_empty()).then(|| room.into()),
        at,
    }
}

/// How far away one still sees people, unless the page says otherwise: farther than this they would be a pixel or two.
const PEOPLE_FAR: f32 = 160.0;
/// How far away one sees a big boat.
const BOATS_FAR: f32 = 400.0;

impl Wanderer {
    /// The season and the snow of the town on this day.
    fn season(&self) -> (Turn, f64) {
        let turn = match self.asked_season {
            Some(season) => Turn::whole(season),
            None => self.heavens.seasons.on(self.date()),
        };
        let snow = match (self.asked, &self.climate) {
            // Who asks to see it snow wants to see it lie.
            (Some(Sort::Snow), _) => 1.0,
            (_, Some((at, climate))) => {
                let h = &self.heavens;
                h.seasons.snow(self.date(), *at, &h.weathers, climate)
            }
            _ => 0.0,
        };
        (turn, snow)
    }

    /// Gives the painter the colours of the day, when they have changed.
    fn wear(&mut self) -> Result<(), JsValue> {
        let now = (self.date() * 96.0) as i64;
        let Some(scene) = &self.scene else {
            return Ok(());
        };
        if self.dressed_at == Some(now) {
            return Ok(());
        }
        self.dressed_at = Some(now);
        let (turn, snow) = self.season();
        let mut look = self.country.looks.of(&scene.town.id);
        look.cave &= !scene.town.out;
        let dress = Dress::of(turn, snow, &look);
        if self.dress == Some(dress) {
            return Ok(());
        }
        self.dress = Some(dress);
        self.textures = dress.textures();
        match &mut self.painter {
            Painter::Gl(gl) => gl.wear(&dress, &self.textures)?,
            Painter::Soft(soft, _) => soft.wear(&dress, &self.textures),
        }
        Ok(())
    }

    fn now(&self) -> town::Moment<'_> {
        town::Moment {
            seconds: self.lived,
            hour: self.clock.hour as f32,
            watched: Some(&self.watched),
        }
    }

    /// Everybody near enough to be seen from a spot, on its side of the doors.
    fn people(&self, at: town::V2) -> Vec<town::Person> {
        self.scene.as_ref().map_or_else(Vec::new, |s| {
            let hour = self.clock.hour as f32;
            let mut all = s.town.people_now(at, self.people_far, self.now());
            if self.in_season() == Season::Winter {
                all.extend(s.town.with_roundies(at, self.people_far, hour));
            }
            all
        })
    }

    /// Every Sweet Sting near enough to be seen.
    fn stings(&self, at: town::V2) -> Vec<town::Sting> {
        self.scene.as_ref().map_or_else(Vec::new, |s| {
            s.town
                .stings(at, self.people_far, self.lived, self.clock.hour as f32)
        })
    }

    /// Every animal near enough to be seen.
    fn animals(&self, at: town::V2) -> Vec<town::Beast> {
        self.scene.as_ref().map_or_else(Vec::new, |s| {
            let mut all = s.town.animals_now(at, self.people_far, self.now());
            if self.in_season() == Season::Winter {
                all.extend(s.town.roundies(at, self.people_far, self.lived));
            }
            all
        })
    }

    /// The season that this day belongs to, also while one turns into the next.
    fn in_season(&self) -> Season {
        let turn = self.season().0;
        if turn.part < 0.5 { turn.from } else { turn.to }
    }

    /// Where the walker's eyes are on the map: over the town, for one who looks down from a lookout beside it.
    fn sees_from(&self) -> town::V2 {
        let at = self.walker.at;
        let from = self.scene.as_ref().map_or(at, |s| s.town.sees_from(at));
        from.map(|v| v as f32)
    }

    /// Is the walker inside a mountain, where there is no sky?
    fn indoors(&self) -> bool {
        // Whoever flies over a house isn't in it, and nobody flies inside a mountain.
        let at = self.walker.at.map(|v| v as f32);
        self.walker.flight.is_none() && self.scene.as_ref().is_some_and(|s| s.town.indoors(at))
    }

    /// The same, without the rooms of its houses.
    fn under_the_mountain(&self) -> bool {
        let at = self.walker.at.map(|v| v as f32);
        let scene = self.scene.as_ref();
        self.walker.flight.is_none() && scene.is_some_and(|s| s.town.under_the_mountain(at))
    }

    /// What day it is, on the Atlas's count.
    fn date(&self) -> f64 {
        self.heavens.first + f64::from(self.clock.day) + self.clock.hour / 24.0
    }

    /// The weather of the town on a day.
    fn weather(&self, day: f64) -> Option<Weather> {
        let (at, climate) = self.climate.as_ref()?;
        Some(self.heavens.weathers.over(day, *at, climate))
    }

    /// The wind over the town on a day.
    fn wind(&self, day: f64) -> Option<Wind> {
        let (at, _) = self.climate.as_ref()?;
        Some(
            self.heavens
                .weathers
                .wind_over(day, *at, &self.heavens.ground),
        )
    }

    /// What the weather does to the picture now.
    fn air(&self) -> Air {
        // Whoever looks out of an open door sees the weather.
        let camera = self.camera();
        let scene = self.scene.as_ref();
        let out = scene.is_some_and(|s| s.shows_the_street(&camera));
        if !out || self.under_the_mountain() {
            return Air::CLEAR;
        }
        self.air_outside()
    }

    /// The same for whoever is outside, and for whoever only hears it.
    fn air_outside(&self) -> Air {
        if let Some(sort) = self.asked {
            return Air::of(sort, false).blown(self.wind(self.date()).unwrap_or_default());
        }
        let Some((at, climate)) = &self.climate else {
            return Air::CLEAR;
        };
        let h = &self.heavens;
        Air::over(self.date(), |day| {
            let wind = h.weathers.wind_over(day, *at, &h.ground);
            (h.weathers.over(day, *at, climate), wind)
        })
    }

    /// Where the sun and the moon are for the walker.
    fn over(&self) -> atlas::Heavens {
        let at = self.scene.as_ref().map_or([0.0, 0.0], |s| {
            if let Some(at) = self.on_the_world_map() {
                return at;
            }
            let [x, z] = s.town.really_at(self.walker.at);
            s.town.plan.on_map(x, z, self.heavens.metres_per_pixel)
        });
        self.heavens.sky.over(self.date(), at)
    }

    /// Where the walker holds on to the zip line, while on it: east, up and south.
    fn riding(&self) -> Option<[f32; 3]> {
        self.scene.as_ref()?.town.line()?.at(self.ride?)
    }

    /// What one can ride through the air, once its models were brought.
    fn steed(&self) -> Option<Steed> {
        Steed::of(&self.country, BIG_WINGA)
    }

    /// What one sees of oneself.
    fn myself(&self) -> Myself {
        let ridden = self.walker.flight.map(|f| Ridden {
            heading: f.heading as f32,
            // As many beats as there are lose their fine steps in 32 bits.
            beat: f.beat.fract() as f32,
            effort: f.effort as f32,
            spread: f.spread as f32,
        });
        let pace = self.walker.pace() / walk::Gait::WALK.speed;
        Myself {
            steps: self.walker.steps().fract() as f32,
            pace: if self.steady {
                0.0
            } else {
                pace.min(1.0) as f32
            },
            ridden,
        }
    }

    fn camera(&self) -> Camera {
        let eye = match &self.scene {
            // One hangs below the line.
            Some(_) if let Some(on) = self.riding() => on[1] - UNDER_LINE,
            Some(_) if let Some(eyes) = self.eyes_on_the_coach() => eyes,
            Some(_) if let Some(f) = &self.walker.flight => f.eyes(!self.steady) as f32,
            Some(s) => self.walker.eyes(&self.open_country(s), !self.steady)[1] as f32,
            None => 0.0,
        };
        let [x, z] = self.sees_from();
        Camera {
            eye: [x, eye, z],
            yaw: self.walker.yaw as f32,
            pitch: self.walker.pitch as f32,
            shape: self.width as f32 / self.quality.lines as f32,
            far: self.sees_as_far_as(eye),
        }
    }

    fn painter_name(&self) -> &'static str {
        match self.painter {
            Painter::Gl(_) => "WebGL 2",
            Painter::Soft(..) => "software",
        }
    }

    /// Triangles in sight, draws, and squares kept.
    fn painted(&self) -> (usize, usize, usize) {
        match &self.painter {
            Painter::Gl(g) => (g.triangles, g.draws, g.kept()),
            Painter::Soft(s, _) => (s.triangles, 1, s.kept()),
        }
    }
}

fn painter(canvas: HtmlCanvasElement, webgl: bool) -> Result<Painter, JsValue> {
    if webgl {
        return Ok(Painter::Gl(Box::new(GlPainter::new(canvas)?)));
    }
    let width = canvas.width() as usize;
    let context = canvas
        .get_context("2d")?
        .ok_or("this browser has no canvas")?
        .dyn_into()?;
    Ok(Painter::Soft(Box::new(Soft::new(width)), context))
}
