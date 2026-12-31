/// Implements a fast 64-bit WyRand generator for hot-loop Monte Carlo sampling.
#[derive(Debug, Clone, Copy)]
pub struct WyRand {
    state: u64,
}

impl WyRand {
    /// Creates a generator seeded from any 64-bit value.
    #[inline]
    pub const fn new(seed: u64) -> Self {
        Self {
            state: seed ^ 0x9e37_79b9_7f4a_7c15,
        }
    }

    /// Returns the next pseudorandom 64-bit unsigned integer.
    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0xa076_1d64_78bd_642f);
        let wide =
            u128::from(self.state).wrapping_mul(u128::from(self.state ^ 0xe703_7ed1_a0b4_28db));
        ((wide >> 64) ^ wide) as u64
    }

    /// Returns a uniform float in `[0.0, 1.0)`.
    #[inline]
    pub fn next_f32(&mut self) -> f32 {
        let bits = (self.next_u64() >> 40) as u32;
        (bits as f32) * (1.0 / 16_777_216.0)
    }

    /// Returns a branchless Irwin-Hall approximation to a standard normal `N(0, 1)`.
    /// Sums six 10-bit uniform samples packed in one `u64` and scales to unit variance.
    #[inline]
    pub fn next_normal(&mut self) -> f32 {
        let r = self.next_u64();
        let u0 = (r & 0x3ff) as i32;
        let u1 = ((r >> 10) & 0x3ff) as i32;
        let u2 = ((r >> 20) & 0x3ff) as i32;
        let u3 = ((r >> 30) & 0x3ff) as i32;
        let u4 = ((r >> 40) & 0x3ff) as i32;
        let u5 = ((r >> 50) & 0x3ff) as i32;
        // Mean of 6 * U[0, 1023] is 3069; variance is 6 * (1024^2 - 1) / 12 = 524287.5; std = 724.077.
        let sum = (u0 + u1 + u2 + u3 + u4 + u5 - 3069) as f32;
        sum * 0.001_381_068_7
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn irwin_hall_normal_has_near_zero_mean_and_unit_variance() {
        let mut rng = WyRand::new(42);
        let n = 100_000;
        let mut sum = 0.0f64;
        let mut sum_sq = 0.0f64;
        for _ in 0..n {
            let x = f64::from(rng.next_normal());
            sum += x;
            sum_sq += x * x;
        }
        let mean = sum / f64::from(n);
        let var = (sum_sq / f64::from(n)) - mean * mean;
        assert!(mean.abs() < 0.02, "mean was {mean}");
        assert!((var - 1.0).abs() < 0.03, "var was {var}");
    }
}
