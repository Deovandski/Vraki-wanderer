//! Where one looks from.

use crate::Quality;

/// An eye in a town. x to the east, y up, z to the south.
///
/// Looking up or down slides the picture instead of turning it, as the games of 1996 did. Walls stay upright, and the
/// software painter can lay the ground line by line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    /// Where the eye is.
    pub eye: [f32; 3],
    /// Which way it looks: 0 is north, clockwise, in radians.
    pub yaw: f32,
    /// How far the horizon is below the middle of the picture, in half pictures: 0 looks straight ahead.
    pub pitch: f32,
    /// Width over height of the picture.
    pub shape: f32,
    /// Where everything has faded into the haze, in metres.
    pub far: f32,
    /// How fine the picture is.
    pub quality: Quality,
}

impl Camera {
    /// Half a picture's height at one metre away. It makes a picture of 8 by 5 see 70 degrees from side to side.
    pub const HALF: f32 = 0.4376;
    /// Nothing nearer than this is drawn.
    pub const NEAR: f32 = 0.12;

    /// The two directions of the ground the eye goes by: ahead, and to its right.
    pub fn ways(&self) -> ([f32; 2], [f32; 2]) {
        let (s, c) = self.yaw.sin_cos();
        ([s, -c], [c, s])
    }

    /// Could something round, of this size, be in the picture?
    pub fn sees(&self, x: f32, z: f32, r: f32) -> bool {
        let (ahead, right) = self.ways();
        let d = [x - self.eye[0], z - self.eye[2]];
        let deep = d[0] * ahead[0] + d[1] * ahead[1];
        let side = (d[0] * right[0] + d[1] * right[1]).abs();
        let wide = Self::HALF * self.shape;
        deep > -r && deep < self.far + r && side < deep.max(0.0) * wide + r * (1.0 + wide)
    }

    /// The direction through a spot of the picture: x and y from -1 to 1, y up. It isn't one metre long.
    pub fn ray(&self, x: f32, y: f32) -> [f32; 3] {
        let (ahead, right) = self.ways();
        let u = x * Self::HALF * self.shape;
        [
            ahead[0] + right[0] * u,
            (y + self.pitch) * Self::HALF,
            ahead[1] + right[1] * u,
        ]
    }
}

/// How far one sees from this high, in metres, when it is `usual` on foot: twice as far from a lookout, and a little
/// farther still from the back of something that flies.
pub fn far(high: f32, usual: f32) -> f32 {
    let from = |low: f32, wide: f32| ((high - low) / wide).clamp(0.0, 1.0);
    usual * (1.0 + from(5.0, 12.0) + 0.6 * from(30.0, 70.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    const NORTH: Camera = Camera {
        eye: [0.0, 1.7, 0.0],
        yaw: 0.0,
        pitch: 0.0,
        shape: 1.6,
        far: 100.0,
        quality: Quality::USUAL,
    };

    #[test]
    fn it_sees_what_is_ahead_and_not_what_is_behind() {
        assert!(NORTH.sees(0.0, -50.0, 1.0));
        assert!(!NORTH.sees(0.0, 50.0, 1.0));
        assert!(!NORTH.sees(60.0, -20.0, 1.0));
        assert!(NORTH.sees(0.0, 5.0, 8.0));
    }

    #[test]
    fn a_ray_goes_where_the_eye_looks() {
        let east = Camera {
            yaw: std::f32::consts::FRAC_PI_2,
            ..NORTH
        };
        let r = east.ray(0.0, 0.0);
        assert!((r[0] - 1.0).abs() < 1e-6 && r[2].abs() < 1e-6, "{r:?}");
        assert!(NORTH.ray(1.0, 0.0)[0] > 0.0);
        assert!(NORTH.ray(0.0, -1.0)[1] < 0.0);
    }
}
