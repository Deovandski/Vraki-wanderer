//! Ways of getting about on the ground.

/// How something moves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gait {
    /// Metres a second, straight ahead.
    pub speed: f64,
    /// How many seconds it takes to get to that speed, or to stop.
    pub start: f64,
    /// How high the eyes are.
    pub eyes: f32,
    /// How much room it needs to each side.
    pub body: f64,
    /// How far one goes in a step of the feet; the view rises and falls with it.
    pub stride: f64,
}

impl Gait {
    /// A brisk walk.
    pub const WALK: Gait = Gait {
        speed: 2.6,
        start: 0.09,
        eyes: 1.7,
        body: 0.35,
        stride: 1.5,
    };
    /// A run that nobody could keep up, because a town is large and a visitor's evening is short.
    pub const RUN: Gait = Gait {
        speed: 9.0,
        start: 0.16,
        stride: 2.6,
        ..Gait::WALK
    };
}
