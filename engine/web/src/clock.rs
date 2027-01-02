//! How long a frame may take to get something ready that isn't there yet. What it doesn't get done waits for the next one.

use wasm_bindgen::{JsCast, JsValue};

/// So many milliseconds of a frame are for raising the land. At 120 pictures a second a frame has 8.3 of them.
pub const FOR_THE_LAND: f64 = 2.0;
/// And so many for putting land and houses on the graphics card.
pub const FOR_THE_CARD: f64 = 3.0;

/// The time that is left.
#[derive(Default)]
pub struct Spare {
    /// Tells the time in milliseconds. Nothing until somebody asks, and where a browser has no such clock.
    clock: Option<(JsValue, js_sys::Function)>,
    until: f64,
}

impl Spare {
    fn now(&mut self) -> f64 {
        if self.clock.is_none() {
            let of = |from: &JsValue, name: &str| js_sys::Reflect::get(from, &name.into()).ok();
            self.clock = of(&js_sys::global(), "performance").and_then(|clock| {
                let now = of(&clock, "now")?.dyn_into().ok()?;
                Some((clock, now))
            });
        }
        let told = (self.clock.as_ref()).and_then(|(clock, now)| now.call0(clock).ok()?.as_f64());
        // Without a clock every frame does the least.
        told.unwrap_or(f64::INFINITY)
    }

    /// From now on there are so many milliseconds.
    pub fn begin(&mut self, ms: f64) {
        self.until = self.now() + ms;
    }

    /// May a frame do one more of something, after so many of them, and with so many at most? The first one always may: a
    /// device that never has time to spare gets everything too, only later.
    pub fn allows(&mut self, done: usize, most: usize) -> bool {
        done == 0 || done < most && self.now() < self.until
    }
}
