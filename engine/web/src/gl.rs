//! The WebGL 2 painter: one draw for the sky and the ground, and one for each square of the town in sight and for each
//! piece of the land.

use land::{KINDS, PIECE, Piece as LandPiece};
use look::{
    Beyond, Camera, Corner, Dress, Key, LAYERS, Light, Lights, MOON_SIZE, Mesh, Moving, Quality,
    SUN_SIZE, Scene, Square, TEXELS, Vista, growth, palette, relief, sizes, textures,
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
const MADE_A_FRAME: usize = 6;
/// How many pieces of land are put on the graphics card in one frame: the ground of one is some thousand triangles.
const LAID_A_FRAME: usize = 2;
/// The first picture of a town waits for everything this near, in metres.
const AT_ONCE: f32 = 420.0;

struct Program {
    program: WebGlProgram,
    at: HashMap<&'static str, WebGlUniformLocation>,
}

struct Piece {
    corners: WebGlBuffer,
    list: WebGlVertexArrayObject,
    count: i32,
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
    /// Nothing was painted since the town was opened.
    first: bool,
    /// What moves in the rooms, and in the street: filled anew for every picture.
    moving: [Piece; 2],
    /// How fine the picture is.
    pub quality: Quality,
    /// How many triangles the last picture had in sight.
    pub triangles: usize,
    /// How many draws it took.
    pub draws: usize,
}

const PATTERN: &str = include_str!("shaders/pattern.glsl");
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
        let ground = Program::new(
            &gl,
            include_str!("shaders/ground.vert"),
            &[PATTERN, include_str!("shaders/ground.frag")].concat(),
            &[
                &VIEW[..],
                &LIGHT[..],
                &["field", "tones", "kinds"],
                &SKY[..],
            ]
            .concat(),
        )?;
        let land = Program::new(
            &gl,
            include_str!("shaders/land.vert"),
            &[PATTERN, include_str!("shaders/land.frag")].concat(),
            &[&VIEW[..], &LIGHT[..], &["field", "tones", "kinds", "towns"]].concat(),
        )?;
        let things = Program::new(
            &gl,
            include_str!("shaders/things.vert"),
            include_str!("shaders/things.frag"),
            &[&VIEW[..], &LIGHT[..], &["lamplight", "lamps", "textures"]].concat(),
        )?;
        let empty = gl.create_vertex_array().ok_or("no vertex array")?;
        let textures = Self::skins(&gl)?;
        let nothing = || Piece::new(&gl, &Mesh::default());
        let moving = [nothing()?, nothing()?];
        for program in [&ground, &land] {
            gl.use_program(Some(&program.program));
            gl.uniform1i(program.at.get("kinds"), 0);
        }
        gl.use_program(Some(&things.program));
        gl.uniform1i(things.at.get("textures"), 1);
        let light = palette::rgb(palette::LAMPLIGHT);
        gl.uniform3f(things.at.get("lamplight"), light[0], light[1], light[2]);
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
            first: true,
            moving,
            quality: Quality::USUAL,
            triangles: 0,
            draws: 0,
        }
        .dressed()
    }

    /// Ready to paint, as everything looks in summer.
    fn dressed(self) -> Result<GlPainter, JsValue> {
        self.wear(&Dress::SUMMER, &textures())?;
        Ok(self)
    }

    /// Paints in a season's colours from now on, with the textures that [`Dress::textures`] made.
    pub fn wear(&self, dress: &Dress, textures: &[u8]) -> Result<(), JsValue> {
        let gl = &self.gl;
        let tones: Vec<f32> = Kind::ALL
            .iter()
            .flat_map(|k| dress.ground(*k))
            .flat_map(palette::rgb)
            .collect();
        for program in [&self.ground, &self.land] {
            gl.use_program(Some(&program.program));
            gl.uniform3fv_with_f32_array(program.at.get("tones"), &tones);
        }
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
    ) -> Result<(), JsValue> {
        let gl = self.gl.clone();
        let seen = scene.in_sight(camera);
        // One sees the sky only with the street.
        let (light, beyond) = match seen.street {
            Some(_) => (&lights.street, *beyond),
            None => (&lights.rooms, Beyond::default()),
        };
        gl.viewport(0, 0, self.canvas.width() as i32, self.quality.lines as i32);
        gl.clear_depth(1.0);
        gl.enable(Gl::DEPTH_TEST);
        gl.clear(Gl::DEPTH_BUFFER_BIT);
        (self.triangles, self.draws) = (0, 1);

        // The sky goes over all of the picture, and puts down how deep the ground is.
        gl.depth_func(Gl::ALWAYS);
        self.ground.look_through(&gl, camera, light, &self.quality);
        let at = &self.ground.at;
        let (sun_at, moon_at) = (light.sun_at, light.moon_at);
        for (name, [x, y, z]) in SKY
            .into_iter()
            .zip([light.sky, sun_at, moon_at, light.moon])
        {
            gl.uniform3f(at.get(name), x, y, z);
        }
        let heavens = at.get("heavens");
        gl.uniform4f(heavens, light.night, light.halo, MOON_SIZE, SUN_SIZE);
        let [r, g, b] = light.cloud;
        gl.uniform4f(at.get("clouds"), r, g, b, light.covers);
        gl.uniform2f(at.get("drift"), light.drift[0], light.drift[1]);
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
        // The first picture of a town waits for what is near. After that a few new squares a frame are enough, near ones
        // first, and the far ones come out of the haze anyway.
        let mut may_make = MADE_A_FRAME;
        if let Some(land) = &beyond.land {
            let mut towns = vec![scene.town.ground.oblong([0.0; 2])];
            towns
                .extend((beyond.other).map(|(other, at)| other.town.ground.oblong([at[0], at[2]])));
            self.spread(land, &towns, camera, light)?;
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
            self.squares(0, scene, seen, camera, light, &mut may_make)?;
            if !moving.corners.is_empty() {
                let piece = &mut self.moving[n];
                piece.fill(&gl, moving, Gl::DYNAMIC_DRAW);
                piece.draw(&gl);
                self.triangles += moving.triangles();
                self.draws += 1;
            }
        }
        if let Some((other, at)) = beyond.other {
            let camera = camera.from(at);
            let street = other.in_sight(&camera).street.unwrap_or_default();
            self.squares(1, other, street, &camera, &lights.street, &mut may_make)?;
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
        if scene.town.hills.is_empty() {
            return Ok(());
        }
        let gl = &self.gl;
        let Town { kinds, hills, .. } = &mut self.towns[town];
        if hills.is_none() {
            *hills = Some(Piece::relief(gl, scene.hills())?);
        }
        self.land.look_through(gl, camera, light, &self.quality);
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

    /// Squares of one of the two towns.
    fn squares(
        &mut self,
        town: usize,
        scene: &Scene,
        seen: Vec<Square>,
        camera: &Camera,
        light: &Light,
        may_make: &mut usize,
    ) -> Result<(), JsValue> {
        let gl = &self.gl;
        self.things.look_through(gl, camera, light, &self.quality);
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
            let piece = match pieces.entry(s) {
                Entry::Occupied(p) => p.into_mut(),
                Entry::Vacant(place) => {
                    let waits =
                        !Scene::small(s) && !(self.first && scene.away(s, camera) < AT_ONCE);
                    if waits && *may_make == 0 {
                        continue;
                    }
                    if waits {
                        *may_make -= 1;
                    }
                    place.insert(Piece::new(gl, &scene.mesh(s))?)
                }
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
        let mut may_lay = if self.first { usize::MAX } else { LAID_A_FRAME };
        let seen = land.in_sight(camera);
        for p in &seen {
            let Some(piece) = around.piece(p.key) else {
                continue;
            };
            match self.patches.entry(p.key) {
                Entry::Vacant(place) if may_lay > 0 => {
                    may_lay -= 1;
                    let kinds: Vec<u8> = piece.kinds.iter().map(|k| *k as u8).collect();
                    place.insert(Patch {
                        ground: (p.step, Piece::land(gl, piece, p.step)?),
                        trees: Piece::new(gl, &growth(piece))?,
                        kinds: raster(gl, KINDS, KINDS, &kinds)?,
                    });
                }
                Entry::Occupied(mut patch) if patch.get().ground.0 != p.step && may_lay > 0 => {
                    may_lay -= 1;
                    let ground = (p.step, Piece::land(gl, piece, p.step)?);
                    let old = std::mem::replace(&mut patch.get_mut().ground, ground);
                    old.1.delete(gl);
                }
                _ => {}
            }
        }
        self.land.look_through(gl, camera, light, &self.quality);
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
        self.things.look_through(gl, camera, light, &self.quality);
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

    /// How many squares are on the graphics card, and pieces of land.
    pub fn kept(&self) -> usize {
        self.towns.iter().map(|t| t.pieces.len()).sum::<usize>() + self.patches.len()
    }
}

impl Patch {
    fn delete(&self, gl: &Gl) {
        self.ground.1.delete(gl);
        self.trees.delete(gl);
        gl.delete_texture(Some(&self.kinds));
    }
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
    fn new(
        gl: &Gl,
        vertex: &str,
        fragment: &str,
        names: &[&'static str],
    ) -> Result<Program, JsValue> {
        let program = gl.create_program().ok_or("no program")?;
        for (kind, text) in [(Gl::VERTEX_SHADER, vertex), (Gl::FRAGMENT_SHADER, fragment)] {
            let shader = gl.create_shader(kind).ok_or("no shader")?;
            gl.shader_source(&shader, text);
            gl.compile_shader(&shader);
            let done = gl.get_shader_parameter(&shader, Gl::COMPILE_STATUS);
            if !done.is_truthy() {
                let why = gl.get_shader_info_log(&shader).unwrap_or_default();
                return Err(format!("a shader doesn't compile: {why}").into());
            }
            gl.attach_shader(&program, &shader);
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

    fn draw(&self, gl: &Gl) {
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
