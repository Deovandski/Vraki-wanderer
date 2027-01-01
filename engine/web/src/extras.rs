//! The extras of the WebGL painter: the picture that the sun sees, for the shadows, and what is done to a picture once all of
//! it is painted. Nothing of this is on the graphics card while its extras are off.

use crate::gl::{Piece, Program};
use look::{Camera, Casting, Extras, LAMP_REACHES, LAMPS, Lit};
use town::Kind;
use wasm_bindgen::JsValue;
use web_sys::{
    WebGl2RenderingContext as Gl, WebGlFramebuffer, WebGlRenderbuffer, WebGlTexture,
    WebGlVertexArrayObject,
};

/// How far to each side of its middle the picture of the sun goes, in metres.
const REACH: f32 = 70.0;
/// How far its middle is before the eye: what is behind one needs no shadows.
const AHEAD: f32 = 45.0;
/// From how far outside of it something can still throw a shadow into it, toward a low sun.
const LONG: f32 = 40.0;
/// How far toward the sun and away from it the picture has things in it.
const DEEP: f32 = 250.0;
/// How many dots wide it is.
const DOTS: i32 = 2048;
/// How many lines the small picture of the glow has, so that a finer picture glows as far.
const GLOW_LINES: i32 = 100;

/// Where the textures of the extras are bound. The ground has 0, and the skins 1.
pub const SHADOWS_AT: u32 = 2;
const PICTURE_AT: u32 = 3;
const DEPTHS_AT: u32 = 4;
const CORNERS_AT: u32 = 5;

/// The uniforms of `extras.glsl`.
pub const UNIFORMS: [&str; 5] = ["shadows", "casting", "lights", "lamp_colour", "seconds"];

/// A shader with what these extras add to it, after the line with its version. Without any it is as it was.
pub fn shader(parts: &[&str], extras: &Extras, more: &[&str]) -> String {
    const VERSION: &str = "#version 300 es\n";
    let text = parts.concat().replace(VERSION, "");
    let wet = [Kind::Water, Kind::HotWater, Kind::Shallows, Kind::Spring];
    let wet = wet.map(|k| format!("(k) == {}", k as u8)).join(" || ");
    let some = *extras != Extras::default();
    let values = format!(
        "#define SHADOWS_REACH {REACH:?}\n#define SHADOWS_DEEP {DEEP:?}\n\
         #define LAMP_REACHES {LAMP_REACHES:?}\n#define WET(k) ({wet})\n"
    );
    let lamps = format!("#define LAMPS {LAMPS}\n");
    let named = [
        (some, "#define EXTRAS\n"),
        (some || !more.is_empty(), &values),
        (extras.shadows, "#define SHADOWS\n"),
        (extras.water, "#define WATER\n"),
        (extras.lamps, &lamps),
        (extras.corners, "#define CORNERS\n"),
        (extras.glow, "#define GLOW\n"),
        (extras.afterwards(), "#define AFTER\n"),
    ];
    let named = named.iter().filter(|n| n.0).map(|n| n.1);
    let more = more.iter().map(|m| format!("#define {m}\n"));
    let named: String = named.map(String::from).chain(more).collect();
    [VERSION, &named, &text].concat()
}

/// What the shaders need to know of a moment, for everything in the street.
#[derive(Default)]
pub struct Around {
    pub casting: Option<(Casting, [f32; 2])>,
    pub lamps: Vec<Lit>,
    pub seconds: f32,
}

impl Around {
    /// Tells a program. In a room there are neither shadows nor lamps of the street.
    pub fn tell(&self, gl: &Gl, program: &Program, street: bool) {
        if let Some(at) = program.at.get("casting") {
            let all = self.casting.as_ref().filter(|_| street);
            let all = all.map_or([0.0; 12], |(c, middle)| {
                let [r, u, t] = [c.right, c.up, c.toward];
                let [x, y] = *middle;
                [
                    r[0], r[1], r[2], x, u[0], u[1], u[2], y, t[0], t[1], t[2], c.strength,
                ]
            });
            gl.uniform4fv_with_f32_array(Some(at), &all);
        }
        if let Some(at) = program.at.get("lights") {
            let mut all = [0.0; LAMPS * 4];
            if street {
                let lamps = self.lamps.iter().flatten();
                all.iter_mut().zip(lamps).for_each(|(a, l)| *a = *l);
            }
            gl.uniform4fv_with_f32_array(Some(at), &all);
        }
        gl.uniform1f(program.at.get("seconds"), self.seconds);
    }
}

/// The picture that the sun sees.
pub struct Shadows {
    gl: Gl,
    frame: WebGlFramebuffer,
    depths: WebGlTexture,
    program: Program,
}

impl Shadows {
    pub fn new(gl: &Gl, vertex: &str, fragment: &str) -> Result<Shadows, JsValue> {
        let program = Program::new(gl, vertex, fragment, &["eye", "casting", "textures"])?;
        gl.use_program(Some(&program.program));
        gl.uniform1i(program.at.get("textures"), 1);
        let depths = texture(gl, SHADOWS_AT, Gl::DEPTH_COMPONENT24, [DOTS; 2], Gl::LINEAR)?;
        let compares = Gl::COMPARE_REF_TO_TEXTURE as i32;
        gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_COMPARE_MODE, compares);
        gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_COMPARE_FUNC, Gl::LEQUAL as i32);
        let frame = frame(gl, None, Some(&depths))?;
        Ok(Shadows {
            gl: gl.clone(),
            frame,
            depths,
            program,
        })
    }

    /// Which spot of the town the middle of the picture is over, and how near to it something can throw a shadow.
    pub fn around(camera: &Camera) -> ([f32; 2], f32) {
        let (ahead, _) = camera.ways();
        let at = [
            camera.eye[0] + ahead[0] * AHEAD,
            camera.eye[2] + ahead[1] * AHEAD,
        ];
        (at, REACH * 1.2 + LONG)
    }

    /// The middle of the picture from the eye, to the right and up of whoever looks from the sun. It moves in whole dots, or
    /// the edges of the shadows would swim as one walks.
    pub fn middle(camera: &Camera, casting: &Casting) -> [f32; 2] {
        const WIDE: f32 = 2.0 * REACH / DOTS as f32;
        let (ahead, _) = camera.ways();
        let middle = [ahead[0] * AHEAD, -camera.eye[1], ahead[1] * AHEAD];
        let along = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        [casting.right, casting.up].map(|way| {
            let eye = along(camera.eye, way);
            ((along(middle, way) + eye) / WIDE).round() * WIDE - eye
        })
    }

    /// From here on, [`Shadows::eye`] and [`Piece::draw`] paint into the picture of the sun.
    pub fn begin(&self, around: &Around) {
        let gl = &self.gl;
        gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&self.frame));
        gl.viewport(0, 0, DOTS, DOTS);
        gl.clear_depth(1.0);
        gl.enable(Gl::DEPTH_TEST);
        gl.depth_func(Gl::LESS);
        gl.clear(Gl::DEPTH_BUFFER_BIT);
        gl.enable(Gl::POLYGON_OFFSET_FILL);
        gl.polygon_offset(1.5, 2.0);
        gl.use_program(Some(&self.program.program));
        around.tell(gl, &self.program, true);
    }

    /// Where the eye is, in the metres of what is painted next.
    pub fn eye(&self, [x, y, z]: [f32; 3]) {
        self.gl.uniform3f(self.program.at.get("eye"), x, y, z);
    }

    pub fn end(&self) {
        self.gl.disable(Gl::POLYGON_OFFSET_FILL);
        self.gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
        self.gl.active_texture(Gl::TEXTURE0 + SHADOWS_AT);
        self.gl.bind_texture(Gl::TEXTURE_2D, Some(&self.depths));
    }
}

impl Drop for Shadows {
    fn drop(&mut self) {
        self.gl.delete_framebuffer(Some(&self.frame));
        self.gl.delete_texture(Some(&self.depths));
        self.program.delete(&self.gl);
    }
}

/// A picture that isn't on the page, and the texture that it is painted on.
struct Canvas {
    frame: WebGlFramebuffer,
    picture: WebGlTexture,
}

impl Canvas {
    fn new(gl: &Gl, size: [i32; 2], how: u32) -> Result<Canvas, JsValue> {
        let picture = texture(gl, PICTURE_AT, Gl::RGBA8, size, how)?;
        let frame = frame(gl, Some(&picture), None)?;
        Ok(Canvas { frame, picture })
    }

    fn delete(&self, gl: &Gl) {
        gl.delete_framebuffer(Some(&self.frame));
        gl.delete_texture(Some(&self.picture));
    }
}

/// Everything that is as large as the picture.
struct Sheets {
    size: [i32; 2],
    /// What the town is painted on, with the smooth edges that the page's own picture has.
    smooth: WebGlFramebuffer,
    colours: WebGlRenderbuffer,
    deep: WebGlRenderbuffer,
    /// The same with one colour for each dot.
    plain: Canvas,
    depths: WebGlTexture,
    corners: Option<Canvas>,
    glow: Option<[Canvas; 2]>,
    small: [i32; 2],
}

/// What happens to a picture once all of it is painted.
pub struct After {
    gl: Gl,
    extras: Extras,
    samples: i32,
    corners: Program,
    blur: Program,
    finish: Program,
    sheets: Option<Sheets>,
}

impl After {
    pub fn new(gl: &Gl, extras: Extras, samples: i32) -> Result<After, JsValue> {
        let whole = include_str!("shaders/ground.vert");
        let program = |text: &str, names: &[&'static str]| {
            let program = Program::new(gl, whole, &shader(&[text], &extras, &[]), names)?;
            gl.use_program(Some(&program.program));
            for (name, at) in [
                ("picture", PICTURE_AT),
                ("depths", DEPTHS_AT),
                ("corners", CORNERS_AT),
                ("glow", CORNERS_AT + 1),
            ] {
                gl.uniform1i(program.at.get(name), at as i32);
            }
            Ok::<Program, JsValue>(program)
        };
        Ok(After {
            corners: program(include_str!("shaders/corners.frag"), &["view", "depths"])?,
            blur: program(
                include_str!("shaders/blur.frag"),
                &["picture", "way", "small"],
            )?,
            finish: program(
                include_str!("shaders/finish.frag"),
                &["picture", "view", "depths", "corners", "glow"],
            )?,
            gl: gl.clone(),
            extras,
            samples,
            sheets: None,
        })
    }

    /// From here on everything is painted beside the page.
    pub fn begin(&mut self, size: [i32; 2]) -> Result<(), JsValue> {
        if self.sheets.as_ref().is_none_or(|s| s.size != size) {
            self.forget();
            self.sheets = Some(self.lay(size)?);
        }
        if let Some(s) = &self.sheets {
            self.gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&s.smooth));
        }
        Ok(())
    }

    fn lay(&self, size: [i32; 2]) -> Result<Sheets, JsValue> {
        let gl = &self.gl;
        let sheet = |kind: u32, at: u32| {
            let sheet = gl.create_renderbuffer().ok_or("no renderbuffer")?;
            gl.bind_renderbuffer(Gl::RENDERBUFFER, Some(&sheet));
            let [w, h] = size;
            gl.renderbuffer_storage_multisample(Gl::RENDERBUFFER, self.samples, kind, w, h);
            gl.framebuffer_renderbuffer(Gl::FRAMEBUFFER, at, Gl::RENDERBUFFER, Some(&sheet));
            Ok::<WebGlRenderbuffer, JsValue>(sheet)
        };
        let smooth = gl.create_framebuffer().ok_or("no framebuffer")?;
        gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&smooth));
        let colours = sheet(Gl::RGBA8, Gl::COLOR_ATTACHMENT0)?;
        let deep = sheet(Gl::DEPTH_COMPONENT24, Gl::DEPTH_ATTACHMENT)?;
        whole(gl)?;
        let picture = texture(gl, PICTURE_AT, Gl::RGBA8, size, Gl::LINEAR)?;
        let depths = texture(gl, DEPTHS_AT, Gl::DEPTH_COMPONENT24, size, Gl::NEAREST)?;
        let plain = Canvas {
            frame: frame(gl, Some(&picture), Some(&depths))?,
            picture,
        };
        let lines = GLOW_LINES.min(size[1]);
        let small = [(size[0] * lines / size[1]).max(1), lines];
        let small_one = || Canvas::new(gl, small, Gl::LINEAR);
        Ok(Sheets {
            size,
            smooth,
            colours,
            deep,
            plain,
            depths,
            corners: (self.extras.corners)
                .then(|| Canvas::new(gl, size, Gl::NEAREST))
                .transpose()?,
            glow: if self.extras.glow {
                Some([small_one()?, small_one()?])
            } else {
                None
            },
            small,
        })
    }

    /// Puts the picture on the page, with what it gets.
    pub fn finish(&self, camera: &Camera, nothing: &WebGlVertexArrayObject) {
        let (gl, Some(s)) = (&self.gl, &self.sheets) else {
            return;
        };
        let [w, h] = s.size;
        gl.bind_framebuffer(Gl::READ_FRAMEBUFFER, Some(&s.smooth));
        gl.bind_framebuffer(Gl::DRAW_FRAMEBUFFER, Some(&s.plain.frame));
        let both = Gl::COLOR_BUFFER_BIT | Gl::DEPTH_BUFFER_BIT;
        gl.blit_framebuffer(0, 0, w, h, 0, 0, w, h, both, Gl::NEAREST);
        gl.disable(Gl::DEPTH_TEST);
        gl.bind_vertex_array(Some(nothing));
        let take = |at: u32, picture: &WebGlTexture| {
            gl.active_texture(Gl::TEXTURE0 + at);
            gl.bind_texture(Gl::TEXTURE_2D, Some(picture));
        };
        let onto = |frame: Option<&WebGlFramebuffer>, [w, h]: [i32; 2]| {
            gl.bind_framebuffer(Gl::FRAMEBUFFER, frame);
            gl.viewport(0, 0, w, h);
            gl.draw_arrays(Gl::TRIANGLES, 0, 3);
        };
        let view = |program: &Program| {
            gl.use_program(Some(&program.program));
            let at = program.at.get("view");
            gl.uniform4f(at, Camera::HALF, camera.shape, camera.pitch, camera.far);
        };
        // Nothing may be bound that is painted on.
        gl.active_texture(Gl::TEXTURE0 + CORNERS_AT);
        gl.bind_texture(Gl::TEXTURE_2D, None);
        gl.active_texture(Gl::TEXTURE0 + CORNERS_AT + 1);
        gl.bind_texture(Gl::TEXTURE_2D, None);
        take(DEPTHS_AT, &s.depths);
        if let Some(corners) = &s.corners {
            view(&self.corners);
            onto(Some(&corners.frame), s.size);
        }
        if let Some([a, b]) = &s.glow {
            let [w, h] = s.small.map(|v| v as f32);
            gl.use_program(Some(&self.blur.program));
            let way = self.blur.at.get("way");
            gl.uniform2f(self.blur.at.get("small"), w, h);
            gl.uniform2f(way, 0.0, 0.0);
            take(PICTURE_AT, &s.plain.picture);
            onto(Some(&a.frame), s.small);
            // Twice, the second time farther, so that it has a bright middle and a wide edge.
            for far in [1.0, 2.0] {
                gl.uniform2f(way, far / w, 0.0);
                take(PICTURE_AT, &a.picture);
                onto(Some(&b.frame), s.small);
                gl.uniform2f(way, 0.0, far / h);
                take(PICTURE_AT, &b.picture);
                onto(Some(&a.frame), s.small);
            }
            take(CORNERS_AT + 1, &a.picture);
        }
        if let Some(corners) = &s.corners {
            take(CORNERS_AT, &corners.picture);
        }
        take(PICTURE_AT, &s.plain.picture);
        view(&self.finish);
        onto(None, s.size);
        gl.enable(Gl::DEPTH_TEST);
    }

    fn forget(&mut self) {
        let (gl, Some(s)) = (&self.gl, self.sheets.take()) else {
            return;
        };
        gl.delete_framebuffer(Some(&s.smooth));
        gl.delete_renderbuffer(Some(&s.colours));
        gl.delete_renderbuffer(Some(&s.deep));
        gl.delete_texture(Some(&s.depths));
        for c in [Some(s.plain), s.corners].into_iter().flatten() {
            c.delete(gl);
        }
        for c in s.glow.iter().flatten() {
            c.delete(gl);
        }
    }
}

impl Drop for After {
    fn drop(&mut self) {
        self.forget();
        for program in [&self.corners, &self.blur, &self.finish] {
            program.delete(&self.gl);
        }
    }
}

/// A texture that nothing is on yet, bound at this place.
fn texture(
    gl: &Gl,
    at: u32,
    kind: u32,
    [w, h]: [i32; 2],
    how: u32,
) -> Result<WebGlTexture, JsValue> {
    let t = gl.create_texture().ok_or("no texture")?;
    gl.active_texture(Gl::TEXTURE0 + at);
    gl.bind_texture(Gl::TEXTURE_2D, Some(&t));
    gl.tex_storage_2d(Gl::TEXTURE_2D, 1, kind, w, h);
    for (what, how) in [
        (Gl::TEXTURE_MIN_FILTER, how),
        (Gl::TEXTURE_MAG_FILTER, how),
        (Gl::TEXTURE_WRAP_S, Gl::CLAMP_TO_EDGE),
        (Gl::TEXTURE_WRAP_T, Gl::CLAMP_TO_EDGE),
    ] {
        gl.tex_parameteri(Gl::TEXTURE_2D, what, how as i32);
    }
    Ok(t)
}

/// What paints onto these textures.
fn frame(
    gl: &Gl,
    colours: Option<&WebGlTexture>,
    depths: Option<&WebGlTexture>,
) -> Result<WebGlFramebuffer, JsValue> {
    let f = gl.create_framebuffer().ok_or("no framebuffer")?;
    gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&f));
    for (at, t) in [
        (Gl::COLOR_ATTACHMENT0, colours),
        (Gl::DEPTH_ATTACHMENT, depths),
    ] {
        if t.is_some() {
            gl.framebuffer_texture_2d(Gl::FRAMEBUFFER, at, Gl::TEXTURE_2D, t, 0);
        }
    }
    whole(gl)?;
    Ok(f)
}

/// Can the card paint on what is bound?
fn whole(gl: &Gl) -> Result<(), JsValue> {
    match gl.check_framebuffer_status(Gl::FRAMEBUFFER) {
        Gl::FRAMEBUFFER_COMPLETE => Ok(()),
        why => Err(format!("the card can't paint beside the page: {why}").into()),
    }
}

/// Paints pieces into the picture of the sun, and counts them.
pub fn cast<'a>(gl: &Gl, pieces: impl Iterator<Item = &'a Piece>) -> (usize, usize) {
    let mut all = (0, 0);
    for p in pieces.filter(|p| p.count > 0) {
        p.draw(gl);
        all = (all.0 + p.count as usize / 3, all.1 + 1);
    }
    all
}
