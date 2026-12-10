use core::cmp::Ordering;

/// A pair of machine words used only while evaluating exact fixed-point operations.
#[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
pub(crate) struct Wide {
    pub hi: u64,
    pub lo: u64,
}

impl Wide {
    pub const fn from_u64(lo: u64) -> Self {
        Self { hi: 0, lo }
    }

    pub fn mul(a: u64, b: u64) -> Self {
        let mask = u32::MAX as u64;
        let (a0, a1) = (a & mask, a >> 32);
        let (b0, b1) = (b & mask, b >> 32);
        let p00 = a0 * b0;
        let p01 = a0 * b1;
        let p10 = a1 * b0;
        let middle = (p00 >> 32) + (p01 & mask) + (p10 & mask);
        Self {
            hi: a1 * b1 + (p01 >> 32) + (p10 >> 32) + (middle >> 32),
            lo: (middle << 32) | (p00 & mask),
        }
    }

    pub fn sub(self, other: Self) -> Self {
        let (lo, borrow) = self.lo.overflowing_sub(other.lo);
        Self {
            hi: self.hi - other.hi - u64::from(borrow),
            lo,
        }
    }

    pub fn add(self, other: Self) -> Self {
        let (lo, carry) = self.lo.overflowing_add(other.lo);
        Self {
            hi: self.hi + other.hi + u64::from(carry),
            lo,
        }
    }

    pub fn saturating_add(self, other: Self) -> Self {
        let (lo, carry_lo) = self.lo.overflowing_add(other.lo);
        let (hi, carry_hi) = self.hi.overflowing_add(other.hi);
        let (hi, carry_extra) = hi.overflowing_add(u64::from(carry_lo));
        if carry_hi || carry_extra {
            Self { hi: u64::MAX, lo: u64::MAX }
        } else {
            Self { hi, lo }
        }
    }

    /// Returns the low word and whether the quotient needs more than one word.
    pub fn div_u64(self, divisor: u64) -> (u64, bool) {
        assert!(divisor != 0);
        let mut remainder = 0u64;
        let mut quotient = 0u64;
        let mut overflow = false;
        for bit in (0..128).rev() {
            let incoming = if bit >= 64 {
                (self.hi >> (bit - 64)) & 1
            } else {
                (self.lo >> bit) & 1
            };
            let carry = remainder >> 63;
            remainder = (remainder << 1) | incoming;
            if carry != 0 || remainder >= divisor {
                remainder = remainder.wrapping_sub(divisor);
                if bit >= 64 {
                    overflow = true;
                } else {
                    quotient |= 1 << bit;
                }
            }
        }
        (quotient, overflow)
    }

    pub fn rounded_sqrt(self) -> u64 {
        let mut low = 0u64;
        let mut high = u64::MAX;
        while low < high {
            let middle = low + (high - low) / 2 + (high - low) % 2;
            if Self::mul(middle, middle) <= self {
                low = middle;
            } else {
                high = middle - 1;
            }
        }
        let square = Self::mul(low, low);
        let distance = self.sub(square);
        if distance.cmp(&Self::from_u64(low)) == Ordering::Greater {
            low.saturating_add(1)
        } else {
            low
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct SignedWide {
    pub magnitude: Wide,
    pub negative: bool,
}

impl SignedWide {
    pub fn from_i64(value: i64) -> Self {
        Self {
            magnitude: Wide::from_u64(value.unsigned_abs()),
            negative: value < 0,
        }
    }

    pub fn add(self, rhs: Self) -> Self {
        if self.negative == rhs.negative {
            Self {
                magnitude: self.magnitude.add(rhs.magnitude),
                negative: self.negative,
            }
        } else if self.magnitude >= rhs.magnitude {
            Self {
                magnitude: self.magnitude.sub(rhs.magnitude),
                negative: self.negative,
            }
        } else {
            Self {
                magnitude: rhs.magnitude.sub(self.magnitude),
                negative: rhs.negative,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Wide;

    #[test]
    fn full_word_product_and_quotient() {
        let product = Wide::mul(u64::MAX, u64::MAX);
        assert_eq!((product.hi, product.lo), (u64::MAX - 1, 1));
        assert_eq!(product.div_u64(u64::MAX), (u64::MAX, false));
        assert_eq!(product.div_u64(1), (1, true));
        assert_eq!(product.rounded_sqrt(), u64::MAX);
    }

    #[test]
    fn square_root_rounds_to_nearest() {
        assert_eq!(Wide::from_u64(81).rounded_sqrt(), 9);
        assert_eq!(Wide::from_u64(90).rounded_sqrt(), 9);
        assert_eq!(Wide::from_u64(91).rounded_sqrt(), 10);
    }
}
