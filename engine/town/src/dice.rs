//! Chance that comes out the same every time.

/// Dice seeded by a name: the same name always throws the same numbers (SplitMix64 over an FNV-1a hash).
#[derive(Debug, Clone)]
pub struct Dice(u64);

impl Dice {
    /// Dice for one thing. Use its full name, like `cocona-island/house-12`.
    pub fn new(name: &str) -> Dice {
        Dice(mix(name.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        })))
    }

    /// Dice for a numbered thing of a family, without writing its name out: a tree's square, a lot's number.
    pub fn numbered(&self, numbers: [i64; 3]) -> Dice {
        Dice(numbers.iter().fold(self.0, |h, n| mix(h ^ *n as u64)))
    }

    /// From 0 up to, but never, 1.
    pub fn roll(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        (mix(self.0) >> 40) as f32 / 16_777_216.0
    }

    /// True this often.
    pub fn chance(&mut self, part: f32) -> bool {
        self.roll() < part
    }

    /// Something between two numbers.
    pub fn between(&mut self, from: f32, to: f32) -> f32 {
        from + (to - from) * self.roll()
    }

    /// One of a list.
    ///
    /// # Panics
    /// When the list is empty.
    pub fn pick<'a, T>(&mut self, list: &'a [T]) -> &'a T {
        &list[((self.roll() * list.len() as f32) as usize).min(list.len() - 1)]
    }
}

fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// Two soft hills and valleys between 0 and 1, for borders that shouldn't be ruler-straight.
#[derive(Debug, Clone)]
pub struct Drift(Vec<[f32; 2]>);

/// The pattern repeats after this many hills, far enough for nobody to see it.
const HILLS: usize = 64;

impl Drift {
    /// The hills of one name.
    pub fn new(name: &str) -> Drift {
        let mut dice = Dice::new(name);
        Drift(
            (0..HILLS * HILLS)
                .map(|_| [dice.roll(), dice.roll()])
                .collect(),
        )
    }

    /// The two heights at a spot; `size` is how far apart the hills are.
    pub fn at(&self, x: f32, y: f32, size: f32) -> [f32; 2] {
        let (x, y) = (x / size, y / size);
        let (x0, y0) = (x.floor(), y.floor());
        let ease = |t: f32| t * t * (3.0 - 2.0 * t);
        let (u, v) = (ease(x - x0), ease(y - y0));
        let wrap = |n: f32| (n as i64).rem_euclid(HILLS as i64) as usize;
        let (i, j) = (wrap(x0), wrap(y0));
        let (i1, j1) = ((i + 1) % HILLS, (j + 1) % HILLS);
        let four = [(i, j), (i1, j), (i, j1), (i1, j1)].map(|(i, j)| self.0[j * HILLS + i]);
        [0, 1].map(|n| {
            let top = four[0][n] * (1.0 - u) + four[1][n] * u;
            let low = four[2][n] * (1.0 - u) + four[3][n] * u;
            top * (1.0 - v) + low * v
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_always_throws_the_same() {
        let throw = |n: &str| {
            let mut d = Dice::new(n);
            [d.roll(), d.roll(), d.roll()]
        };
        assert_eq!(
            throw("cocona-island/house-1"),
            throw("cocona-island/house-1")
        );
        assert_ne!(
            throw("cocona-island/house-1"),
            throw("cocona-island/house-2")
        );
    }

    #[test]
    fn rolls_are_even_and_below_one() {
        let mut d = Dice::new("even");
        let rolls: Vec<f32> = (0..10_000).map(|_| d.roll()).collect();
        let mean = rolls.iter().sum::<f32>() / 10_000.0;
        assert!((mean - 0.5).abs() < 0.02, "{mean}");
        assert!(rolls.iter().all(|r| (0.0..1.0).contains(r)));
    }

    #[test]
    fn drift_is_smooth() {
        let d = Drift::new("hills");
        for i in 0..500 {
            let x = i as f32 * 0.7;
            let (a, b) = (d.at(x, 3.0, 20.0), d.at(x + 0.1, 3.0, 20.0));
            assert!((a[0] - b[0]).abs() < 0.02 && (a[1] - b[1]).abs() < 0.02);
        }
    }
}
