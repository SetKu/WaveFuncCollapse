/// SplitMix64.
///
/// Kept in the crate so that a seed means the same thing in every release.
#[derive(Clone, Debug)]
pub(crate) struct SplitMix64(u64);

impl SplitMix64 {
    pub fn new(seed: u64) -> Self {
        SplitMix64(seed)
    }

    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform in `[0, 1)`.
    pub fn unit(&mut self) -> f64 {
        // Discard 11 of our 64 bits (now at 53).
        // Finally, divide by 2^53 to get the number
        // as a fraction of its max value less 1.
        //
        // To be clear, the max value of a u53 is 2^53 - 1.
        // Thus, for some random x in { 0, 1, ..., 2^53 - 1 },
        // we return 0 <= x / 2^53 < 1.
        //
        // We use 53 as a f64's 52-bit mantissa has 53 bits of
        // precision.
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Uniform in `0..limit`, to within `limit / 2^64`.
    pub fn below(&mut self, limit: usize) -> usize {
        // We need to expand to u128 to avoid an overflow.
        ((u128::from(self.next()) * limit as u128) >> 64) as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_the_published_sequence() {
        let mut random = SplitMix64::new(0);
        assert_eq!(random.next(), 0xE220_A839_7B1D_CDAF);
        assert_eq!(random.next(), 0x6E78_9E6A_A1B9_65F4);
        assert_eq!(random.next(), 0x06C4_5D18_8009_454F);
    }
}
