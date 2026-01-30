use std::{
    fmt::{Debug, Display, Formatter},
    i32,
    ops::{Add, AddAssign, Div, Mul, Neg, Rem, Sub},
    str::FromStr,
};

use num_bigint::BigInt;
use num_traits::{Float, Signed, ToPrimitive};

use crate::lib::traits::{Lerp, Sqrt};

const SCALE_FACTOR: u32 = 1_000_000_000;

#[derive(Clone, PartialEq, PartialOrd, Default)]
pub struct BigFixed {
    int: BigInt,
}

impl BigFixed {
    pub const ZERO: Self = BigFixed { int: BigInt::ZERO };

    pub fn sqrt(&self) -> BigFixed {
        let target = &self.int * BigInt::from(SCALE_FACTOR as u64);

        let mut result = target.abs().sqrt();

        if target.is_negative() {
            result = -result
        }

        BigFixed { int: result }
    }

    pub fn abs(&self) -> BigFixed {
        BigFixed {
            int: self.int.abs(),
        }
    }
}

impl Sqrt for BigFixed {
    fn sqrt(&self) -> Self {
        BigFixed {
            int: self.int.sqrt(),
        }
    }
}

impl FromStr for BigFixed {
    type Err = ();

    fn from_str(source: &str) -> Result<Self, Self::Err> {
        let source = source.trim();
        if source.is_empty() {
            return Err(());
        }

        let scale_digits = SCALE_FACTOR.to_string().len() - 1;

        let dot_pos = source.rfind('.').map(|p| source.len() - p - 1).unwrap_or(0);

        let mut int = BigInt::from_str(&source.replace(".", "")).map_err(|_| ())?;

        if dot_pos < scale_digits {
            int *= BigInt::from(10u32).pow((scale_digits - dot_pos) as u32);
        } else if dot_pos > scale_digits {
            int /= BigInt::from(10u32).pow((dot_pos - scale_digits) as u32);
        }

        Ok(BigFixed { int })
    }
}

impl Lerp for BigFixed {
    fn lerp(&self, rhs: &Self, t: f32) -> Self {
        if t <= 0.0 {
            return self.clone();
        };

        if t >= 1.0 {
            return rhs.clone();
        };

        self + &(&BigFixed::from(t) * &(rhs - self))
    }
}

impl Display for BigFixed {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        <BigFixed as Debug>::fmt(self, f)
    }
}

impl Debug for BigFixed {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let width = SCALE_FACTOR.to_string().len() - 1;
        let int = self.int.to_string();

        let len = int.len();

        let (whole, frac_src) = if len > width {
            let (left, right) = int.split_at(len - width);
            (left.to_string(), right.to_string())
        } else {
            ("0".to_string(), int)
        };

        let frac = format!("{:0>width$}", frac_src, width = width);
        let mut frac = frac.trim_end_matches('0');

        if frac.is_empty() {
            frac = "0"
        }

        write!(f, "{}.{}", whole, frac)
    }
}

impl From<f32> for BigFixed {
    fn from(value: f32) -> Self {
        BigFixed {
            int: BigInt::from((value as f64 * SCALE_FACTOR as f64) as i64),
        }
    }
}

impl From<i32> for BigFixed {
    fn from(value: i32) -> Self {
        BigFixed {
            int: BigInt::from(value as i64 * SCALE_FACTOR as i64),
        }
    }
}

impl From<i128> for BigFixed {
    fn from(value: i128) -> Self {
        BigFixed {
            int: BigInt::from(value as i128 * SCALE_FACTOR as i128),
        }
    }
}

impl Add for &BigFixed {
    type Output = BigFixed;

    fn add(self, rhs: Self) -> Self::Output {
        BigFixed {
            int: &self.int + &rhs.int,
        }
    }
}

impl Add for BigFixed {
    type Output = BigFixed;

    fn add(self, rhs: Self) -> Self::Output {
        BigFixed {
            int: &self.int + &rhs.int,
        }
    }
}

impl AddAssign for BigFixed {
    fn add_assign(&mut self, rhs: Self) {
        self.int += rhs.int;
    }
}

impl Sub for &BigFixed {
    type Output = BigFixed;

    fn sub(self, rhs: Self) -> Self::Output {
        BigFixed {
            int: &self.int - &rhs.int,
        }
    }
}

impl Sub for BigFixed {
    type Output = BigFixed;

    fn sub(self, rhs: Self) -> Self::Output {
        BigFixed {
            int: &self.int - &rhs.int,
        }
    }
}

impl Neg for &BigFixed {
    type Output = BigFixed;

    fn neg(self) -> Self::Output {
        BigFixed { int: -&self.int }
    }
}

impl Neg for BigFixed {
    type Output = BigFixed;

    fn neg(self) -> Self::Output {
        BigFixed { int: -&self.int }
    }
}

impl Mul for &BigFixed {
    type Output = BigFixed;

    fn mul(self, rhs: Self) -> Self::Output {
        BigFixed {
            int: &self.int * &rhs.int / BigInt::from(SCALE_FACTOR),
        }
    }
}

impl Mul for BigFixed {
    type Output = BigFixed;

    fn mul(self, rhs: Self) -> Self::Output {
        BigFixed {
            int: &self.int * &rhs.int / BigInt::from(SCALE_FACTOR),
        }
    }
}

impl Div for &BigFixed {
    type Output = BigFixed;

    fn div(self, rhs: Self) -> Self::Output {
        BigFixed {
            int: &self.int / &rhs.int,
        }
    }
}

impl Div for BigFixed {
    type Output = BigFixed;

    fn div(self, rhs: Self) -> Self::Output {
        BigFixed {
            int: &self.int / &rhs.int,
        }
    }
}

impl Rem for &BigFixed {
    type Output = BigFixed;

    fn rem(self, rhs: Self) -> Self::Output {
        BigFixed {
            int: &self.int % &rhs.int,
        }
    }
}

impl Rem for BigFixed {
    type Output = BigFixed;

    fn rem(self, rhs: Self) -> Self::Output {
        BigFixed {
            int: &self.int % &rhs.int,
        }
    }
}

impl From<BigFixed> for f32 {
    fn from(value: BigFixed) -> Self {
        let int = value.int.to_f64();

        let Some(int) = int else {
            if value.int.is_negative() {
                return f32::NEG_INFINITY;
            }

            return f32::INFINITY;
        };

        (int / SCALE_FACTOR as f64) as f32
    }
}

impl From<BigFixed> for i32 {
    fn from(value: BigFixed) -> Self {
        let int = value.int.to_i64();

        let Some(int) = int else {
            if value.int.is_negative() {
                return i32::MIN;
            }

            return i32::MAX;
        };

        (int / SCALE_FACTOR as i64) as i32
    }
}

impl From<BigFixed> for i128 {
    fn from(value: BigFixed) -> Self {
        let int = value.int.to_i128();

        let Some(int) = int else {
            if value.int.is_negative() {
                return i128::MIN;
            }

            return i128::MAX;
        };

        int / SCALE_FACTOR as i128
    }
}
