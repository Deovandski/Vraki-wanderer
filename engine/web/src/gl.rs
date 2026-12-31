//! The WebGL 2 painter: one draw for the sky and the ground, and one for each square of the town in sight.

use look::{
    Camera, Dress, LAYERS, LINES, Light, Lights, MOON_SIZE, Mesh, Moving, SUN_SIZE, Scene, Square,
    TEXELS, palette, sizes, textures,
};
use std::collections::{HashMap, hash_map::Entry};
use town::Kind;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{
    HtmlCanvasElement, WebGl2RenderingContext as Gl, WebGlBuffer, WebGlProgram, WebGlTexture,
    WebGlUniformLocation, WebGlVertexArrayObject,
};

/// Bytes in one corner on the graphics card.
const CORNER: i32 = 28;
/// The most squares kept on the graphics card, and how many are made in one frame while walking.
const KEPT: usize = 600;
const MADE_A_FRAME: usize = 6;

struct Program {
    program: WebGlProgram,
    at: HashMap<&'static str, WebGlUniformLocation>,
}

struct Piece {
    corners: WebGlBuffer,
    list: WebGlVertexArrayObject,
    count: i32,
}

pub struct GlPainter {
    gl: Gl,
    canvas: HtmlCanvasElement,
    ground: Program,
    things: Program,
    empty: WebGlVertexArrayObject,
    textures: WebGlTexture,
    kinds: Option<WebGlTexture>,
    pieces: HashMap<Square, Piece>,
    /// What moves: filled anew for every picture.
    /// What moves in the rooms, and in the street.
    moving: [Piece; 2],
    /// How many triangles the last picture had in sight.
    pub triangles: usize,
    /// How many draws it took.
    pub draws: usize,
}

const VIEW: [&str; 3] = ["eye", "ways", "view"];
const LIGHT: [&str; 2] = ["haze", "sun"];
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
            include_str!("shaders/ground.frag"),
            &[
                &VIEW[..],
                &LIGHT[..],
                &["field", "tones", "kinds"],
                &SKY[..],
            ]
            .concat(),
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
        gl.use_program(Some(&ground.program));
        gl.uniform1i(ground.at.get("kinds"), 0);
        gl.use_program(Some(&things.program));
        gl.uniform1i(things.at.get("textures"), 1);
        let light = palette::rgb(palette::LAMPLIGHT);
        gl.uniform3f(things.at.get("lamplight"), light[0], light[1], light[2]);
        GlPainter {
            gl,
            canvas,
            ground,
            things,
            empty,
            textures,
            kinds: None,
            pieces: HashMap::new(),
            moving,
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
        gl.use_program(Some(&self.ground.program));
        gl.uniform3fv_with_f32_array(self.ground.at.get("tones"), &tones);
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
        self.forget();
        let gl = &self.gl;
        let ground = &scene.town.ground;
        let bytes: Vec<u8> = ground.kinds.iter().map(|k| *k as u8).collect();
        let t = gl.create_texture().ok_or("no texture")?;
        gl.active_texture(Gl::TEXTURE0);
        gl.bind_texture(Gl::TEXTURE_2D, Some(&t));
        gl.pixel_storei(Gl::UNPACK_ALIGNMENT, 1);
        gl.tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_u8_array(
            Gl::TEXTURE_2D,
            0,
            Gl::R8UI as i32,
            ground.w as i32,
            ground.h as i32,
            0,
            Gl::RED_INTEGER,
            Gl::UNSIGNED_BYTE,
            Some(&bytes),
        )?;
        hard_pixels(gl, Gl::TEXTURE_2D, Gl::CLAMP_TO_EDGE);
        self.kinds = Some(t);
        Ok(())
    }

    fn forget(&mut self) {
        for (_, p) in self.pieces.drain() {
            self.gl.delete_vertex_array(Some(&p.list));
            self.gl.delete_buffer(Some(&p.corners));
        }
        self.gl.delete_texture(self.kinds.take().as_ref());
    }

    pub fn paint(
        &mut self,
        scene: &Scene,
        moving: &Moving,
        camera: &Camera,
        lights: &Lights,
    ) -> Result<(), JsValue> {
        let gl = self.gl.clone();
        let seen = scene.in_sight(camera);
        // One sees the sky only with the street.
        let light = match seen.street {
            Some(_) => &lights.street,
            None => &lights.rooms,
        };
        gl.viewport(0, 0, self.canvas.width() as i32, LINES as i32);
        gl.clear_depth(1.0);
        gl.clear(Gl::DEPTH_BUFFER_BIT);

        gl.disable(Gl::DEPTH_TEST);
        self.ground.look_through(&gl, camera, light);
        let field = &scene.town.ground;
        let at = &self.ground.at;
        let [x, y, z] = camera.eye;
        gl.uniform3f(at.get("eye"), x, y - scene.ground(camera), z);
        gl.uniform4f(at.get("field"), field.x0, field.z0, field.cell, 0.0);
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
        gl.active_texture(Gl::TEXTURE0);
        gl.bind_texture(Gl::TEXTURE_2D, self.kinds.as_ref());
        gl.bind_vertex_array(Some(&self.empty));
        gl.draw_arrays(Gl::TRIANGLES, 0, 3);

        gl.enable(Gl::DEPTH_TEST);
        gl.active_texture(Gl::TEXTURE1);
        gl.bind_texture(Gl::TEXTURE_2D_ARRAY, Some(&self.textures));
        let street = seen.street.unwrap_or_default();
        if self.pieces.len() + street.len() + seen.rooms.len() > KEPT {
            let kinds = self.kinds.take();
            self.forget();
            self.kinds = kinds;
        }
        // The first picture of a town waits for everything. After that a few new squares a frame are enough, near ones
        // first, and the far ones come out of the haze anyway.
        let mut may_make = if self.pieces.is_empty() {
            usize::MAX
        } else {
            MADE_A_FRAME
        };
        (self.triangles, self.draws) = (0, 1);
        // Each side of a door in its own light.
        for (seen, moving, light, n) in [
            (seen.rooms, &moving.rooms, &lights.rooms, 0),
            (street, &moving.street, &lights.street, 1),
        ] {
            self.things.look_through(&gl, camera, light);
            gl.uniform2f(self.things.at.get("lamps"), light.lamps, light.wet);
            for s in seen {
                let piece = match self.pieces.entry(s) {
                    Entry::Occupied(p) => p.into_mut(),
                    Entry::Vacant(_) if may_make == 0 && !Scene::small(s) => continue,
                    Entry::Vacant(place) => {
                        if !Scene::small(s) {
                            may_make -= 1;
                        }
                        place.insert(Piece::new(&gl, &scene.mesh(s))?)
                    }
                };
                gl.bind_vertex_array(Some(&piece.list));
                gl.draw_arrays(Gl::TRIANGLES, 0, piece.count);
                self.triangles += piece.count as usize / 3;
                self.draws += 1;
            }
            if !moving.corners.is_empty() {
                let piece = &mut self.moving[n];
                piece.fill(&gl, moving, Gl::DYNAMIC_DRAW);
                gl.bind_vertex_array(Some(&piece.list));
                gl.draw_arrays(Gl::TRIANGLES, 0, piece.count);
                self.triangles += moving.triangles();
                self.draws += 1;
            }
        }
        gl.bind_vertex_array(None);
        Ok(())
    }

    /// How many squares are on the graphics card.
    pub fn kept(&self) -> usize {
        self.pieces.len()
    }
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

    fn look_through(&self, gl: &Gl, c: &Camera, light: &Light) {
        gl.use_program(Some(&self.program));
        let (ahead, right) = c.ways();
        gl.uniform3f(self.at.get("eye"), c.eye[0], c.eye[1], c.eye[2]);
        gl.uniform4f(self.at.get("ways"), ahead[0], ahead[1], right[0], right[1]);
        gl.uniform4f(self.at.get("view"), Camera::HALF, c.shape, c.pitch, c.far);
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
