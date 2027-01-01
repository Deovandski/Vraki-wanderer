//! The software painter: a z-buffer, hard texels near by and their mean far away, and haze in the distance.
//!
//! It paints what the WebGL painter paints, so a picture made in CI is the picture a visitor sees. The two share all they
//! can through `look`. What they can't share is small and marked: the ground's pattern, the sky and the haze are here in
//! Rust and in `web/src/shaders/` in GLSL. Change both.

use land::{KINDS, PIECE, Piece};
use look::{
    Beyond, Camera, Corner, Cover, Dress, GLOWS, HALO, Key, Light, Lights, Mesh, Moving, Patch,
    Quality, RAINLIT, Scene, Spread, Square, TEXELS, Vertex, chance, cobble, colour_of, growth,
    palette, relief, sizes, textures,
};
use std::collections::HashMap;
use town::{Ground, Kind, V2};

/// Paints scenes into a picture of its own.
pub struct Soft {
    /// How many pixels wide the picture is.
    pub width: usize,
    quality: Quality,
    /// The picture: four bytes a pixel, red, green, blue and 255, from the top left.
    pub picture: Vec<u8>,
    /// How many triangles the last picture had in sight.
    pub triangles: usize,
    near: Vec<f32>,
    textures: Vec<u8>,
    /// The colours of all textures, in every size from the largest.
    sizes: Vec<Vec<[f32; 3]>>,
    tones: [[[f32; 3]; 3]; Kind::ALL.len()],
    /// Those of the town that one is at, and those of the other one.
    squares: [HashMap<Square, Mesh>; 2],
    /// The ground of the land, by its steps, and its trees.
    land: HashMap<(Key, u8), Vec<Corner>>,
    trees: HashMap<Key, Mesh>,
}

/// The most squares whose triangles are kept, and the most pieces of land.
const KEPT: usize = 400;
const KEPT_LAND: usize = 200;

/// Where a town's own ground is painted.
#[derive(Clone, Copy, PartialEq)]
enum Plane {
    /// Everywhere, up to the haze: past its edge, the edge goes on.
    Endless,
    /// Up to its edge, and nothing beyond.
    Own,
    /// The same, over what is in the picture already.
    Other,
}

/// How fast what is on the corners of a triangle changes from one pixel to the next, to the right and down: how near it
/// is, and its two other numbers times that.
struct Slope([V2; 3]);

impl Slope {
    /// By how much the two numbers change where they are these, one pixel to the right (0) or down (1).
    fn step(&self, n: usize, at: V2, deep: f32) -> V2 {
        let [near, one, other] = &self.0;
        [
            (one[n] - at[0] * near[n]) * deep,
            (other[n] - at[1] * near[n]) * deep,
        ]
    }
}

impl Soft {
    /// A painter for a picture this wide and as many lines high as usual.
    pub fn new(width: usize) -> Soft {
        Soft::of(width, Quality::USUAL)
    }

    /// A painter for a picture this wide and as fine as that. How far one sees the models is the [`Scene`]'s.
    pub fn of(width: usize, quality: Quality) -> Soft {
        let lines = quality.lines;
        Soft {
            width,
            quality,
            picture: vec![255; width * lines * 4],
            triangles: 0,
            near: vec![0.0; width * lines],
            textures: textures(),
            sizes: colours(&textures()),
            tones: Kind::ALL.map(|k| palette::ground(k).map(palette::rgb)),
            squares: Default::default(),
            land: HashMap::new(),
            trees: HashMap::new(),
        }
    }

    /// Paints in a season's colours from now on, with the textures that [`Dress::textures`] made.
    pub fn wear(&mut self, dress: &Dress, textures: &[u8]) {
        self.textures.copy_from_slice(textures);
        self.sizes = colours(textures);
        self.tones = Kind::ALL.map(|k| dress.ground(k).map(palette::rgb));
    }

    /// Forgets the last scene: call it before painting another one.
    pub fn forget(&mut self) {
        self.squares = Default::default();
        self.land.clear();
        self.trees.clear();
    }

    /// The other town is the one that one is at now, and the other way round.
    pub fn cross(&mut self) {
        self.squares.swap(0, 1);
    }

    /// Forgets the other town.
    pub fn forget_other(&mut self) {
        self.squares[1].clear();
    }

    /// How many squares' triangles are kept.
    pub fn kept(&self) -> usize {
        self.squares.iter().map(HashMap::len).sum::<usize>() + self.land.len() + self.trees.len()
    }

    /// Paints a scene, with what moves in it and what lies beyond it.
    pub fn paint(
        &mut self,
        scene: &Scene,
        moving: &Moving,
        camera: &Camera,
        lights: &Lights,
        beyond: &Beyond,
    ) {
        let seen = scene.in_sight(camera);
        let behind = match seen.street {
            Some(_) => &lights.street,
            None => &lights.rooms,
        };
        let beyond = match seen.street {
            Some(_) => *beyond,
            None => Beyond::default(),
        };
        let plane = match beyond.land {
            Some(_) => Plane::Own,
            None => Plane::Endless,
        };
        self.sky_and_ground(scene, camera, behind, plane);
        self.triangles = 0;
        if let Some((other, at)) = beyond.other {
            let camera = camera.from(at);
            self.sky_and_ground(other, &camera, &lights.street, Plane::Other);
            let street = other.in_sight(&camera).street.unwrap_or_default();
            self.hills(other, &camera, &lights.street);
            self.squares(1, other, street, &camera, &lights.street);
        }
        if let Some(land) = beyond.land {
            let mut own = vec![scene.town.ground.oblong([0.0; 2])];
            own.extend(
                beyond
                    .other
                    .map(|(o, at)| o.town.ground.oblong([at[0], at[2]])),
            );
            for patch in land.in_sight(camera) {
                if let Some(piece) = land.around.piece(patch.key) {
                    self.patch(piece, &patch, &own, camera, &lights.street);
                }
            }
        }
        if seen.street.is_some() {
            self.hills(scene, camera, &lights.street);
        }
        let street = seen.street.unwrap_or_default();
        // Each side of a door in its own light.
        for (seen, moving, light) in [
            (seen.rooms, &moving.rooms, &lights.rooms),
            (street, &moving.street, &lights.street),
        ] {
            self.squares(0, scene, seen, camera, light);
            self.mesh(moving, camera, light);
        }
    }

    /// Something in a square of the first town isn't as it was.
    pub fn unmake(&mut self, square: Square) {
        self.squares[0].remove(&square);
    }

    /// Paints squares of one of the two towns.
    fn squares(
        &mut self,
        town: usize,
        scene: &Scene,
        seen: Vec<Square>,
        camera: &Camera,
        light: &Light,
    ) {
        let mut squares = std::mem::take(&mut self.squares[town]);
        if squares.len() + seen.len() > KEPT {
            squares.clear();
        }
        for s in seen {
            let mesh = squares.entry(s).or_insert_with(|| scene.mesh(s));
            self.mesh(mesh, camera, light);
        }
        self.squares[town] = squares;
    }

    /// Paints a piece of land with its trees, but for where the towns have their own ground.
    fn patch(
        &mut self,
        piece: &Piece,
        patch: &Patch,
        own: &[[f32; 4]],
        camera: &Camera,
        light: &Light,
    ) {
        if self.land.len() > KEPT_LAND || self.trees.len() > KEPT_LAND {
            self.land.clear();
            self.trees.clear();
        }
        let camera = camera.from(patch.at);
        let own: Vec<[f32; 4]> = (own.iter())
            .map(|[x0, z0, x1, z1]| {
                let [x, _, z] = patch.at;
                [x0 - x, z0 - z, x1 - x, z1 - z]
            })
            .filter(|[x0, z0, x1, z1]| {
                let long = PIECE as f32;
                *x0 < long && *z0 < long && *x1 > 0.0 && *z1 > 0.0
            })
            .collect();
        let mut land = std::mem::take(&mut self.land);
        let corners =
            (land.entry((patch.key, patch.step))).or_insert_with(|| relief(piece, patch.step));
        self.triangles += corners.len() / 3;
        let cell = (PIECE / KINDS as f64) as f32;
        let kind = |x: f32, z: f32| piece.kind(x.into(), z.into());
        let hidden = |[x, z]: V2| {
            let mut own = own.iter();
            own.any(|o| x > o[0] && z > o[1] && x < o[2] && z < o[3])
        };
        self.relief(corners, &camera, light, cell, kind, hidden);
        self.land = land;
        let mut trees = std::mem::take(&mut self.trees);
        let mesh = trees.entry(patch.key).or_insert_with(|| growth(piece));
        self.mesh(mesh, &camera, light);
        self.trees = trees;
    }

    /// Paints the ground of a town's hills, over its level ground.
    fn hills(&mut self, scene: &Scene, camera: &Camera, light: &Light) {
        let corners = scene.hills();
        self.triangles += corners.len() / 3;
        let ground = &scene.town.ground;
        let kind = |x: f32, z: f32| ground.at(x, z);
        self.relief(corners, camera, light, ground.cell, kind, |_| false);
    }

    /// Paints ground that isn't level: what kind it is at every spot of it, in cells this wide, and where it isn't painted.
    fn relief(
        &mut self,
        corners: &[Corner],
        camera: &Camera,
        light: &Light,
        cell: f32,
        kind: impl Fn(f32, f32) -> Kind,
        hidden: impl Fn(V2) -> bool,
    ) {
        let (ahead, right) = camera.ways();
        for t in corners.as_chunks::<3>().0 {
            let p = t.map(|[x, y, z, _]| {
                let d = [x - camera.eye[0], z - camera.eye[2]];
                [
                    d[0] * right[0] + d[1] * right[1],
                    y - camera.eye[1],
                    d[0] * ahead[0] + d[1] * ahead[1],
                    x,
                    z,
                ]
            });
            let shade = t[0][3];
            self.cut(p, camera, |soft, corners| {
                soft.each_pixel(corners, |soft, i, near, [x, z], slope| {
                    if hidden([x, z]) {
                        return;
                    }
                    let deep = 1.0 / near;
                    // As in `land.frag`: the longer way of the two that the pixel covers.
                    let [right, below] = [0, 1].map(|n| slope.step(n, [x, z], deep));
                    let [a, b] = [right, below].map(|v| v[0].hypot(v[1]));
                    let along = if a > b { right } else { below };
                    let spread = Spread::over(a.max(b), a.min(b), &soft.quality);
                    let c = soft.ground([x, z], along, &spread, cell, &kind);
                    let c = c.map_or(light.haze, |c| {
                        mix(lit(c, light.sun, shade), light.haze, fade(deep, camera.far))
                    });
                    soft.near[i] = near;
                    soft.picture[i * 4..][..3].copy_from_slice(&bytes(c));
                });
            });
        }
    }

    /// The colour of the ground as the mean of what a pixel covers, from half of `along` before a spot to half of it
    /// behind, or nothing where one looks past its edge. `pattern.glsl` in the web crate does the same: change both.
    fn ground(
        &self,
        at: V2,
        along: V2,
        s: &Spread,
        cell: f32,
        kind: impl Fn(f32, f32) -> Kind,
    ) -> Option<[f32; 3]> {
        let mut sum = [0.0; 4];
        for n in 0..s.taps {
            let t = (f32::from(n) + 0.5) / f32::from(s.taps) - 0.5;
            let at = [0, 1].map(|i| at[i] + along[i] * t);
            let texel = at.map(|v| (v * 4.0).floor());
            let dice = chance(texel[0] as i32, texel[1] as i32);
            let wobble = [((dice >> 8) & 255) as f32, ((dice >> 16) & 255) as f32]
                .map(|v| (v / 255.0 - 0.5) * 1.2 * cell);
            let kind = kind(texel[0] / 4.0 + wobble[0], texel[1] / 4.0 + wobble[1]);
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
            let tones = &self.tones[kind as usize];
            for k in 0..3 {
                let even: f32 = (0..3).map(|t| tones[t][k] * shares[t]).sum();
                sum[k] += tones[tone][k] + (even - tones[tone][k]) * s.even;
            }
            sum[3] += 1.0;
        }
        (sum[3] > 0.0).then(|| [0, 1, 2].map(|k| sum[k] / sum[3]))
    }

    fn mesh(&mut self, mesh: &Mesh, camera: &Camera, light: &Light) {
        self.triangles += mesh.triangles();
        for t in mesh.corners.as_chunks::<3>().0 {
            self.triangle(t, camera, light);
        }
    }

    fn sky_and_ground(&mut self, scene: &Scene, camera: &Camera, light: &Light, plane: Plane) {
        let (ahead, right) = camera.ways();
        let ground: &Ground = &scene.town.ground;
        let [x0, z0, x1, z1] = ground.oblong([0.0; 2]);
        let over = camera.eye[1] - scene.ground(camera);
        let half = Camera::HALF;
        for line in 0..self.quality.lines {
            let y = 1.0 - (line as f32 + 0.5) / self.quality.lines as f32 * 2.0;
            let down = -(y + camera.pitch) * half;
            let row = line * self.width;
            if down <= 0.0 || over <= 0.0 {
                if plane == Plane::Other {
                    continue;
                }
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
            let spread = Spread::of(deep, over, &self.quality);
            for x in 0..self.width {
                let side = ((x as f32 + 0.5) / self.width as f32 * 2.0 - 1.0) * half * camera.shape;
                // From one's eyes to a spot, for every metre ahead.
                let way = [0, 1].map(|n| ahead[n] + right[n] * side);
                let at = [camera.eye[0] + way[0] * deep, camera.eye[2] + way[1] * deep];
                let i = row + x;
                let within = at[0] > x0 && at[1] > z0 && at[0] < x1 && at[1] < z1;
                if plane != Plane::Endless && !within {
                    // The land comes over this.
                    if plane == Plane::Own {
                        self.near[i] = 0.0;
                        self.picture[i * 4..][..3].copy_from_slice(&bytes(light.haze));
                    }
                    continue;
                }
                if plane == Plane::Other && 1.0 / deep <= self.near[i] {
                    continue;
                }
                self.near[i] = 1.0 / deep;
                let c = if faded >= 1.0 {
                    None
                } else {
                    let along = way.map(|v| v * spread.long);
                    self.ground(at, along, &spread, ground.cell, |x, z| ground.at(x, z))
                };
                let c = c.map_or(light.haze, |c| {
                    mix(lit(c, light.sun, 1.0), light.haze, faded)
                });
                self.picture[i * 4..][..3].copy_from_slice(&bytes(c));
            }
        }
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
        self.cut(p, camera, |soft, p| {
            soft.flat(p, &corners[0], camera, light)
        });
    }

    /// Cuts off what is behind the eye, and puts the rest on the picture: where each corner is there, how near it is, and
    /// its two other numbers times that.
    fn cut(
        &mut self,
        p: [[f32; 5]; 3],
        camera: &Camera,
        mut paint: impl FnMut(&mut Soft, [[f32; 5]; 3]),
    ) {
        if p.iter().all(|v| v[2] < Camera::NEAR) || p.iter().all(|v| v[2] > camera.far) {
            return;
        }
        // A triangle cut once has four corners at most.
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
        let (w, h) = (self.width as f32 / 2.0, self.quality.lines as f32 / 2.0);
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
            paint(self, [cut[0], cut[i], cut[i + 1]]);
        }
    }

    /// Goes over the pixels of a triangle that nothing nearer covers: which one, how near, the two other numbers there, and
    /// how fast those change.
    fn each_pixel(
        &mut self,
        [a, b, c]: [[f32; 5]; 3],
        mut each: impl FnMut(&mut Soft, usize, f32, V2, &Slope),
    ) {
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
        let ((x0, x1), (y0, y1)) = (span(0, self.width), span(1, self.quality.lines));
        if x1 < 0.0 || y1 < 0.0 {
            return;
        }
        let slope = Slope([2, 3, 4].map(|i| {
            let (u, t) = (b[i] - a[i], c[i] - a[i]);
            [
                (u * (c[1] - a[1]) - t * (b[1] - a[1])) * k,
                (t * (b[0] - a[0]) - u * (c[0] - a[0])) * k,
            ]
        }));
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
                each(self, i, near, [at(3) * deep, at(4) * deep], &slope);
            }
        }
    }

    fn flat(&mut self, corners: [[f32; 5]; 3], v: &Vertex, camera: &Camera, light: &Light) {
        let page = TEXELS * TEXELS * 4;
        let texture = usize::from(v.layer) * page;
        let own = colour_of(v.paint);
        self.each_pixel(corners, |soft, i, near, uv, slope| {
            let deep = 1.0 / near;
            let texel = |v: f32| {
                ((v * TEXELS as f32 - 0.001).floor() as i32).rem_euclid(TEXELS as i32) as usize
            };
            let j = texture + (texel(uv[1]) * TEXELS + texel(uv[0])) * 4;
            let paint = &soft.textures[j..j + 4];
            let how = paint[3];
            if how == 0 || how == HALO && light.lamps == 0.0 {
                return;
            }
            let mut c = [0, 1, 2].map(|n| f32::from(paint[n]) / 255.0);
            let step = |n: usize| slope.step(n, uv, deep).map(|v| v * TEXELS as f32);
            // What shines in its own colour keeps it.
            if !(matches!(how, GLOWS | HALO) && light.lamps > 0.0)
                && let Some(cover) = Cover::of(step(0), step(1), soft.quality.taps)
            {
                c = mix(c, soft.mean(usize::from(v.layer), uv, &cover), cover.much);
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
            soft.near[i] = near;
            soft.picture[i * 4..][..3].copy_from_slice(&c);
        });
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
