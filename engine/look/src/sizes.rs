//! How a texture looks from far away or at a slant, where one pixel of the picture covers many texels.
//!
//! Taking just one of them makes bands that crawl over a roof as one turns. So a painter takes the mean of what a pixel
//! covers, from smaller copies of the texture. Near by, a pixel covers less than a texel and nothing changes.

use crate::textures::{LAYERS, TEXELS};

/// How many sizes a texture has: 32 texels wide, 16, 8, 4, 2 and 1.
pub const SIZES: usize = TEXELS.ilog2() as usize + 1;
/// The most spots of a texture that one pixel takes the mean of, along the way that it covers most.
pub const TAPS: usize = 8;

/// All textures in every size, from the largest. What is see-through has the colour of what is around it, so that no
/// edge gets darker. How a texel is painted is only in the largest: a mean of that would mean nothing.
pub fn sizes(textures: &[u8]) -> Vec<Vec<u8>> {
    let mut all = vec![textures.to_vec()];
    for n in 1..SIZES {
        all.push(halved(&all[n - 1], TEXELS >> n));
    }
    for n in (0..SIZES - 1).rev() {
        let (large, small) = all.split_at_mut(n + 1);
        fill(&mut large[n], &small[0], TEXELS >> n);
    }
    all
}

/// Half as wide and half as high: `wide` texels.
fn halved(from: &[u8], wide: usize) -> Vec<u8> {
    let mut to = Vec::with_capacity(LAYERS * wide * wide * 4);
    for page in from.chunks_exact(wide * wide * 16) {
        for i in 0..wide * wide {
            let (x, y) = (i % wide * 2, i / wide * 2);
            let four = [[0, 0], [1, 0], [0, 1], [1, 1]].map(|[a, b]| {
                let at = ((y + b) * wide * 2 + x + a) * 4;
                [0, 1, 2, 3].map(|k| u16::from(page[at + k]))
            });
            let painted = || four.iter().filter(|t| t[3] != 0);
            let n = painted().count() as u16;
            let mean = |k: usize| {
                let sum: u16 = painted().map(|t| t[k]).sum();
                (sum + n / 2).checked_div(n).unwrap_or(0) as u8
            };
            to.extend([mean(0), mean(1), mean(2), if n > 0 { 255 } else { 0 }]);
        }
    }
    to
}

/// Gives what is see-through the colour that the next smaller size has there.
fn fill(large: &mut [u8], small: &[u8], wide: usize) {
    let half = wide / 2;
    let pages = large.chunks_exact_mut(wide * wide * 4);
    for (page, from) in pages.zip(small.chunks_exact(half * half * 4)) {
        for (i, t) in page.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            if t[3] == 0 {
                let at = (i / wide / 2 * half + i % wide / 2) * 4;
                t[..3].copy_from_slice(&from[at..at + 3]);
            }
        }
    }
}

/// How a pixel takes the mean of what it covers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cover {
    /// How many spots it looks at.
    pub taps: usize,
    /// The way from the first spot to the last, in texels.
    pub along: [f32; 2],
    /// Which size of the texture: 0 is the largest, and 0.5 is halfway to the next.
    pub size: f32,
    /// How much of the mean one sees, and not of the one texel in the middle.
    pub much: f32,
}

impl Cover {
    /// Of a pixel, from how many texels it is to the next one to the right and to the one below. Nothing if it covers
    /// one texel at most. `things.frag` in the web crate does the same: change both.
    pub fn of(right: [f32; 2], below: [f32; 2], taps: u8) -> Option<Cover> {
        let long = |v: [f32; 2]| v[0] * v[0] + v[1] * v[1];
        let (a, b) = (long(right), long(below));
        if a.max(b) <= 1.0 {
            return None;
        }
        let (most, least, along) = if a > b { (a, b, right) } else { (b, a, below) };
        let (most, least) = (most.sqrt(), least.sqrt());
        let taps = (most / least.max(1.0)).ceil().clamp(1.0, taps.into());
        Some(Cover {
            taps: taps as usize,
            along,
            size: least
                .max(most / taps)
                .max(1.0)
                .log2()
                .min((SIZES - 1) as f32),
            much: (most - 1.0).min(1.0),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::textures;

    #[test]
    fn every_size_has_the_same_mean() {
        let all = sizes(&textures());
        assert_eq!(all.len(), SIZES);
        assert_eq!(all[SIZES - 1].len(), LAYERS * 4);
        for (n, page) in textures()
            .as_chunks::<{ TEXELS * TEXELS * 4 }>()
            .0
            .iter()
            .enumerate()
        {
            let texels = page.as_chunks::<4>().0;
            if texels.iter().any(|t| t[3] == 0) {
                continue;
            }
            for k in 0..3 {
                let sum: usize = texels.iter().map(|t| usize::from(t[k])).sum();
                let mean = sum as f32 / texels.len() as f32;
                let one = f32::from(all[SIZES - 1][n * 4 + k]);
                assert!((mean - one).abs() < 3.0, "layer {n}: {mean} and {one}");
            }
        }
    }

    #[test]
    fn what_is_see_through_stays_so_and_takes_the_colour_beside_it() {
        let (before, after) = (textures(), sizes(&textures()));
        for (a, b) in before
            .as_chunks::<4>()
            .0
            .iter()
            .zip(after[0].as_chunks::<4>().0)
        {
            assert_eq!(a[3], b[3]);
            assert!(a[3] == 0 || a == b);
        }
    }

    #[test]
    fn a_pixel_takes_the_mean_only_of_more_than_one_texel() {
        assert_eq!(Cover::of([0.9, 0.0], [0.0, 1.0], 8), None);
        let slant = Cover::of([1.0, 0.0], [0.0, 6.0], 8).unwrap();
        assert_eq!((slant.taps, slant.size, slant.much), (6, 0.0, 1.0));
        let far = Cover::of([8.0, 0.0], [0.0, 8.0], 8).unwrap();
        assert_eq!((far.taps, far.size), (1, 3.0));
    }
}
