//! What stands beside the roads between the towns: signposts, the rails of bridges, and the Sunpathing Towers with their
//! fires. What any of it looks like is this engine's own. The Atlas has where it is.

use crate::mesh::Own;
use crate::pick::on_picture;
use crate::sights::{FAR, Stuff};
use crate::{Camera, LINES, Layer, Mesh, Vista};
use land::{Board, Land, Piece};
use town::{Sight, Stand, Thing};

/// How high a board of a signpost is, and how thick, in metres.
const BOARD: [f32; 2] = [0.4, 0.07];
/// How high the rail of a bridge is.
const RAIL: f32 = 1.05;
/// From how far away one sees the fire of a tower by night, or its mirror by day, in metres. The next one is up to seven
/// kilometres away.
const SIGNAL: f64 = 9_000.0;

impl Mesh {
    /// Everything that people have built in a piece of the land, counted from its north west corner.
    pub(crate) fn built(&mut self, piece: &Piece) {
        for (thing, high, boards) in &piece.built {
            let mut own = Mesh::default();
            own.stand(thing);
            for b in boards {
                own.pointing(thing, b);
            }
            self.higher(own, *high);
        }
        for [a, b] in &piece.rails {
            let up = |p: &[f32; 3], y: f32| [p[0], p[1] + y, p[2]];
            self.beam(up(a, -0.8), up(a, RAIL + 0.1), 0.2, Layer::OldBark);
            for y in [RAIL * 0.52, RAIL] {
                self.beam(up(a, y), up(b, y), 0.12, Layer::Boards);
            }
        }
    }

    pub(crate) fn signpost(&mut self, t: &Thing) {
        let own = Own::of(t);
        let half = t.w * 0.3;
        self.oblong(&own, [0.0; 2], [half; 2], [-0.3, t.high], Layer::Beam, 1.0);
        self.ring(own.m, [0.45, 0.2], [0.0, 0.3], Layer::Stone, 0.2, 7);
    }

    /// A board that points along its road, with the same words on both of its sides.
    fn pointing(&mut self, post: &Thing, b: &Board) {
        let own = Own::of(&Thing {
            turn: b.turn,
            ..*post
        });
        let [high, thick] = BOARD.map(|v| v / 2.0);
        let up = [b.up - high, b.up + high];
        // Past the post on its short side, and with a tip.
        let from = -0.25;
        let half = b.long / 2.0;
        let wood = Layer::Boards;
        let along = [from + half, 0.0];
        self.oblong(&own, along, [half, thick], up, wood, 1.0);
        let tip = from + b.long;
        for side in [-1.0, 1.0] {
            let v = side * thick;
            let end = own.spot(tip + 0.3, b.up, 0.0);
            let uv = [[0.0, 1.0], [0.0, 0.0], [0.5, 0.5], [0.5, 0.5]];
            let corners = [own.spot(tip, up[0], v), own.spot(tip, up[1], v), end, end];
            self.quad([0, 1, 2, 3].map(|k| (corners[k], uv[k])), wood, 0.9);
        }
        let middle = own.beside(from + half + 0.12, 0.0);
        let room = [up[0] + 0.03, up[1] - 0.03];
        for side in [-1.0, 1.0] {
            let wide = [b.long - 0.3, thick + 0.015];
            self.written(&middle, &b.goal.name, wide, room, side);
        }
    }

    /// Worn stone, narrower towards the top, with a wall around its platform, a bowl for the fire and a mirror.
    pub(crate) fn signal_tower(&mut self, t: &Thing) {
        const SIDES: usize = 10;
        let own = Own::of(t);
        let (m, r, high) = (own.m, t.w / 2.0, t.high);
        let (rock, stone) = (Layer::Sight(Stuff::SandRock), Layer::Stone);
        self.ring(m, [r * 1.15, r], [-1.0, 1.2], stone, 0.5, SIDES);
        self.ring(m, [r, r * 0.72], [1.2, high - 1.0], rock, 5.0, SIDES);
        self.ring(m, [r * 0.72, r], [high - 1.0, high], stone, 0.4, SIDES);
        self.ring(m, [r; 2], [high, high + 0.9], stone, 0.3, SIDES);
        self.ring(m, [r * 0.86; 2], [high, high + 0.9], stone, 0.3, SIDES);
        self.ring(m, [r, r * 0.86], [high + 0.9; 2], stone, 0.1, SIDES);
        self.ring(m, [r, 0.05], [high; 2], stone, 0.8, SIDES);
        let bowl = [high, high + 1.5];
        self.ring(m, [0.3, 1.0], bowl, Layer::DarkStone, 0.5, 8);
        self.ring(m, [1.0, 0.05], [bowl[1] - 0.15; 2], Layer::Beam, 0.3, 8);
        for u in [-0.95, 0.95] {
            let (a, b) = (own.spot(u, high, 1.4), own.spot(u, high + 3.4, 1.4));
            self.beam(a, b, 0.16, Layer::OldBark);
        }
        let (a, b) = (own.at(0.85, 1.4), own.at(-0.85, 1.4));
        let mirror = [high + 1.7, high + 3.3];
        self.wall(a, b, mirror, Layer::Sight(Stuff::Glass), [1.0; 2], 1.0);
        self.porch(t, [1.2, 0.9], -r + 0.3, 2.7);
    }
}

impl Vista<'_> {
    /// Adds the flames and the smoke of the fires beside the roads. A tower has its fire by night, and by day its mirror
    /// flashes now and then. One sees both from far away: "the next tower's signal fire by night or its mirror flash by
    /// day, not the tower itself" (World Lore, Land.md).
    pub fn rising(
        &self,
        moving: &mut Mesh,
        land: &Land,
        camera: &Camera,
        wind: [f32; 2],
        seconds: f64,
        dark: bool,
    ) {
        let eye = [camera.eye[0], camera.eye[2]];
        for p in self.in_sight(camera) {
            let Some(piece) = self.around.piece(p.key) else {
                continue;
            };
            for (t, high, _) in &piece.built {
                let mut own = Mesh::default();
                let t = Thing {
                    x: t.x + p.at[0],
                    z: t.z + p.at[2],
                    ..*t
                };
                own.rising([&t], eye, FAR, wind, seconds);
                moving.higher(own, high + p.at[1]);
            }
        }
        for b in land.all_built() {
            let Some(t) = b.things.first() else { continue };
            if t.stand != Stand::Sight(Sight::SignalTower) {
                continue;
            }
            let own = self.seat.own(b.at);
            let to = [own[0] - f64::from(eye[0]), own[1] - f64::from(eye[1])];
            let far = to[0].hypot(to[1]);
            // Each has its own moment.
            let flash = (seconds + b.at[0] * 0.37).rem_euclid(5.0) < 0.5;
            if far > SIGNAL || !(dark || flash) {
                continue;
            }
            let up = b.high + f64::from(t.high) + 1.4 - self.seat.level;
            // As far away as the picture goes, everything has the colour of the haze. So the light stands nearer, and as
            // much smaller.
            let near = f64::from(camera.far) * 0.35;
            let part = (near / far).min(1.0) as f32;
            let at = [0, 1].map(|i| eye[i] + to[i] as f32 * part);
            let y = camera.eye[1] + (up as f32 - camera.eye[1]) * part;
            // At least as large as four dots of the picture.
            let dots = near.min(far) as f32 * Camera::HALF * 8.0 / LINES as f32;
            let ([wide, high], stuff) = if dark {
                ([1.9, 3.4], Stuff::Flame)
            } else {
                ([2.6, 2.6], Stuff::Flash)
            };
            let size = [wide, high].map(|v: f32| (v * part).max(dots));
            moving.hang(at, y, size, Layer::Sight(stuff));
        }
    }
}

/// What somebody reads out on the land who looks this way: near enough, and about in the middle of the picture. A
/// signpost has a line for each of its boards: the id of the place, a tab, and how many days it is. The name of an inn or
/// a tower is the page's key for it, as [`crate::read`] has it.
pub fn read_beside_the_road(vista: &Vista, camera: &Camera) -> Option<String> {
    const NEAR_THE_MIDDLE: [f32; 2] = [0.45, 0.85];
    let mut best: Option<(f32, String)> = None;
    for p in vista.in_sight(camera) {
        let Some(piece) = vista.around.piece(p.key) else {
            continue;
        };
        for (t, high, boards) in &piece.built {
            let line = |b: &Board| format!("{}\t{}", b.goal.to, b.goal.days);
            let (far, up, says) = if !boards.is_empty() {
                let lines: Vec<String> = boards.iter().map(line).collect();
                (26.0, t.high * 0.75, lines.join("\n"))
            } else if let Some((words, [low, top])) = town::says(t) {
                (45.0, (low + top) / 2.0, format!("sign-{}", words.key()))
            } else if t.stand == Stand::Sight(Sight::SignalTower) {
                (90.0, t.high * 0.7, "sign-sunpathing-tower".to_string())
            } else {
                continue;
            };
            let at = [t.x + p.at[0], t.z + p.at[2]];
            if (at[0] - camera.eye[0]).hypot(at[1] - camera.eye[2]) > far {
                continue;
            }
            let Some(([x, y], _)) = on_picture(camera, [at[0], up + high + p.at[1], at[1]]) else {
                continue;
            };
            let off = (x / NEAR_THE_MIDDLE[0]).hypot(y / NEAR_THE_MIDDLE[1]);
            if off < 1.0 && best.as_ref().is_none_or(|b| off < b.0) {
                best = Some((off, says));
            }
        }
    }
    best.map(|b| b.1)
}
