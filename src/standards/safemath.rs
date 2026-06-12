//! SafeMath & Common Math Helpers
//!
//! This module provides safe math operations (`safe_add`, `safe_sub`, `safe_mul`, `safe_div`, etc.)
//! for integer types (especially `u128` and `u64`) that prevent overflow, underflow, or division by zero.
//! If an invalid condition occurs, the function will panic to abort smart contract execution (revert).

/// Trait for safe math operations that panic if overflow, underflow, or division by zero occurs.
pub trait SafeMath: Sized {
    /// Add two numbers with overflow protection.
    fn safe_add(self, other: Self) -> Self;

    /// Subtract two numbers with underflow protection.
    fn safe_sub(self, other: Self) -> Self;

    /// Multiply two numbers with overflow protection.
    fn safe_mul(self, other: Self) -> Self;

    /// Divide two numbers with division by zero protection.
    fn safe_div(self, other: Self) -> Self;

    /// Calculate remainder with division by zero protection.
    fn safe_mod(self, other: Self) -> Self;

    /// Calculate exponentiation (self raised to exp) with overflow protection.
    fn safe_pow(self, exp: u32) -> Self;
}

macro_rules! impl_safe_math {
    ($($t:ty),*) => {
        $(
            impl SafeMath for $t {
                #[inline]
                fn safe_add(self, other: Self) -> Self {
                    self.checked_add(other).expect("SafeMath: addition overflow")
                }

                #[inline]
                fn safe_sub(self, other: Self) -> Self {
                    self.checked_sub(other).expect("SafeMath: subtraction underflow")
                }

                #[inline]
                fn safe_mul(self, other: Self) -> Self {
                    self.checked_mul(other).expect("SafeMath: multiplication overflow")
                }

                #[inline]
                fn safe_div(self, other: Self) -> Self {
                    self.checked_div(other).expect("SafeMath: division by zero")
                }

                #[inline]
                fn safe_mod(self, other: Self) -> Self {
                    self.checked_rem(other).expect("SafeMath: modulo division by zero")
                }

                #[inline]
                fn safe_pow(self, exp: u32) -> Self {
                    self.checked_pow(exp).expect("SafeMath: exponentiation overflow")
                }
            }
        )*
    };
}

impl_safe_math!(u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize);

/// Perform scaled multiplication and division `(val * nom) / denom` with intermediate overflow protection.
#[inline]
pub fn safe_mul_div(val: u128, nom: u128, denom: u128) -> u128 {
    assert!(denom != 0, "SafeMath: division by zero in mul_div");
    let prod = val.checked_mul(nom).expect("SafeMath: intermediate multiplication overflow in mul_div");
    prod / denom
}

/// Calculate percentage based on Basis Points (1 bps = 0.01% or 100% = 10,000 bps).
/// Formula: `(value * bps) / 10_000`
#[inline]
pub fn safe_percentage(value: u128, bps: u128) -> u128 {
    safe_mul_div(value, bps, 10_000)
}

/// Calculate average of two `u128` numbers without overflow risk.
#[inline]
pub fn safe_average_u128(a: u128, b: u128) -> u128 {
    (a & b) + ((a ^ b) >> 1)
}

/// Calculate average of two `u64` numbers without overflow risk.
#[inline]
pub fn safe_average_u64(a: u64, b: u64) -> u64 {
    (a & b) + ((a ^ b) >> 1)
}

/// Returns the smaller of two `u128` numbers.
#[inline]
pub fn min_u128(a: u128, b: u128) -> u128 {
    if a < b { a } else { b }
}

/// Returns the larger of two `u128` numbers.
#[inline]
pub fn max_u128(a: u128, b: u128) -> u128 {
    if a > b { a } else { b }
}

/// Returns the smaller of two `u64` numbers.
#[inline]
pub fn min_u64(a: u64, b: u64) -> u64 {
    if a < b { a } else { b }
}

/// Returns the larger of two `u64` numbers.
#[inline]
pub fn max_u64(a: u64, b: u64) -> u64 {
    if a > b { a } else { b }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_safe_add() {
        assert_eq!(100u64.safe_add(50), 150);
        assert_eq!(u128::MAX.safe_sub(100).safe_add(100), u128::MAX);
    }

    #[test]
    #[should_panic(expected = "SafeMath: addition overflow")]
    fn test_safe_add_overflow() {
        u128::MAX.safe_add(1);
    }

    #[test]
    fn test_safe_sub() {
        assert_eq!(100u64.safe_sub(50), 50);
    }

    #[test]
    #[should_panic(expected = "SafeMath: subtraction underflow")]
    fn test_safe_sub_underflow() {
        0u64.safe_sub(1);
    }

    #[test]
    fn test_safe_mul() {
        assert_eq!(10u64.safe_mul(5), 50);
    }

    #[test]
    #[should_panic(expected = "SafeMath: multiplication overflow")]
    fn test_safe_mul_overflow() {
        u64::MAX.safe_mul(2);
    }

    #[test]
    fn test_safe_div() {
        assert_eq!(100u64.safe_div(4), 25);
    }

    #[test]
    #[should_panic(expected = "SafeMath: division by zero")]
    fn test_safe_div_by_zero() {
        100u64.safe_div(0);
    }

    #[test]
    fn test_safe_mod() {
        assert_eq!(10u64.safe_mod(3), 1);
    }

    #[test]
    #[should_panic(expected = "SafeMath: modulo division by zero")]
    fn test_safe_mod_by_zero() {
        10u64.safe_mod(0);
    }

    #[test]
    fn test_safe_pow() {
        assert_eq!(2u64.safe_pow(10), 1024);
    }

    #[test]
    #[should_panic(expected = "SafeMath: exponentiation overflow")]
    fn test_safe_pow_overflow() {
        u64::MAX.safe_pow(2);
    }

    #[test]
    fn test_mul_div_and_percentage() {
        assert_eq!(safe_mul_div(100, 50, 2), 2500);
        assert_eq!(safe_percentage(1000, 250), 25); // 2.5% of 1000 = 25
    }

    #[test]
    fn test_averages() {
        assert_eq!(safe_average_u128(10, 20), 15);
        assert_eq!(safe_average_u128(u128::MAX, u128::MAX - 2), u128::MAX - 1);
        assert_eq!(safe_average_u64(10, 20), 15);
        assert_eq!(safe_average_u64(u64::MAX, u64::MAX - 2), u64::MAX - 1);
    }

    #[test]
    fn test_min_max() {
        assert_eq!(min_u128(10, 20), 10);
        assert_eq!(max_u128(10, 20), 20);
        assert_eq!(min_u64(10, 20), 10);
        assert_eq!(max_u64(10, 20), 20);
    }
}
