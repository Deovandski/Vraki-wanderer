//! What is in the middle of the view? The debug screen asks.

use crate::{Camera, Layer, TEXELS};
use town::{Bay, Furniture, Gothic, Person, Sight, Stand, Thing, Town, V2, Way};

/// What a ray met first.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Hit {
    /// A thing, and how far away it is.
    Thing(Thing, f32),
    /// A spot of the ground, and how far away it is.
    Ground(V2, f32),
}

/// Follows a line of sight through a spot of the picture (x and y from -1 to 1, y up).
pub fn pick(town: &Town, camera: &Camera, [x, y]: [f32; 2], textures: &[u8]) -> Option<Hit> {
    let ray = Ray::new(camera.eye, camera.ray(x, y));
    let mut best: Option<(f32, &Thing)> = None;
    let here = [ray.from[0], ray.from[2]];
    let own = town.room_around(ray.from);
    let hilly = !town.is_level();
    let here_things = match own {
        Some(room) => &town.rooms[room].things,
        None => &town.things,
    };
    // Through a door that stands open one sees what is on its other side.
    let through = ray.through(town, own);
    let (beyond, house) = match (through, own) {
        (Some(room), None) => (&town.rooms[room].things[..], Some(town.rooms[room].house())),
        (Some(room), Some(_)) => (&town.things[..], Some(town.rooms[room].house())),
        (None, _) => (&[][..], None),
    };
    let things = here_things.iter().chain(beyond);
    for t in things.filter(|t| Some(*t) != house) {
        let d = [t.x - ray.from[0], t.z - ray.from[2]];
        if !town.in_reach(here, [t.x, t.z]) {
            continue;
        }
        let size = t.w.hypot(t.d) / 2.0 + 1.0;
        let off = (d[0] * ray.way[2] - d[1] * ray.way[0]).abs();
        if off > size * ray.flat || d[0].hypot(d[1]) > camera.far + size {
            continue;
        }
        // Whatever stands on a hill is that much higher.
        let up = if hilly { town.rise([t.x, t.z]) } else { 0.0 };
        if let Some(far) = ray.lower(up).meets(t, camera, textures)
            && best.is_none_or(|b| far < b.0)
        {
            best = Some((far, t));
        }
    }
    let ground = (ray.way[1] < -1e-4).then(|| -ray.from[1] / ray.way[1]);
    let ground = if hilly {
        ray.hill(town, ground.unwrap_or(camera.far)).or(ground)
    } else {
        ground
    };
    match (best, ground) {
        (Some((far, n)), g) if g.is_none_or(|g| far < g) => Some(Hit::Thing(*n, far)),
        (_, Some(far)) if far < camera.far * 2.0 => {
            let p = ray.at(far);
            Some(Hit::Ground([p[0], p[2]], far))
        }
        _ => None,
    }
}

/// The sign that somebody reads who looks this way: near enough, not hidden, and about in the middle of the picture. A
/// board hangs over one's head, so it may be farther up than to the side.
pub fn read<'a>(town: &'a Town, camera: &Camera, textures: &[u8]) -> Option<(&'a Thing, String)> {
    /// From how far away one can still tell that something is written there, in metres.
    const FAR: f32 = 45.0;
    const NEAR_THE_MIDDLE: [f32; 2] = [0.4, 0.85];
    if town.room_around(camera.eye).is_some() {
        return None;
    }
    let mut best: Option<(f32, &Thing, String)> = None;
    for t in &town.things {
        let d = [t.x - camera.eye[0], t.z - camera.eye[2]];
        if d[0].hypot(d[1]) > FAR {
            continue;
        }
        let Some((says, [low, high])) = town.says(t) else {
            continue;
        };
        let up = town.rise([t.x, t.z]);
        let (s, c) = t.turn.sin_cos();
        for part in [-0.4, -0.2, 0.0, 0.2, 0.4] {
            let u = part * t.w;
            let p = [t.x + u * c, up + (low + high) / 2.0, t.z + u * s];
            let Some(([x, y], deep)) = on_picture(camera, p) else {
                continue;
            };
            let off = (x / NEAR_THE_MIDDLE[0]).hypot(y / NEAR_THE_MIDDLE[1]);
            if off > 1.0 || best.as_ref().is_some_and(|b| b.0 <= off) {
                continue;
            }
            // Whatever belongs to the sign's own place doesn't hide it: a house is right behind its board.
            let hidden = match pick(town, camera, [x, y], textures) {
                Some(Hit::Thing(h, far)) => h.source != t.source && far < deep - 0.5,
                Some(Hit::Ground(..)) | None => false,
            };
            if !hidden {
                best = Some((off, t, says.clone()));
            }
        }
    }
    best.map(|(_, t, says)| (t, says))
}

/// Where a spot is in the picture, x and y from -1 to 1 with y up, and how far ahead it is. Nothing for what is behind.
pub(crate) fn on_picture(camera: &Camera, p: [f32; 3]) -> Option<([f32; 2], f32)> {
    let (ahead, right) = camera.ways();
    let d = [p[0] - camera.eye[0], p[2] - camera.eye[2]];
    let deep = d[0] * ahead[0] + d[1] * ahead[1];
    let side = d[0] * right[0] + d[1] * right[1];
    let wide = Camera::HALF * camera.shape;
    let up = (p[1] - camera.eye[1]) / deep / Camera::HALF - camera.pitch;
    (deep > 0.2).then_some(([side / deep / wide, up], deep))
}

/// Somebody whom one can know by name, in the picture.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Known {
    /// Their number in [`Town::named`].
    pub who: u16,
    /// Where the top of their head is in the picture, x and y from -1 to 1 with y up.
    pub head: [f32; 2],
    /// How far down their feet are.
    pub feet: f32,
    /// How far away they are, in metres.
    pub far: f32,
}

/// Those with a name whom one sees from near enough to know them, the nearest first.
pub fn known(town: &Town, people: &[Person], camera: &Camera, textures: &[u8]) -> Vec<Known> {
    /// From how far away one can tell who somebody is, in metres.
    const FAR: f32 = 22.0;
    let own = town.room_around(camera.eye);
    let mut all: Vec<Known> = people
        .iter()
        .filter_map(|p| {
            let who = p.build.who?;
            let far = (p.at[0] - camera.eye[0]).hypot(p.at[1] - camera.eye[2]);
            if far > FAR {
                return None;
            }
            let low = p.build.lift + town.rise(p.at);
            let spot = |up: f32| on_picture(camera, [p.at[0], low + up, p.at[1]]);
            let ((head, deep), (feet, _)) = (spot(p.build.high)?, spot(0.0)?);
            if head[0].abs() > 1.0 || head[1] < -1.0 || feet[1] > 1.0 {
                return None;
            }
            // Over a counter one still sees their face.
            let face = spot(p.build.high * 0.92)?.0;
            let hidden = match pick(town, camera, face, textures) {
                Some(Hit::Thing(_, far)) => far < deep - 0.4,
                Some(Hit::Ground(..)) | None => false,
            };
            // Whoever is on the other side of a wall is in sight only through its door.
            let room = town.room_at(p.at);
            let ray = Ray::new(camera.eye, camera.ray(face[0], face[1]));
            let hidden = hidden || room != own && ray.through(town, own).is_none();
            (!hidden).then_some(Known {
                who,
                head,
                feet: feet[1],
                far,
            })
        })
        .collect();
    all.sort_by(|a, b| a.far.total_cmp(&b.far));
    all
}

#[derive(Clone, Copy)]
struct Ray {
    from: [f32; 3],
    way: [f32; 3],
    /// How long `way` is on the flat.
    flat: f32,
}

impl Ray {
    fn new(from: [f32; 3], way: [f32; 3]) -> Ray {
        let long = way.iter().map(|v| v * v).sum::<f32>().sqrt();
        let way = way.map(|v| v / long);
        Ray {
            from,
            way,
            flat: way[0].hypot(way[2]),
        }
    }

    /// The same ray, for something that stands this much higher than the level ground.
    fn lower(&self, up: f32) -> Ray {
        let [x, y, z] = self.from;
        Ray {
            from: [x, y - up, z],
            ..*self
        }
    }

    /// How far away the ray goes into a hill of a town, before it has gone so far.
    fn hill(&self, town: &Town, most: f32) -> Option<f32> {
        const STEP: f32 = 0.5;
        let under = |far: f32| {
            let [x, y, z] = self.at(far);
            y < town.rise([x, z])
        };
        let steps = (most.min(400.0) / STEP) as u16;
        (1..=steps).map(|n| f32::from(n) * STEP).find(|f| under(*f))
    }

    fn at(&self, far: f32) -> [f32; 3] {
        [0, 1, 2].map(|i| self.from[i] + self.way[i] * far)
    }

    /// The room of the house whose open door the ray goes through, from inside or from the street.
    fn through(&self, town: &Town, own: Option<usize>) -> Option<usize> {
        let mut doors = town.doors.iter();
        let door = doors.find(|d| {
            let side = usize::from(own.is_some());
            let out = d.way == Way::House && d.passable() && own.is_none_or(|n| n == d.room);
            let up = town.rise(d.sides[side].at);
            let on = self.way[0] * d.into[0] + self.way[2] * d.into[1];
            let far = -d.own(side, [self.from[0], self.from[2]])[1] / on;
            let [x, y, z] = self.at(far);
            let into = (on > 0.0) == own.is_none();
            out && into
                && far > 0.0
                && y - up < d.high
                && d.own(side, [x, z])[0].abs() < d.sides[side].half
        });
        door.map(|d| d.room)
    }

    fn meets(&self, t: &Thing, camera: &Camera, textures: &[u8]) -> Option<f32> {
        let high = match t.stand {
            Stand::CaveRoof | Stand::CaveSpike => return None,
            // One sees the house that it hangs on.
            Stand::Shop(_) => return None,
            Stand::Atrium | Stand::Room { .. } | Stand::Storey(_) | Stand::Slab { .. } => {
                return None;
            }
            Stand::Steps { .. } | Stand::Railing { .. } => return None,
            // One looks through a door that is open, and a floor or a ceiling is behind everything.
            Stand::Face(_) => return None,
            Stand::Fitting { up, .. } => {
                let up = [up, up + t.high];
                return self.within(&box_planes(t, [t.w / 2.0, t.d / 2.0], up));
            }
            Stand::Panel(_, Bay::Lintel) | Stand::Furniture(Furniture::Rug) => return None,
            Stand::Piece(p) => {
                let up = [p.up, p.up + t.high];
                return self.within(&box_planes(t, [t.w / 2.0, t.d / 2.0], up));
            }
            Stand::Sprite(s) => return self.meets_picture(t, Layer::Sprite(s), camera, textures),
            // Nobody means a cable who looks past it. Under a ledge and at its side is the same cliff.
            Stand::Sight(Sight::Cable { .. } | Sight::Buttress | Sight::CliffEnd) => return None,
            Stand::Sight(Sight::Cloud) => {
                let up = [t.high, t.high + 8.0];
                return self.within(&box_planes(t, [t.w / 2.0, t.d / 2.0], up));
            }
            Stand::Building(b) if b.gothic.is_some() => {
                let up = [0.0, t.high + Gothic::TOP + Gothic::BATTLEMENTS];
                return self.within(&box_planes(t, [t.w / 2.0, t.d / 2.0], up));
            }
            Stand::Building(b) => {
                let foot = if b.stilts { 1.6 } else { 0.0 };
                return self.meets_house(t, foot);
            }
            Stand::Stall(_) => {
                return self.within(&box_planes(t, [t.w / 2.0, t.d / 2.0], [0.0, t.high]));
            }
            Stand::Lighthouse => 1.04 * t.high,
            Stand::Tower(_) if t.high < 3.0 || t.w > 60.0 => t.high,
            Stand::Tower(_) => t.high + (t.w * 0.7).min(16.0) * 0.5,
            Stand::Rampart
            | Stand::Gatehouse
            | Stand::Chimney
            | Stand::Embassy
            | Stand::Palace
            | Stand::Pyramid
            | Stand::SmartLadies
            | Stand::Arch
            | Stand::MillWheel
            | Stand::Crag { .. }
            | Stand::Brink { .. }
            | Stand::MountainDoor
            | Stand::GreatDoor
            | Stand::CaveWall
            | Stand::Seats
            | Stand::HallWall
            | Stand::Lift
            | Stand::Ferry
            | Stand::Furniture(_)
            | Stand::Panel(..)
            | Stand::Wall(_)
            | Stand::Flight { .. }
            | Stand::Stairs { .. }
            | Stand::GrandHall => {
                return self.within(&box_planes(t, [t.w / 2.0, t.d / 2.0], [0.0, t.high]));
            }
            Stand::CastleHouse | Stand::BrickCastle | Stand::Castle(_) => {
                return self.meets_house(t, 0.0);
            }
            Stand::CastleTower
            | Stand::GateTower
            | Stand::BrickTower
            | Stand::LiftShaft
            | Stand::Fountain
            | Stand::Model(_)
            | Stand::Sight(_)
            | Stand::Hive
            | Stand::Nest => t.high,
            Stand::TastyleafTree | Stand::GreatTree => {
                let trunk = self.round(t, t.w / 2.0, [0.0, t.high * 0.5]);
                let crown = self.round(t, t.high * 0.6, [t.high * 0.45, t.high]);
                return trunk.into_iter().chain(crown).reduce(f32::min);
            }
            Stand::Ruin => {
                return self.within(&box_planes(t, [t.w / 2.0, t.d / 2.0], [0.0, t.high * 0.7]));
            }
        };
        self.round(t, t.w / 2.0, [0.0, high])
    }

    /// Something round, from one height to another.
    fn round(&self, t: &Thing, r: f32, [low, high]: [f32; 2]) -> Option<f32> {
        let mut planes = vec![([0.0, 1.0, 0.0], high), ([0.0, -1.0, 0.0], -low)];
        for k in 0..12 {
            let (s, c) = (k as f32 / 12.0 * std::f32::consts::TAU).sin_cos();
            planes.push(([c, 0.0, s], c * t.x + s * t.z + r));
        }
        self.within(&planes)
    }

    fn meets_house(&self, t: &Thing, foot: f32) -> Option<f32> {
        let half = [t.w / 2.0, t.d / 2.0];
        let top = foot + t.high;
        let walls = self.within(&box_planes(t, half, [foot, top]));
        let along = half[0] >= half[1];
        let short = if along { half[1] } else { half[0] };
        let rise = (short * 0.84).min(6.0);
        let mut roof = box_planes(t, [half[0] + 0.4, half[1] + 0.4], [top - 0.5, top + rise]);
        let (s, c) = t.turn.sin_cos();
        let across = if along { [-s, c] } else { [c, s] };
        for side in [-1.0, 1.0] {
            let n = [across[0] * side * rise, short, across[1] * side * rise];
            roof.push((n, n[0] * t.x + n[2] * t.z + short * (top + rise)));
        }
        match (walls, self.within(&roof)) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }
    }

    /// Where the ray enters a solid, given as planes: a direction out of it, and how far along that it ends.
    fn within(&self, planes: &[([f32; 3], f32)]) -> Option<f32> {
        let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let (mut enter, mut leave) = (0.0f32, f32::MAX);
        for (n, end) in planes {
            let (toward, gap) = (dot(*n, self.way), end - dot(*n, self.from));
            if toward.abs() < 1e-7 {
                if gap < 0.0 {
                    return None;
                }
            } else if toward < 0.0 {
                enter = enter.max(gap / toward);
            } else {
                leave = leave.min(gap / toward);
            }
        }
        (enter <= leave && enter > 0.0).then_some(enter)
    }

    fn meets_picture(
        &self,
        t: &Thing,
        layer: Layer,
        camera: &Camera,
        textures: &[u8],
    ) -> Option<f32> {
        let (ahead, right) = camera.ways();
        let toward = self.way[0] * ahead[0] + self.way[2] * ahead[1];
        let d = [t.x - self.from[0], t.z - self.from[2]];
        let far = (d[0] * ahead[0] + d[1] * ahead[1]) / toward;
        if far <= 0.0 {
            return None;
        }
        let p = self.at(far);
        let u = ((p[0] - t.x) * right[0] + (p[2] - t.z) * right[1]) / t.w + 0.5;
        let v = 1.0 - p[1] / t.high;
        if !(0.0..1.0).contains(&u) || !(0.0..1.0).contains(&v) {
            return None;
        }
        let texel = |v: f32| (v * TEXELS as f32) as usize;
        let i = ((layer.index() * TEXELS + texel(v)) * TEXELS + texel(u)) * 4 + 3;
        (textures.get(i).copied().unwrap_or(0) > 0).then_some(far)
    }
}

fn box_planes(t: &Thing, half: [f32; 2], [low, high]: [f32; 2]) -> Vec<([f32; 3], f32)> {
    let (s, c) = t.turn.sin_cos();
    let mut planes = vec![([0.0, 1.0, 0.0], high), ([0.0, -1.0, 0.0], -low)];
    for (n, half) in [([c, s], half[0]), ([-s, c], half[1])] {
        for side in [-1.0, 1.0] {
            let n = [n[0] * side, 0.0, n[1] * side];
            planes.push((n, n[0] * t.x + n[2] * t.z + half));
        }
    }
    planes
}
