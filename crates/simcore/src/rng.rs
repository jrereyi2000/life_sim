//! xoshiro128**, a small and fast generator. State is four u32 so it survives JSON.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rng([u32; 4]);

impl Rng {
    pub fn new(seed: u64) -> Self {
        let mut z = seed;
        let mut next = || {
            z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut x = z;
            x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            x ^ (x >> 31)
        };
        let (a, b) = (next(), next());
        Rng([a as u32 | 1, (a >> 32) as u32, b as u32, (b >> 32) as u32])
    }
    pub fn u32(&mut self) -> u32 {
        let s = &mut self.0;
        let r = s[1].wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = s[1] << 9;
        s[2] ^= s[0];
        s[3] ^= s[1];
        s[1] ^= s[2];
        s[0] ^= s[3];
        s[2] ^= t;
        s[3] = s[3].rotate_left(11);
        r
    }
    /// 0 <= x < 1
    pub fn f(&mut self) -> f32 {
        (self.u32() >> 8) as f32 / 16_777_216.0
    }
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.f()
    }
    /// 0 <= n < max (0 when max is 0)
    pub fn below(&mut self, max: usize) -> usize {
        if max == 0 {
            return 0;
        }
        ((self.u32() as u64 * max as u64) >> 32) as usize
    }
    pub fn chance(&mut self, p: f32) -> bool {
        self.f() < p
    }
    pub fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = self.below(i + 1);
            v.swap(i, j);
        }
    }
    pub fn pick<'a, T>(&mut self, v: &'a [T]) -> Option<&'a T> {
        if v.is_empty() {
            None
        } else {
            Some(&v[self.below(v.len())])
        }
    }
    /// Index chosen in proportion to its weight.
    pub fn weighted(&mut self, w: &[f32]) -> Option<usize> {
        let total: f32 = w.iter().sum();
        if total <= 0.0 {
            return None;
        }
        let mut r = self.f() * total;
        for (i, x) in w.iter().enumerate() {
            r -= x;
            if r < 0.0 && *x > 0.0 {
                return Some(i);
            }
        }
        w.iter().rposition(|x| *x > 0.0)
    }
}
