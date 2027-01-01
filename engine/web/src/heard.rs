//! What one hears. The page plays it (`src/scripts/walk/sound.ts`), and the crate `hear` knows what it is.

use crate::{Wanderer, words};
use atlas::Sounds;
use hear::{Heard, Listener, Moment, Ride};
use land::Built;
use town::{Kind, Sight, Stand, V2};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
impl Wanderer {
    /// Takes what there is to hear: `sounds/sounds.json`. Without it one hears nothing.
    pub fn hears(&mut self, sounds: &str) -> Result<(), JsValue> {
        self.sounds = Some(Sounds::read("sounds/sounds.json", sounds).map_err(words)?);
        Ok(())
    }

    /// What one hears now, a line each, divided by tabs. The page asks a few times a second, at least every tenth of one.
    ///
    /// - `on`, a name, the sound, how loud, from which side, and the hertz over which it is lost: it goes on until it isn't
    ///   there any more.
    /// - `once`, the sound, the number of its take, in how many seconds, how fast, and the same three.
    pub fn heard(&mut self) -> String {
        let mut ears = std::mem::take(&mut self.ears);
        let (Some(sounds), Some(scene)) = (&self.sounds, &self.scene) else {
            return String::new();
        };
        let town = &scene.town;
        let camera = self.camera();
        let open = self.open_country(scene);
        let field = open.out(self.walker.at);
        // Out on the land the ground is as high as the hills are, and what sounds there stands on it.
        let here = self.walker.at.map(|v| v as f32);
        let ground = field.map_or(town.rise(here), |f| f.height(self.walker.at) as f32);
        let [x, z] = town.really_at(self.sees_from().map(f64::from));
        let room = match self.walker.flight {
            Some(_) => None,
            None => town.room_around(camera.eye),
        };
        let street = match room {
            None => Some([x as f32, z as f32]),
            Some(_) => scene.beyond_the_doors(&camera).0,
        };
        let gait = self.walker.gait;
        let afoot = self.walker.flight.is_none() && self.ride.is_none() && self.drive.is_none();
        /// How fast one goes on the zip line, as far as it has to sound like it.
        const ZIP: f32 = 24.0;
        let flight = self.walker.flight;
        let who = Listener {
            at: [x as f32, camera.eye[1] - ground, z as f32],
            yaw: camera.yaw,
            steps: afoot.then(|| (self.walker.steps() * 2.0, self.walker.pace() / gait.stride)),
            beats: flight.map(|f| (f.beat, (f.effort * f.spread) as f32)),
            rides: self.coach().map(|c| Ride {
                at: [c.at[0], c.at[2]],
                way: c.way,
                pace: self.drives_at(),
                afloat: c.afloat,
            }),
            meets: self.trader_near(),
            flies: match (flight, self.ride) {
                (Some(f), _) => self.walker.pace().hypot(f.rise()) as f32,
                (_, Some(_)) => ZIP,
                _ => 0.0,
            },
            room,
            street,
            under: town.under_the_mountain(here) && flight.is_none(),
        };
        let air = self.air_outside();
        let now = Moment {
            seconds: self.lived,
            hour: self.clock.hour as f32,
            watched: Some(&self.watched),
            rain: air.rain,
            snow: self.season().1 as f32,
            wind: air.wind[0].hypot(air.wind[1]),
        };
        let kind = |at: V2| -> Kind {
            let spot = at.map(f64::from);
            match open.out(spot) {
                Some(field) => field.kind(spot),
                None => town.ground.at(at[0], at[1]),
            }
        };
        let fires: Vec<V2> = field.map_or_else(Vec::new, |f| {
            let near = f.land.built(f.seat.there(self.walker.at), 40.0);
            let fire = |b: &Built| {
                let burns = |t: &&town::Thing| t.stand == Stand::Sight(Sight::Campfire);
                let t = b.things.iter().find(burns)?;
                let there = [b.at[0] + f64::from(t.x), b.at[1] + f64::from(t.z)];
                Some(f.seat.own(there).map(|v| v as f32))
            };
            near.filter_map(fire).collect()
        });
        let heard = ears.listen(sounds, town, &who, &now, kind, &fires);
        let said: Vec<String> = heard.iter().map(line).collect();
        self.ears = ears;
        said.join("\n")
    }
}

fn line(heard: &Heard<'_>) -> String {
    match heard {
        Heard::On { cue, n, sound, how } => format!(
            "on\t{cue}-{n}\t{sound}\t{:.4}\t{:.2}\t{:.0}",
            how.gain, how.side, how.under
        ),
        Heard::Once {
            sound,
            take,
            after,
            rate,
            how,
        } => format!(
            "once\t{sound}\t{take}\t{after:.3}\t{rate:.3}\t{:.4}\t{:.2}\t{:.0}",
            how.gain, how.side, how.under
        ),
    }
}
