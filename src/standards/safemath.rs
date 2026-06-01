//! SafeMath & Common Math Helpers
//!
//! Modul ini menyediakan operasi matematika aman (`safe_add`, `safe_sub`, `safe_mul`, `safe_div`, dll.)
//! untuk tipe data integer (terutama `u128` dan `u64`) yang mencegah overflow, underflow, atau pembagian dengan nol.
//! Jika terjadi kondisi tidak valid, fungsi akan memicu panic untuk membatalkan eksekusi kontrak pintar (revert).

/// Trait untuk operasi matematika aman yang melakukan panic jika terjadi overflow, underflow, atau pembagian dengan nol.
pub trait SafeMath: Sized {
    /// Menambahkan dua bilangan dengan proteksi terhadap overflow.
    fn safe_add(self, other: Self) -> Self;

    /// Mengurangkan dua bilangan dengan proteksi terhadap underflow.
    fn safe_sub(self, other: Self) -> Self;

    /// Mengalikan dua bilangan dengan proteksi terhadap overflow.
    fn safe_mul(self, other: Self) -> Self;

    /// Membagi dua bilangan dengan proteksi terhadap pembagian dengan nol.
    fn safe_div(self, other: Self) -> Self;

    /// Menghitung sisa hasil bagi dengan proteksi terhadap pembagian dengan nol.
    fn safe_mod(self, other: Self) -> Self;

    /// Menghitung eksponensial (self pangkat exp) dengan proteksi terhadap overflow.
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

/// Melakukan perkalian dan pembagian terukur `(val * nom) / denom` dengan proteksi overflow intermediate.
#[inline]
pub fn safe_mul_div(val: u128, nom: u128, denom: u128) -> u128 {
    assert!(denom != 0, "SafeMath: division by zero in mul_div");
    let prod = val.checked_mul(nom).expect("SafeMath: intermediate multiplication overflow in mul_div");
    prod / denom
}

/// Menghitung persentase berdasarkan Basis Points (1 bps = 0.01% atau 100% = 10.000 bps).
/// Rumus: `(value * bps) / 10_000`
#[inline]
pub fn safe_percentage(value: u128, bps: u128) -> u128 {
    safe_mul_div(value, bps, 10_000)
}

/// Menghitung nilai rata-rata dari dua bilangan `u128` tanpa resiko overflow.
#[inline]
pub fn safe_average_u128(a: u128, b: u128) -> u128 {
    (a & b) + ((a ^ b) >> 1)
}

/// Menghitung nilai rata-rata dari dua bilangan `u64` tanpa resiko overflow.
#[inline]
pub fn safe_average_u64(a: u64, b: u64) -> u64 {
    (a & b) + ((a ^ b) >> 1)
}

/// Mengembalikan nilai terkecil antara dua bilangan `u128`.
#[inline]
pub fn min_u128(a: u128, b: u128) -> u128 {
    if a < b { a } else { b }
}

/// Mengembalikan nilai terbesar antara dua bilangan `u128`.
#[inline]
pub fn max_u128(a: u128, b: u128) -> u128 {
    if a > b { a } else { b }
}

/// Mengembalikan nilai terkecil antara dua bilangan `u64`.
#[inline]
pub fn min_u64(a: u64, b: u64) -> u64 {
    if a < b { a } else { b }
}

/// Mengembalikan nilai terbesar antara dua bilangan `u64`.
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
        assert_eq!(safe_percentage(1000, 250), 25); // 2.5% dari 1000 = 25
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
