//! The software painter: a z-buffer, hard texels near by and their mean far away, and haze in the distance.
//!
//! It paints what the WebGL painter paints, so a picture made in CI is the picture a visitor sees. The two share all they
//! can through `look`. What they can't share is small and marked: the ground's pattern, the sky and the haze are here in
//! Rust and in `web/src/shaders/` in GLSL. Change both.

use look::{
    Camera, Cover, Dress, GLOWS, HALO, LINES, Light, Lights, Mesh, Moving, RAINLIT, Scene, Spread,
    Square, TEXELS, Vertex, chance, cobble, colour_of, palette, sizes, textures,
};
use std::collections::HashMap;
use town::{Kind, V2};

/// Paints scenes into a picture of its own.
pub struct Soft {
    /// How many pixels wide the picture is.
    pub width: usize,
    /// The picture: four bytes a pixel, red, green, blue and 255, from the top left.
    pub picture: Vec<u8>,
    /// How many triangles the last picture had in sight.
    pub triangles: usize,
    near: Vec<f32>,
    textures: Vec<u8>,
    /// The colours of all textures, in every size from the largest.
    sizes: Vec<Vec<[f32; 3]>>,
    ground: [[[f32; 3]; 3]; Kind::ALL.len()],
    squares: HashMap<Square, Mesh>,
}

/// The most squares whose triangles are kept.
const KEPT: usize = 400;

impl Soft {
    /// A painter for a picture this wide.
    pub fn new(width: usize) -> Soft {
        Soft {
            width,
            picture: vec![255; width * LINES * 4],
            triangles: 0,
            near: vec![0.0; width * LINES],
            textures: textures(),
            sizes: colours(&textures()),
            ground: Kind::ALL.map(|k| palette::ground(k).map(palette::rgb)),
            squares: HashMap::new(),
        }
    }

    /// Paints in a season's colours from now on, with the textures that [`Dress::textures`] made.
    pub fn wear(&mut self, dress: &Dress, textures: &[u8]) {
        self.textures.copy_from_slice(textures);
        self.sizes = colours(textures);
        self.ground = Kind::ALL.map(|k| dress.ground(k).map(palette::rgb));
    }

    /// Forgets the last scene: call it before painting another one.
    pub fn forget(&mut self) {
        self.squares.clear();
    }

    /// How many squares' triangles are kept.
    pub fn kept(&self) -> usize {
        self.squares.len()
    }

    /// Paints a scene, with what moves in it.
    pub fn paint(&mut self, scene: &Scene, moving: &Moving, camera: &Camera, lights: &Lights) {
        let seen = scene.in_sight(camera);
        let behind = match seen.street {
            Some(_) => &lights.street,
            None => &lights.rooms,
        };
        self.sky_and_ground(scene, camera, behind);
        let street = seen.street.unwrap_or_default();
        if self.squares.len() + street.len() + seen.rooms.len() > KEPT {
            self.squares.clear();
        }
        let mut squares = std::mem::take(&mut self.squares);
        self.triangles = 0;
        // Each side of a door in its own light.
        for (seen, moving, light) in [
            (seen.rooms, &moving.rooms, &lights.rooms),
            (street, &moving.street, &lights.street),
        ] {
            for s in seen {
                let mesh = squares.entry(s).or_insert_with(|| scene.mesh(s));
                self.mesh(mesh, camera, light);
            }
            self.mesh(moving, camera, light);
        }
        self.squares = squares;
    }

    fn mesh(&mut self, mesh: &Mesh, camera: &Camera, light: &Light) {
        self.triangles += mesh.triangles();
        for t in mesh.corners.as_chunks::<3>().0 {
            self.triangle(t, camera, light);
        }
    }

    fn sky_and_ground(&mut self, scene: &Scene, camera: &Camera, light: &Light) {
        let (ahead, right) = camera.ways();
        let over = camera.eye[1] - scene.ground(camera);
        let half = Camera::HALF;
        for line in 0..LINES {
            let y = 1.0 - (line as f32 + 0.5) / LINES as f32 * 2.0;
            let down = -(y + camera.pitch) * half;
            let row = line * self.width;
            if down <= 0.0 {
                let up = y + camera.pitch;
                for x in 0..self.width {
                    let side =
                        ((x as f32 + 0.5) / self.width as f32 * 2.0 - 1.0) * half * camera.shape;
                    let way = [
                        ahead[0] + right[0] * side,
                        up * half,
                        ahead[1] + right[1] * side,
                    ];
                    let c = bytes(light.sky_at(up, way));
                    self.near[row + x] = 0.0;
                    self.picture[(row + x) * 4..][..3].copy_from_slice(&c);
                }
                continue;
            }
            let deep = over / down;
            let faded = fade(deep, camera.far);
            let spread = Spread::of(deep, over);
            for x in 0..self.width {
                let side = ((x as f32 + 0.5) / self.width as f32 * 2.0 - 1.0) * half * camera.shape;
                // From one's eyes to a spot, for every metre ahead.
                let way = [0, 1].map(|n| ahead[n] + right[n] * side);
                let i = row + x;
                self.near[i] = 1.0 / deep;
                let c = if faded >= 1.0 {
                    None
                } else {
                    self.floor(scene, [camera.eye[0], camera.eye[2]], way, deep, &spread)
                };
                let c = c.map_or(light.haze, |c| {
                    mix(lit(c, light.sun, 1.0), light.haze, faded)
                });
                self.picture[i * 4..][..3].copy_from_slice(&bytes(c));
            }
        }
    }

    /// The colour of the ground, or nothing where one looks past its edge. `ground.frag` in the web crate does the same:
    /// change both.
    fn floor(&self, scene: &Scene, eye: V2, way: V2, deep: f32, s: &Spread) -> Option<[f32; 3]> {
        let ground = &scene.town.ground;
        let mut sum = [0.0; 4];
        for n in 0..s.taps {
            let far = deep + s.long * ((f32::from(n) + 0.5) / f32::from(s.taps) - 0.5);
            let at = [eye[0] + way[0] * far, eye[1] + way[1] * far];
            let texel = at.map(|v| (v * 4.0).floor());
            let dice = chance(texel[0] as i32, texel[1] as i32);
            let wobble = [((dice >> 8) & 255) as f32, ((dice >> 16) & 255) as f32]
                .map(|v| (v / 255.0 - 0.5) * 1.2 * ground.cell);
            let kind = ground.at(texel[0] / 4.0 + wobble[0], texel[1] / 4.0 + wobble[1]);
            if kind == Kind::Air {
                continue;
            }
            let (tone, shares) = if kind == Kind::Cobble {
                let [x, z] = at.map(|v| (v * 8.0).floor() as i32);
                (cobble(x, z), Spread::COBBLES)
            } else {
                let blade = chance((at[0] * 2.0).floor() as i32, texel[1] as i32) & 255;
                let tone = if blade < 22 {
                    1
                } else {
                    2 * usize::from(blade > 236)
                };
                (tone, Spread::BLADES)
            };
            let tones = &self.ground[kind as usize];
            for k in 0..3 {
                let even: f32 = (0..3).map(|t| tones[t][k] * shares[t]).sum();
                sum[k] += tones[tone][k] + (even - tones[tone][k]) * s.even;
            }
            sum[3] += 1.0;
        }
        (sum[3] > 0.0).then(|| [0, 1, 2].map(|k| sum[k] / sum[3]))
    }

    /// The colour of a texture, as the mean of what a pixel covers. `things.frag` in the web crate does the same: change
    /// both.
    fn mean(&self, layer: usize, uv: V2, cover: &Cover) -> [f32; 3] {
        let mut sum = [0.0; 3];
        let taps = cover.taps as f32;
        for n in 0..cover.taps {
            let t = (n as f32 + 0.5) / taps - 0.5;
            let at = [0, 1].map(|i| uv[i] * TEXELS as f32 + cover.along[i] * t);
            let size = cover.size.floor();
            let (one, other) = (size as usize, cover.size - size);
            let mut c = self.smooth(one, layer, at, cover.size > 0.0);
            if other > 0.0 {
                c = mix(c, self.smooth(one + 1, layer, at, true), other);
            }
            for k in 0..3 {
                sum[k] += c[k] / taps;
            }
        }
        sum
    }

    /// The colour of a texture in one of its sizes, there or between the four texels around it.
    fn smooth(&self, size: usize, layer: usize, at: V2, between: bool) -> [f32; 3] {
        let wide = TEXELS >> size;
        let texels = &self.sizes[size][layer * wide * wide..][..wide * wide];
        let last = wide - 1;
        let one = |x: i32, y: i32| texels[(y as usize & last) * wide + (x as usize & last)];
        let p = at.map(|v| v / (1 << size) as f32);
        if !between {
            return one(p[0].floor() as i32, p[1].floor() as i32);
        }
        let p = p.map(|v| v - 0.5);
        let low = p.map(f32::floor);
        let (x, y) = (low[0] as i32, low[1] as i32);
        let line = |y: i32| mix(one(x, y), one(x + 1, y), p[0] - low[0]);
        mix(line(y), line(y + 1), p[1] - low[1])
    }

    fn triangle(&mut self, corners: &[Vertex; 3], camera: &Camera, light: &Light) {
        let (ahead, right) = camera.ways();
        let eye = |v: &Vertex| {
            let d = [
                v.at[0] + v.side * right[0] - camera.eye[0],
                v.at[2] + v.side * right[1] - camera.eye[2],
            ];
            [
                d[0] * right[0] + d[1] * right[1],
                v.at[1] - camera.eye[1],
                d[0] * ahead[0] + d[1] * ahead[1],
                v.uv[0],
                v.uv[1],
            ]
        };
        let p = [eye(&corners[0]), eye(&corners[1]), eye(&corners[2])];
        if p.iter().all(|v| v[2] < Camera::NEAR) || p.iter().all(|v| v[2] > camera.far) {
            return;
        }
        // Cut off what is behind the eye. A triangle cut once has four corners at most.
        let (mut cut, mut n) = ([[0.0f32; 5]; 4], 0);
        for i in 0..3 {
            let (a, b) = (p[i], p[(i + 1) % 3]);
            if a[2] >= Camera::NEAR {
                cut[n] = a;
                n += 1;
            }
            if (a[2] >= Camera::NEAR) != (b[2] >= Camera::NEAR) {
                let t = (Camera::NEAR - a[2]) / (b[2] - a[2]);
                for k in 0..5 {
                    cut[n][k] = a[k] + (b[k] - a[k]) * t;
                }
                n += 1;
            }
        }
        let (w, h) = (self.width as f32 / 2.0, LINES as f32 / 2.0);
        let half = Camera::HALF;
        for q in &mut cut[..n] {
            let near = 1.0 / q[2];
            *q = [
                w + q[0] * near / (half * camera.shape) * w,
                h - (q[1] * near / half - camera.pitch) * h,
                near,
                q[3] * near,
                q[4] * near,
            ];
        }
        for i in 1..n.saturating_sub(1) {
            self.flat([cut[0], cut[i], cut[i + 1]], &corners[0], camera, light);
        }
    }

    fn flat(&mut self, [a, b, c]: [[f32; 5]; 3], v: &Vertex, camera: &Camera, light: &Light) {
        let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        if area.abs() < 1e-6 {
            return;
        }
        let k = 1.0 / area;
        let span = |i: usize, most: usize| {
            let low = a[i].min(b[i]).min(c[i]).max(0.0) as usize;
            let high = a[i].max(b[i]).max(c[i]).min(most as f32 - 1.0);
            (low, high)
        };
        let ((x0, x1), (y0, y1)) = (span(0, self.width), span(1, LINES));
        if x1 < 0.0 || y1 < 0.0 {
            return;
        }
        let page = TEXELS * TEXELS * 4;
        let texture = usize::from(v.layer) * page;
        // How fast what is on the corners changes from one pixel to the next, to the right and down.
        let slope = |i: usize| {
            let (u, t) = (b[i] - a[i], c[i] - a[i]);
            [
                (u * (c[1] - a[1]) - t * (b[1] - a[1])) * k,
                (t * (b[0] - a[0]) - u * (c[0] - a[0])) * k,
            ]
        };
        let (slope_near, slope_u, slope_v) = (slope(2), slope(3), slope(4));
        let own = colour_of(v.paint);
        for y in y0..=y1 as usize {
            for x in x0..=x1 as usize {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let u = ((px - a[0]) * (c[1] - a[1]) - (py - a[1]) * (c[0] - a[0])) * k;
                let t = ((b[0] - a[0]) * (py - a[1]) - (b[1] - a[1]) * (px - a[0])) * k;
                let s = 1.0 - u - t;
                if u < 0.0 || t < 0.0 || s < 0.0 {
                    continue;
                }
                let at = |i: usize| a[i] * s + b[i] * u + c[i] * t;
                let near = at(2);
                let i = y * self.width + x;
                if near <= self.near[i] {
                    continue;
                }
                let deep = 1.0 / near;
                let texel = |v: f32| {
                    ((v * TEXELS as f32 - 0.001).floor() as i32).rem_euclid(TEXELS as i32) as usize
                };
                let j = texture + (texel(at(4) * deep) * TEXELS + texel(at(3) * deep)) * 4;
                let paint = &self.textures[j..j + 4];
                if paint[3] == 0 || paint[3] == HALO && light.lamps == 0.0 {
                    continue;
                }
                self.near[i] = near;
                let how = paint[3];
                let mut c = [0, 1, 2].map(|n| f32::from(paint[n]) / 255.0);
                let uv = [at(3) * deep, at(4) * deep];
                let step = |n: usize| {
                    [
                        (slope_u[n] - uv[0] * slope_near[n]) * deep * TEXELS as f32,
                        (slope_v[n] - uv[1] * slope_near[n]) * deep * TEXELS as f32,
                    ]
                };
                // What shines in its own colour keeps it.
                if !(matches!(how, GLOWS | HALO) && light.lamps > 0.0)
                    && let Some(cover) = Cover::of(step(0), step(1))
                {
                    c = mix(c, self.mean(usize::from(v.layer), uv, &cover), cover.much);
                }
                let c = [0, 1, 2].map(|n| c[n] * own[n]);
                let mut lit = lit(c, light.sun, v.shade);
                let mut faded = fade(deep, camera.far);
                let shines = match how {
                    255 => None,
                    GLOWS | HALO => (light.lamps > 0.0).then_some(c),
                    RAINLIT => (light.wet > 0.0).then(|| mix(c, [1.0; 3], 0.25)),
                    _ => (light.lamps > 0.0).then_some(palette::rgb(palette::LAMPLIGHT)),
                };
                if let Some(own) = shines {
                    // A lit window shines through the haze.
                    lit = own;
                    faded *= faded;
                }
                let c = bytes(mix(lit, light.haze, faded));
                self.picture[i * 4..][..3].copy_from_slice(&c);
            }
        }
    }
}

/// The colours of all textures, in every size.
fn colours(textures: &[u8]) -> Vec<Vec<[f32; 3]>> {
    let colour = |t: &[u8; 4]| [t[0], t[1], t[2]].map(|v| f32::from(v) / 255.0);
    let all = sizes(textures);
    all.iter()
        .map(|s| s.as_chunks::<4>().0.iter().map(colour).collect())
        .collect()
}

/// How much of the haze lies over something this far away.
fn fade(deep: f32, far: f32) -> f32 {
    (deep / far).powi(2).min(1.0)
}

fn lit(c: [f32; 3], sun: [f32; 3], shade: f32) -> [f32; 3] {
    [0, 1, 2].map(|i| c[i] * sun[i] * shade)
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}

fn bytes(c: [f32; 3]) -> [u8; 3] {
    c.map(|v| (v * 255.0 + 0.5) as u8)
}
