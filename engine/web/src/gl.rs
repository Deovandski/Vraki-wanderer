//! The WebGL 2 painter: one draw for the sky and the ground, and one for each square of the town in sight and for each
//! piece of the land.

use crate::clock::{FOR_THE_CARD, Spare};
use crate::extras::{self, After, Around, Shadows, UNIFORMS};
use crate::shaders::{self, Pair};
use land::{GROUND, KINDS, PIECE, Piece as LandPiece, Wide, parts};
use look::{
    Beyond, Camera, Corner, Dress, Extras, Key, LAMPS, LAYERS, Light, Lights, MOON_SIZE, Mesh,
    Moving, Quality, SUN_SIZE, Scene, Square, TEXELS, Vista, afar, growth, palette, relief, sizes,
    textures,
};
use std::collections::{HashMap, hash_map::Entry};
use town::{Ground, Kind};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{
    HtmlCanvasElement, WebGl2RenderingContext as Gl, WebGlBuffer, WebGlProgram, WebGlTexture,
    WebGlUniformLocation, WebGlVertexArrayObject,
};

/// Bytes in one corner on the graphics card.
const CORNER: i32 = 28;
/// Bytes in one corner of the ground of the land.
const LAND_CORNER: i32 = 16;
/// The most squares kept on the graphics card, and how many are made in one frame while walking.
const KEPT: usize = 2400;
const MADE_A_FRAME: usize = 12;
/// How many pieces of land are put on the graphics card in one frame: the ground of one is some thousand triangles.
const LAID_A_FRAME: usize = 4;
/// The first picture of a town waits for everything this near, in metres.
const AT_ONCE: f32 = 420.0;

pub struct Program {
    pub program: WebGlProgram,
    pub at: HashMap<&'static str, WebGlUniformLocation>,
}

pub struct Piece {
    corners: WebGlBuffer,
    list: WebGlVertexArrayObject,
    pub count: i32,
}

/// What a town has on the graphics card.
#[derive(Default)]
struct Town {
    kinds: Option<WebGlTexture>,
    /// The ground of its hills, once it was in sight.
    hills: Option<Piece>,
    pieces: HashMap<Square, Piece>,
}

/// What a piece of land has there.
struct Patch {
    /// Its ground, and in how many steps that is.
    ground: (u8, Piece),
    trees: Piece,
    kinds: WebGlTexture,
}

/// Some squares of a town that a picture puts on the graphics card, and how much time it has for them.
struct Making<'a> {
    made: usize,
    spare: &'a mut Spare,
}

pub struct GlPainter {
    gl: Gl,
    canvas: HtmlCanvasElement,
    ground: Program,
    land: Program,
    things: Program,
    empty: WebGlVertexArrayObject,
    textures: WebGlTexture,
    /// The town that one is at, and the other one in sight.
    towns: [Town; 2],
    /// The ground of a town on its way, row by row: [`GlPainter::lay_rows`].
    laying: Option<WebGlTexture>,
    patches: HashMap<Key, Patch>,
    /// The wide tiles far away: the ground of each, and its kinds.
    tiles: HashMap<Wide, (Piece, WebGlTexture)>,
    /// Nothing was painted since the town was opened.
    first: bool,
    /// What moves in the rooms, and in the street: filled anew for every picture.
    moving: [Piece; 2],
    /// How fine the picture is.
    pub quality: Quality,
    /// What makes it finer still: [`GlPainter::wants`].
    extras: Extras,
    shadows: Option<Shadows>,
    /// With [`Extras::farther`], those farther away.
    far_shadows: Option<Shadows>,
    after: Option<After>,
    around: Around,
    /// How long the walk has been going on, in seconds: the waves go by it.
    pub seconds: f64,
    /// The colours of the ground, for programs that come later.
    tones: Vec<f32>,
    /// How many triangles the last picture had in sight.
    pub triangles: usize,
    /// How many draws it took.
    pub draws: usize,
}

const VIEW: [&str; 3] = ["eye", "ways", "view"];
const LIGHT: [&str; 3] = ["haze", "sun", "quality"];
const SKY: [&str; 7] = [
    "sky", "sun_at", "moon_at", "moon", "heavens", "clouds", "drift",
];

impl GlPainter {
    pub fn new(canvas: HtmlCanvasElement) -> Result<GlPainter, JsValue> {
        let gl: Gl = canvas
            .get_context("webgl2")?
            .ok_or("this browser has no WebGL 2")?
            .dyn_into()?;
        let [ground, land, things] = programs(&gl, &Extras::default())?;
        let empty = gl.create_vertex_array().ok_or("no vertex array")?;
        let textures = Self::skins(&gl)?;
        let nothing = || Piece::new(&gl, &Mesh::default());
        let moving = [nothing()?, nothing()?];
        GlPainter {
            gl,
            canvas,
            ground,
            land,
            things,
            empty,
            textures,
            towns: Default::default(),
            laying: None,
            patches: HashMap::new(),
            tiles: HashMap::new(),
            first: true,
            moving,
            quality: Quality::USUAL,
            extras: Extras::default(),
            shadows: None,
            far_shadows: None,
            after: None,
            around: Around::default(),
            seconds: 0.0,
            tones: vec![],
            triangles: 0,
            draws: 0,
        }
        .dressed()
    }

    /// Ready to paint, as everything looks in summer.
    fn dressed(mut self) -> Result<GlPainter, JsValue> {
        self.wear(&Dress::SUMMER, &textures())?;
        Ok(self)
    }

    /// Paints in a season's colours from now on, with the textures that [`Dress::textures`] made.
    pub fn wear(&mut self, dress: &Dress, textures: &[u8]) -> Result<(), JsValue> {
        self.tones = Kind::ALL
            .iter()
            .flat_map(|k| dress.ground(*k))
            .flat_map(palette::rgb)
            .collect();
        self.tone();
        let gl = &self.gl;
        gl.active_texture(Gl::TEXTURE1);
        gl.bind_texture(Gl::TEXTURE_2D_ARRAY, Some(&self.textures));
        for (n, size) in sizes(textures).iter().enumerate() {
            gl.tex_image_3d_with_opt_u8_array(
                Gl::TEXTURE_2D_ARRAY,
                n as i32,
                Gl::RGBA8 as i32,
                (TEXELS >> n) as i32,
                (TEXELS >> n) as i32,
                LAYERS as i32,
                0,
                Gl::RGBA,
                Gl::UNSIGNED_BYTE,
                Some(size),
            )?;
        }
        Ok(())
    }

    /// Tells the programs of the ground its colours.
    fn tone(&self) {
        for program in [&self.ground, &self.land] {
            self.gl.use_program(Some(&program.program));
            (self.gl).uniform3fv_with_f32_array(program.at.get("tones"), &self.tones);
        }
    }

    /// Paints with these extras from now on. Where the card can't do them, everything stays as it was, and it says why.
    pub fn wants(&mut self, extras: Extras) -> Result<(), JsValue> {
        if extras == self.extras {
            return Ok(());
        }
        let gl = self.gl.clone();
        let fresh = programs(&gl, &extras)?;
        let shadows = (extras.shadows)
            .then(|| {
                let far = || Shadows::new(&gl, true, true);
                let far = extras.farther.then(far).transpose()?;
                Ok::<_, JsValue>((Shadows::new(&gl, false, extras.farther)?, far))
            })
            .transpose();
        let after = (extras.afterwards())
            .then(|| {
                let samples = gl.get_parameter(Gl::SAMPLES)?.as_f64().unwrap_or(0.0);
                let mut after = After::new(&gl, extras, samples as i32)?;
                // Whether the card can do it shows now, and not in the middle of a walk.
                after.begin([self.canvas.width() as i32, self.quality.lines as i32])?;
                Ok::<After, JsValue>(after)
            })
            .transpose();
        gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
        let (shadows, after) = match (shadows, after) {
            (Ok(shadows), Ok(after)) => (shadows, after),
            (Err(why), _) | (_, Err(why)) => {
                fresh.iter().for_each(|p| p.delete(&gl));
                return Err(why);
            }
        };
        let [ground, land, things] = fresh;
        for (old, new) in [
            (&mut self.ground, ground),
            (&mut self.land, land),
            (&mut self.things, things),
        ] {
            std::mem::replace(old, new).delete(&gl);
        }
        let (near, far) = shadows.unzip();
        (self.shadows, self.far_shadows) = (near, far.flatten());
        (self.after, self.extras) = (after, extras);
        self.tone();
        Ok(())
    }

    /// The textures of walls, roofs and sprites, as one array.
    fn skins(gl: &Gl) -> Result<WebGlTexture, JsValue> {
        let t = gl.create_texture().ok_or("no texture")?;
        gl.active_texture(Gl::TEXTURE1);
        gl.bind_texture(Gl::TEXTURE_2D_ARRAY, Some(&t));
        hard_pixels(gl, Gl::TEXTURE_2D_ARRAY, Gl::REPEAT);
        // The smaller sizes are for what is far away or at a slant: `mean` in `things.frag`.
        let soft = Gl::LINEAR_MIPMAP_LINEAR as i32;
        gl.tex_parameteri(Gl::TEXTURE_2D_ARRAY, Gl::TEXTURE_MIN_FILTER, soft);
        Ok(t)
    }

    /// Throws away the last town and puts the ground of a new one on the graphics card.
    pub fn open(&mut self, scene: &Scene) -> Result<(), JsValue> {
        self.forget(0);
        self.forget(1);
        for (_, p) in self.patches.drain() {
            p.delete(&self.gl);
        }
        for (_, tile) in self.tiles.drain() {
            forget_tile(&self.gl, &tile);
        }
        self.first = true;
        self.lay(0, scene)
    }

    /// Puts the ground of the other town there.
    pub fn open_other(&mut self, scene: &Scene) -> Result<(), JsValue> {
        self.forget(1);
        self.lay(1, scene)
    }

    /// Puts some rows of the ground of a town on the graphics card, before it takes the place of the other one.
    pub fn lay_rows(&mut self, ground: &Ground, from: usize, rows: usize) -> Result<(), JsValue> {
        let gl = &self.gl;
        if from == 0 {
            gl.delete_texture(self.laying.as_ref());
            self.laying = Some(field(gl, ground.w, ground.h)?);
        }
        let to = (from + rows).min(ground.h);
        let kinds = &ground.kinds[from * ground.w..to * ground.w];
        let kinds: Vec<u8> = kinds.iter().map(|k| *k as u8).collect();
        gl.active_texture(Gl::TEXTURE0);
        gl.bind_texture(Gl::TEXTURE_2D, self.laying.as_ref());
        fill_rows(gl, ground.w, from, &kinds)
    }

    /// All of its rows are there: it is the other town from now on.
    pub fn other_is_laid(&mut self) {
        self.forget(1);
        self.towns[1].kinds = self.laying.take();
    }

    /// The other town is the one that one is at now, and the other way round.
    pub fn cross(&mut self) {
        self.towns.swap(0, 1);
        self.far_shadows.iter_mut().for_each(Shadows::forget);
    }

    fn lay(&mut self, town: usize, scene: &Scene) -> Result<(), JsValue> {
        let ground = &scene.town.ground;
        let bytes: Vec<u8> = ground.kinds.iter().map(|k| *k as u8).collect();
        self.towns[town].kinds = Some(raster(&self.gl, ground.w, ground.h, &bytes)?);
        Ok(())
    }

    fn forget(&mut self, town: usize) {
        let town = std::mem::take(&mut self.towns[town]);
        for p in town.pieces.values().chain(&town.hills) {
            p.delete(&self.gl);
        }
        self.gl.delete_texture(town.kinds.as_ref());
    }

    pub fn paint(
        &mut self,
        scene: &Scene,
        moving: &Moving,
        camera: &Camera,
        lights: &Lights,
        beyond: &Beyond,
        spare: &mut Spare,
    ) -> Result<(), JsValue> {
        let gl = self.gl.clone();
        let seen = scene.in_sight(camera);
        // One sees the sky only with the street.
        let (light, beyond) = match seen.street {
            Some(_) => (&lights.street, *beyond),
            None => (&lights.rooms, Beyond::default()),
        };
        for (piece, moving) in self.moving.iter_mut().zip([&moving.rooms, &moving.street]) {
            if !moving.corners.is_empty() {
                piece.fill(&gl, moving, Gl::DYNAMIC_DRAW);
            }
        }
        // The first picture of a town waits for what is near. After that a few new squares a frame are enough, near ones
        // first, and the far ones come out of the haze anyway.
        spare.begin(FOR_THE_CARD);
        let mut making = Making { made: 0, spare };
        (self.triangles, self.draws) = (0, 1);
        let outside = seen.street.is_some();
        if self.extras != Extras::default() {
            let moves = !moving.street.corners.is_empty();
            self.look_around(scene, camera, light, outside, &beyond, moves, &mut making)?;
        }
        let size = [self.canvas.width() as i32, self.quality.lines as i32];
        if let Some(after) = &mut self.after {
            after.begin(size)?;
        }
        gl.viewport(0, 0, size[0], size[1]);
        gl.clear_depth(1.0);
        gl.enable(Gl::DEPTH_TEST);
        gl.clear(Gl::DEPTH_BUFFER_BIT);

        // The sky goes over all of the picture, and puts down how deep the ground is.
        gl.depth_func(Gl::ALWAYS);
        self.look(&self.ground, camera, light, outside);
        gl.bind_vertex_array(Some(&self.empty));
        self.plane(
            0,
            scene,
            camera,
            if beyond.land.is_some() { 1.0 } else { 0.0 },
        );
        gl.depth_func(Gl::LESS);
        if let Some((other, at)) = beyond.other {
            self.plane(1, other, &camera.from(at), 2.0);
        }

        gl.active_texture(Gl::TEXTURE1);
        gl.bind_texture(Gl::TEXTURE_2D_ARRAY, Some(&self.textures));
        if let Some(land) = &beyond.land {
            let mut towns = vec![scene.town.ground.oblong([0.0; 2])];
            towns
                .extend((beyond.other).map(|(other, at)| other.town.ground.oblong([at[0], at[2]])));
            self.spread(land, &towns, camera, light, making.spare)?;
        }
        if seen.street.is_some() {
            self.hills(0, scene, camera, light)?;
        }
        if let Some((other, at)) = beyond.other {
            self.hills(1, other, &camera.from(at), light)?;
        }
        let street = seen.street.unwrap_or_default();
        // Each side of a door in its own light.
        for (seen, moving, light, n) in [
            (seen.rooms, &moving.rooms, &lights.rooms, 0),
            (street, &moving.street, &lights.street, 1),
        ] {
            self.squares((0, n == 1), scene, seen, camera, light, &mut making)?;
            if !moving.corners.is_empty() {
                self.moving[n].draw(&gl);
                self.triangles += moving.triangles();
                self.draws += 1;
            }
        }
        if let Some((other, at)) = beyond.other {
            let camera = camera.from(at);
            let street = other.in_sight(&camera).street.unwrap_or_default();
            self.squares(
                (1, true),
                other,
                street,
                &camera,
                &lights.street,
                &mut making,
            )?;
        }
        if let Some(after) = &self.after {
            after.finish(camera, &self.empty);
        }
        gl.bind_vertex_array(None);
        self.first = false;
        Ok(())
    }

    /// Something in a square of the first town isn't as it was.
    pub fn unmake(&mut self, square: Square) {
        if let Some(piece) = self.towns[0].pieces.remove(&square) {
            piece.delete(&self.gl);
        }
    }

    /// Gets ready what the extras need to know, and paints the picture that the sun sees.
    #[expect(clippy::too_many_arguments, reason = "a picture is made of all this")]
    fn look_around(
        &mut self,
        scene: &Scene,
        camera: &Camera,
        light: &Light,
        outside: bool,
        beyond: &Beyond,
        moves: bool,
        making: &mut Making,
    ) -> Result<(), JsValue> {
        let casting = light.casts().filter(|_| outside && self.extras.shadows);
        self.around = Around {
            casting: casting
                .zip(self.shadows.as_ref())
                .map(|(c, s)| (c, s.middle(camera, &c))),
            far: None,
            room: LAMPS[usize::from(self.extras.farther)],
            lamps: if outside && self.extras.lamps && light.lamps > 0.0 {
                scene.lamps(camera, self.extras.farther)
            } else {
                vec![]
            },
            // The waves begin anew every hour, or there would be no steps left between two numbers.
            seconds: self.seconds.rem_euclid(3600.0) as f32,
        };
        let (Some(shadows), true) = (&self.shadows, casting.is_some()) else {
            return Ok(());
        };
        let gl = &self.gl;
        gl.active_texture(Gl::TEXTURE1);
        gl.bind_texture(Gl::TEXTURE_2D_ARRAY, Some(&self.textures));
        let (spot, reach) = shadows.around(camera);
        let squares = scene.casters(spot, reach);
        for s in &squares {
            let waits = !Scene::small(*s) && !self.first;
            made(gl, &mut self.towns[0].pieces, scene, *s, waits, making)?;
        }
        shadows.begin(&self.around);
        shadows.eye(camera.eye);
        let pieces = squares.iter().filter_map(|s| self.towns[0].pieces.get(s));
        let moving = moves.then_some(&self.moving[1]);
        let mut all = vec![extras::cast(gl, pieces.chain(moving))];
        for p in beyond.land.iter().flat_map(|land| land.near(spot, reach)) {
            shadows.eye(camera.from(p.at).eye);
            let trees = self.patches.get(&p.key).map(|p| &p.trees);
            all.push(extras::cast(gl, trees.into_iter()));
        }
        shadows.end();
        if let (Some(far), Some(casting)) = (&mut self.far_shadows, casting) {
            self.around.far = far.lasts(camera.eye);
            if self.around.far.is_none() {
                let middle = far.middle(camera, &casting);
                let (spot, reach) = far.around(camera);
                let now = Around {
                    casting: Some((casting, middle)),
                    ..Around::default()
                };
                far.begin(&now);
                far.eye(camera.eye);
                // Only what is there already: nothing is made for a shadow that nobody would miss.
                let squares = scene.casters(spot, reach);
                let pieces = squares.iter().filter_map(|s| self.towns[0].pieces.get(s));
                all.push(extras::cast(gl, pieces));
                for p in beyond.land.iter().flat_map(|land| land.near(spot, reach)) {
                    far.eye(camera.from(p.at).eye);
                    let trees = self.patches.get(&p.key).map(|p| &p.trees);
                    all.push(extras::cast(gl, trees.into_iter()));
                }
                far.end();
                self.around.far = Some(far.is_painted(camera.eye, &casting, middle));
            }
        }
        for (triangles, draws) in all {
            self.triangles += triangles;
            self.draws += draws;
        }
        Ok(())
    }

    /// Looks through a program at the street or a room.
    fn look(&self, program: &Program, camera: &Camera, light: &Light, street: bool) {
        program.look_through(&self.gl, camera, light, &self.quality);
        if self.extras != Extras::default() {
            self.around.tell(&self.gl, program, street);
        }
    }

    /// The ground of one of the two towns, over all of the picture.
    fn plane(&mut self, town: usize, scene: &Scene, camera: &Camera, how: f32) {
        let gl = &self.gl;
        let at = &self.ground.at;
        let field = &scene.town.ground;
        let [x, y, z] = camera.eye;
        gl.uniform3f(at.get("eye"), x, y - scene.ground(camera), z);
        gl.uniform4f(at.get("field"), field.x0, field.z0, field.cell, how);
        gl.active_texture(Gl::TEXTURE0);
        gl.bind_texture(Gl::TEXTURE_2D, self.towns[town].kinds.as_ref());
        gl.draw_arrays(Gl::TRIANGLES, 0, 3);
        self.draws += 1;
    }

    /// The ground of the hills in one of the two towns, over its level ground.
    fn hills(
        &mut self,
        town: usize,
        scene: &Scene,
        camera: &Camera,
        light: &Light,
    ) -> Result<(), JsValue> {
        if scene.town.is_level() {
            return Ok(());
        }
        let gl = &self.gl;
        if self.towns[town].hills.is_none() {
            self.towns[town].hills = Some(Piece::relief(gl, scene.hills())?);
        }
        self.look(&self.land, camera, light, true);
        let Town { kinds, hills, .. } = &self.towns[town];
        let at = &self.land.at;
        // Nothing hides a part of it.
        let edges = [1.0f32, 1.0, -1.0, -1.0].repeat(2);
        gl.uniform4fv_with_f32_array(at.get("towns"), &edges);
        let field = &scene.town.ground;
        gl.uniform4f(at.get("field"), field.x0, field.z0, field.cell, 0.0);
        gl.active_texture(Gl::TEXTURE0);
        gl.bind_texture(Gl::TEXTURE_2D, kinds.as_ref());
        if let Some(hills) = hills {
            hills.draw(gl);
            self.triangles += hills.count as usize / 3;
            self.draws += 1;
        }
        Ok(())
    }

    /// Squares of one of the two towns, in its street or in its rooms.
    fn squares(
        &mut self,
        (town, street): (usize, bool),
        scene: &Scene,
        seen: Vec<Square>,
        camera: &Camera,
        light: &Light,
        making: &mut Making,
    ) -> Result<(), JsValue> {
        self.look(&self.things, camera, light, street);
        let gl = &self.gl;
        gl.uniform2f(self.things.at.get("lamps"), light.lamps, light.wet);
        let pieces = &mut self.towns[town].pieces;
        if pieces.len() + seen.len() > KEPT.max(seen.len() * 3) {
            pieces.retain(|s, p| {
                let stays = seen.contains(s);
                if !stays {
                    p.delete(gl);
                }
                stays
            });
        }
        for s in seen {
            let waits = !Scene::small(s) && !(self.first && scene.away(s, camera) < AT_ONCE);
            let Some(piece) = made(gl, pieces, scene, s, waits, making)? else {
                continue;
            };
            piece.draw(gl);
            self.triangles += piece.count as usize / 3;
            self.draws += 1;
        }
        Ok(())
    }

    /// The land around the towns: its ground first, and then its trees.
    fn spread(
        &mut self,
        land: &Vista,
        towns: &[[f32; 4]],
        camera: &Camera,
        light: &Light,
        spare: &mut Spare,
    ) -> Result<(), JsValue> {
        let gl = &self.gl;
        let around = land.around;
        self.patches.retain(|key, patch| {
            let there = around.piece(*key).is_some();
            if !there {
                patch.delete(gl);
            }
            there
        });
        let (first, mut laid) = (self.first, 0);
        let mut may_lay = || {
            let may = first || spare.allows(laid, LAID_A_FRAME);
            laid += usize::from(may);
            may
        };
        let seen = land.in_sight(camera);
        for p in &seen {
            let Some(piece) = around.piece(p.key) else {
                continue;
            };
            match self.patches.entry(p.key) {
                Entry::Vacant(place) if may_lay() => {
                    let kinds: Vec<u8> = piece.kinds.iter().map(|k| *k as u8).collect();
                    place.insert(Patch {
                        ground: (p.step, Piece::land(gl, piece, p.step)?),
                        trees: Piece::new(gl, &growth(piece))?,
                        kinds: raster(gl, KINDS, KINDS, &kinds)?,
                    });
                }
                Entry::Occupied(mut patch) if patch.get().ground.0 != p.step && may_lay() => {
                    let ground = (p.step, Piece::land(gl, piece, p.step)?);
                    let old = std::mem::replace(&mut patch.get_mut().ground, ground);
                    old.1.delete(gl);
                }
                _ => {}
            }
        }
        self.tiles.retain(|key, tile| {
            let there = land.distance.is_some_and(|d| d.tile(*key).is_some());
            if !there {
                forget_tile(gl, tile);
            }
            there
        });
        let far = land.afar(camera);
        for t in &far {
            if let (Entry::Vacant(place), Some(tile)) = (
                self.tiles.entry(t.which),
                land.distance.and_then(|d| d.tile(t.which)),
            ) && may_lay()
            {
                let kinds: Vec<u8> = tile.kinds.iter().map(|k| *k as u8).collect();
                let kinds = raster(gl, GROUND, GROUND, &kinds)?;
                place.insert((Piece::relief(gl, &afar(tile))?, kinds));
            }
        }
        self.look(&self.land, camera, light, true);
        let at = &self.land.at;
        let mut edges = [1.0f32, 1.0, -1.0, -1.0].repeat(2);
        for (edge, town) in edges.as_chunks_mut::<4>().0.iter_mut().zip(towns) {
            let [x, _, z] = camera.eye;
            *edge = [town[0] - x, town[1] - z, town[2] - x, town[3] - z];
        }
        gl.uniform4fv_with_f32_array(at.get("towns"), &edges);
        gl.uniform4f(
            at.get("field"),
            0.0,
            0.0,
            (PIECE / KINDS as f64) as f32,
            0.0,
        );
        gl.active_texture(Gl::TEXTURE0);
        for p in &seen {
            let Some(patch) = self.patches.get(&p.key) else {
                continue;
            };
            let [x, y, z] = camera.from(p.at).eye;
            gl.uniform3f(at.get("eye"), x, y, z);
            gl.bind_texture(Gl::TEXTURE_2D, Some(&patch.kinds));
            patch.ground.1.draw(gl);
            self.triangles += patch.ground.1.count as usize / 3;
            self.draws += 1;
        }
        // What is farther away lies under what is nearer, and leaves out the parts of it that are there in a finer way.
        for t in &far {
            let Some((ground, kinds)) = self.tiles.get(&t.which) else {
                continue;
            };
            let finer = parts(t.which).filter(|(_, (wide, key))| match wide {
                1 => self.patches.contains_key(key) && land.has_its_place(*key, camera),
                _ => self.tiles.contains_key(&(*wide, *key)),
            });
            let finer = finer.fold(0u32, |all, (n, _)| all | 1 << n);
            if finer == u32::from(u16::MAX) {
                continue;
            }
            let [x, y, z] = camera.from(t.at).eye;
            gl.uniform3f(at.get("eye"), x, y, z);
            let cell = f64::from(t.which.0) * PIECE / GROUND as f64;
            gl.uniform4f(at.get("field"), 0.0, 0.0, cell as f32, finer as f32);
            gl.bind_texture(Gl::TEXTURE_2D, Some(kinds));
            ground.draw(gl);
            self.triangles += ground.count as usize / 3;
            self.draws += 1;
        }
        self.look(&self.things, camera, light, true);
        gl.uniform2f(self.things.at.get("lamps"), light.lamps, light.wet);
        for p in &seen {
            let Some(patch) = self.patches.get(&p.key).filter(|p| p.trees.count > 0) else {
                continue;
            };
            let [x, y, z] = camera.from(p.at).eye;
            gl.uniform3f(self.things.at.get("eye"), x, y, z);
            patch.trees.draw(gl);
            self.triangles += patch.trees.count as usize / 3;
            self.draws += 1;
        }
        Ok(())
    }

    /// How many squares are on the graphics card, and pieces and wide tiles of land.
    pub fn kept(&self) -> usize {
        let squares = self.towns.iter().map(|t| t.pieces.len()).sum::<usize>();
        squares + self.patches.len() + self.tiles.len()
    }
}

fn forget_tile(gl: &Gl, (ground, kinds): &(Piece, WebGlTexture)) {
    ground.delete(gl);
    gl.delete_texture(Some(kinds));
}

impl Patch {
    fn delete(&self, gl: &Gl) {
        self.ground.1.delete(gl);
        self.trees.delete(gl);
        gl.delete_texture(Some(&self.kinds));
    }
}

/// The programs for the sky and the ground of a town, for the land, and for what stands on both.
fn programs(gl: &Gl, extras: &Extras) -> Result<[Program; 3], JsValue> {
    let field = ["field", "tones", "kinds"];
    let ground = Program::new(
        gl,
        &shaders::ground(extras),
        &[&VIEW[..], &LIGHT, &field, &SKY, &UNIFORMS].concat(),
    )?;
    let land = Program::new(
        gl,
        &shaders::land(extras),
        &[&VIEW[..], &LIGHT, &field, &["towns"], &SKY, &UNIFORMS].concat(),
    )?;
    let skin = ["lamplight", "lamps", "textures"];
    let things = Program::new(
        gl,
        &shaders::things(extras),
        &[&VIEW[..], &LIGHT, &skin, &UNIFORMS].concat(),
    )?;
    for (program, name, at) in [
        (&ground, "kinds", 0),
        (&land, "kinds", 0),
        (&things, "textures", 1),
    ] {
        gl.use_program(Some(&program.program));
        gl.uniform1i(program.at.get(name), at);
        gl.uniform1i(program.at.get("shadows"), extras::SHADOWS_AT as i32);
        let far = program.at.get("far_shadows");
        gl.uniform1i(far, extras::FAR_SHADOWS_AT as i32);
        let [r, g, b] = palette::rgb(palette::LAMPLIGHT);
        for name in ["lamplight", "lamp_colour"] {
            gl.uniform3f(program.at.get(name), r, g, b);
        }
    }
    Ok([ground, land, things])
}

/// A square that is on the graphics card, or is put there now. Nothing if it has to wait for another frame.
fn made<'a>(
    gl: &Gl,
    pieces: &'a mut HashMap<Square, Piece>,
    scene: &Scene,
    square: Square,
    waits: bool,
    making: &mut Making,
) -> Result<Option<&'a Piece>, JsValue> {
    Ok(match pieces.entry(square) {
        Entry::Occupied(p) => Some(p.into_mut()),
        Entry::Vacant(_) if waits && !making.spare.allows(making.made, MADE_A_FRAME) => None,
        Entry::Vacant(place) => {
            if waits {
                making.made += 1;
            }
            Some(place.insert(Piece::new(gl, &scene.mesh(square))?))
        }
    })
}

/// A raster of kinds of ground, as a texture.
fn raster(gl: &Gl, w: usize, h: usize, kinds: &[u8]) -> Result<WebGlTexture, JsValue> {
    let t = field(gl, w, h)?;
    fill_rows(gl, w, 0, kinds)?;
    Ok(t)
}

/// The texture for one, with nothing in it yet.
fn field(gl: &Gl, w: usize, h: usize) -> Result<WebGlTexture, JsValue> {
    let t = gl.create_texture().ok_or("no texture")?;
    gl.active_texture(Gl::TEXTURE0);
    gl.bind_texture(Gl::TEXTURE_2D, Some(&t));
    gl.tex_storage_2d(Gl::TEXTURE_2D, 1, Gl::R8UI, w as i32, h as i32);
    hard_pixels(gl, Gl::TEXTURE_2D, Gl::CLAMP_TO_EDGE);
    Ok(t)
}

/// Fills some rows of the texture that is bound.
fn fill_rows(gl: &Gl, w: usize, from: usize, kinds: &[u8]) -> Result<(), JsValue> {
    gl.pixel_storei(Gl::UNPACK_ALIGNMENT, 1);
    gl.tex_sub_image_2d_with_i32_and_i32_and_u32_and_type_and_opt_u8_array(
        Gl::TEXTURE_2D,
        0,
        0,
        from as i32,
        w as i32,
        (kinds.len() / w) as i32,
        Gl::RED_INTEGER,
        Gl::UNSIGNED_BYTE,
        Some(kinds),
    )
}

impl Program {
    pub fn delete(&self, gl: &Gl) {
        gl.delete_program(Some(&self.program));
    }

    pub fn new(gl: &Gl, pair: &Pair, names: &[&'static str]) -> Result<Program, JsValue> {
        let program = gl.create_program().ok_or("no program")?;
        for (kind, text) in [
            (Gl::VERTEX_SHADER, &pair.vertex),
            (Gl::FRAGMENT_SHADER, &pair.fragment),
        ] {
            let shader = gl.create_shader(kind).ok_or("no shader")?;
            gl.shader_source(&shader, text);
            gl.compile_shader(&shader);
            let done = gl.get_shader_parameter(&shader, Gl::COMPILE_STATUS);
            if !done.is_truthy() {
                let why = gl.get_shader_info_log(&shader).unwrap_or_default();
                return Err(format!("a shader doesn't compile: {why}").into());
            }
            gl.attach_shader(&program, &shader);
            // It goes with the program.
            gl.delete_shader(Some(&shader));
        }
        gl.link_program(&program);
        let done = gl.get_program_parameter(&program, Gl::LINK_STATUS);
        if !done.is_truthy() {
            let why = gl.get_program_info_log(&program).unwrap_or_default();
            return Err(format!("the shaders don't fit together: {why}").into());
        }
        let at = names
            .iter()
            .filter_map(|n| Some((*n, gl.get_uniform_location(&program, n)?)))
            .collect();
        Ok(Program { program, at })
    }

    fn look_through(&self, gl: &Gl, c: &Camera, light: &Light, quality: &Quality) {
        gl.use_program(Some(&self.program));
        let (ahead, right) = c.ways();
        gl.uniform3f(self.at.get("eye"), c.eye[0], c.eye[1], c.eye[2]);
        gl.uniform4f(self.at.get("ways"), ahead[0], ahead[1], right[0], right[1]);
        gl.uniform4f(self.at.get("view"), Camera::HALF, c.shape, c.pitch, c.far);
        let (lines, taps) = (quality.lines as f32, f32::from(quality.taps));
        gl.uniform2f(self.at.get("quality"), lines, taps);
        let [r, g, b] = light.haze;
        gl.uniform3f(self.at.get("haze"), r, g, b);
        let [r, g, b] = light.sun;
        gl.uniform3f(self.at.get("sun"), r, g, b);
        if let Some(heavens) = self.at.get("heavens") {
            self.sky(gl, light);
            gl.uniform4f(Some(heavens), light.night, light.halo, MOON_SIZE, SUN_SIZE);
        }
    }

    /// The sky, for whatever paints it.
    fn sky(&self, gl: &Gl, light: &Light) {
        let (sun_at, moon_at) = (light.sun_at, light.moon_at);
        for (name, [x, y, z]) in SKY
            .into_iter()
            .zip([light.sky, sun_at, moon_at, light.moon])
        {
            gl.uniform3f(self.at.get(name), x, y, z);
        }
        let [r, g, b] = light.cloud;
        gl.uniform4f(self.at.get("clouds"), r, g, b, light.covers);
        gl.uniform2f(self.at.get("drift"), light.drift[0], light.drift[1]);
    }
}

impl Piece {
    fn new(gl: &Gl, mesh: &Mesh) -> Result<Piece, JsValue> {
        let list = gl.create_vertex_array().ok_or("no vertex array")?;
        gl.bind_vertex_array(Some(&list));
        let corners = gl.create_buffer().ok_or("no buffer")?;
        gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&corners));
        for (n, size, kind, at) in [
            (0, 3, Gl::FLOAT, 0),
            (1, 2, Gl::FLOAT, 12),
            (2, 1, Gl::FLOAT, 20),
            (3, 2, Gl::UNSIGNED_BYTE, 24),
            (4, 1, Gl::UNSIGNED_SHORT, 26),
        ] {
            gl.enable_vertex_attrib_array(n);
            gl.vertex_attrib_pointer_with_i32(n, size, kind, false, CORNER, at);
        }
        let mut piece = Piece {
            corners,
            list,
            count: 0,
        };
        piece.fill(gl, mesh, Gl::STATIC_DRAW);
        Ok(piece)
    }

    /// The ground of a piece of land.
    fn land(gl: &Gl, piece: &LandPiece, step: u8) -> Result<Piece, JsValue> {
        Piece::relief(gl, &relief(piece, step))
    }

    /// Ground that isn't level.
    fn relief(gl: &Gl, corners: &[Corner]) -> Result<Piece, JsValue> {
        let list = gl.create_vertex_array().ok_or("no vertex array")?;
        gl.bind_vertex_array(Some(&list));
        let buffer = gl.create_buffer().ok_or("no buffer")?;
        gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&buffer));
        gl.enable_vertex_attrib_array(0);
        gl.vertex_attrib_pointer_with_i32(0, 4, Gl::FLOAT, false, LAND_CORNER, 0);
        let bytes: Vec<u8> = (corners.iter().flatten())
            .flat_map(|v| v.to_le_bytes())
            .collect();
        gl.buffer_data_with_u8_array(Gl::ARRAY_BUFFER, &bytes, Gl::STATIC_DRAW);
        Ok(Piece {
            corners: buffer,
            list,
            count: corners.len() as i32,
        })
    }

    pub fn draw(&self, gl: &Gl) {
        gl.bind_vertex_array(Some(&self.list));
        gl.draw_arrays(Gl::TRIANGLES, 0, self.count);
    }

    fn delete(&self, gl: &Gl) {
        gl.delete_vertex_array(Some(&self.list));
        gl.delete_buffer(Some(&self.corners));
    }

    /// Puts other triangles in it.
    fn fill(&mut self, gl: &Gl, mesh: &Mesh, how: u32) {
        let mut bytes = Vec::with_capacity(mesh.corners.len() * CORNER as usize);
        for v in &mesh.corners {
            for f in v.at.iter().chain(&v.uv).chain([&v.side]) {
                bytes.extend(f.to_le_bytes());
            }
            bytes.extend([v.layer, (v.shade * 255.0) as u8]);
            bytes.extend(v.paint.to_le_bytes());
        }
        gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&self.corners));
        gl.buffer_data_with_u8_array(Gl::ARRAY_BUFFER, &bytes, how);
        self.count = mesh.corners.len() as i32;
    }
}

fn hard_pixels(gl: &Gl, target: u32, wrap: u32) {
    for (what, how) in [
        (Gl::TEXTURE_MIN_FILTER, Gl::NEAREST),
        (Gl::TEXTURE_MAG_FILTER, Gl::NEAREST),
        (Gl::TEXTURE_WRAP_S, wrap),
        (Gl::TEXTURE_WRAP_T, wrap),
    ] {
        gl.tex_parameteri(target, what, how as i32);
    }
}
