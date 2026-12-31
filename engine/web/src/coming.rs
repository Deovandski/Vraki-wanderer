//! The next town, while it is being raised: a little in every frame, so that the picture never waits for it.

use crate::out::Next;
use crate::{Painter, Wanderer, words};
use atlas::{Layout, View};
use std::sync::Arc;
use town::{Rising, Town};
use wasm_bindgen::prelude::*;

/// How long the walk gives to it in every frame, in milliseconds. A frame has 16, and the picture needs most of them.
const A_FRAME: f64 = 4.0;
/// As near as this, in metres, all that is left happens at once: nobody comes to a town that isn't there.
const AT_THE_EDGE: f64 = 60.0;
/// How many rows of its ground go to the graphics card at a time.
const ROWS: usize = 256;

/// A town on its way.
pub struct Coming {
    pub id: String,
    view: Option<View>,
    stage: Stage,
    /// Tells the time in milliseconds.
    now: js_sys::Function,
}

/// How far it is.
enum Stage {
    Rising(Rising),
    Raised(Box<Town>),
    /// Everything is there, and so many rows of its ground are on the graphics card.
    Laid(Box<Next>, usize),
}

#[wasm_bindgen]
impl Wanderer {
    /// Begins to raise the next town while one is still on the way to it. [`Wanderer::go`] goes on with it from frame to
    /// frame. `now` tells the time in milliseconds.
    pub fn prepare(
        &mut self,
        layout: &str,
        view: Option<String>,
        now: js_sys::Function,
    ) -> Result<(), JsValue> {
        let (layout, view) = read(layout, view)?;
        self.coming = Some(Coming {
            id: layout.id.clone(),
            view: view.clone(),
            stage: Stage::Rising(Rising::new(layout, view, Arc::clone(&self.country))),
            now,
        });
        Ok(())
    }
}

/// Reads what the Atlas has written about a town.
pub fn read(layout: &str, view: Option<String>) -> Result<(Layout, Option<View>), JsValue> {
    let layout = Layout::read("the layout", layout).map_err(words)?;
    let view = view.map(|v| View::read("the view", &v)).transpose();
    Ok((layout, view.map_err(words)?))
}

impl Wanderer {
    /// Goes on with the next town for as long as a frame has time for it.
    pub(crate) fn come_on(&mut self) {
        let Some(coming) = self.coming.take() else {
            return;
        };
        let now = coming.now.clone();
        let time = || now.call0(&JsValue::NULL).ok().and_then(|v| v.as_f64());
        let land = self.land.as_ref().zip(self.on_the_land());
        let off = land.and_then(|(land, there)| Some(land.seat(&coming.id)?.off(there)));
        let hurries = off.is_none_or(|off| off < AT_THE_EDGE);
        let began = time();
        let mut left = Some(coming);
        while let Some(coming) = left {
            left = self.one_step(coming);
            // Without a clock it is one step a frame.
            let spent = time()
                .zip(began)
                .map_or(A_FRAME, |(now, began)| now - began);
            if !hurries && spent >= A_FRAME {
                break;
            }
        }
        self.coming = left;
    }

    /// One step of it. Nothing is left when it is there, or when it can't be.
    fn one_step(&mut self, coming: Coming) -> Option<Coming> {
        let stage = match coming.stage {
            Stage::Rising(mut rising) => match rising.step() {
                None => Stage::Rising(rising),
                Some(town) => Stage::Raised(Box::new(town.ok()?)),
            },
            Stage::Raised(town) => {
                let mut next = self.settle(*town, coming.view.clone()).ok()?;
                next.scene.town.out = true;
                Stage::Laid(Box::new(next), 0)
            }
            Stage::Laid(next, rows) => {
                let ground = &next.scene.town.ground;
                if let Painter::Gl(gl) = &mut self.painter
                    && rows < ground.h
                {
                    gl.lay_rows(ground, rows, ROWS).ok()?;
                    Stage::Laid(next, rows + ROWS)
                } else {
                    match &mut self.painter {
                        Painter::Gl(gl) => gl.other_is_laid(),
                        Painter::Soft(soft, _) => soft.forget_other(),
                    }
                    self.next = Some(*next);
                    return None;
                }
            }
        };
        Some(Coming { stage, ..coming })
    }

    /// Another canvas has nothing of it yet.
    pub(crate) fn lay_again(&mut self) {
        if let Some(Stage::Laid(_, rows)) = self.coming.as_mut().map(|c| &mut c.stage) {
            *rows = 0;
        }
    }
}
