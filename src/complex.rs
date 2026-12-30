use std::ops::{Add, Sub, Mul, Div};
use std::cmp::PartialEq;
use num_traits::{Zero, One};
use std::fmt;
use crate::scalar::Scalar;

#[derive(Copy, Clone, PartialEq)]
pub struct Complex {
	pub r: f64,
	pub i: f64
}

impl Add for Complex {
	type Output = Self;
	fn add(self, other: Self) -> Self {
		return Complex{r: self.r + other.r, i: self.i + other.i};
	}
}

impl Sub for Complex {
	type Output = Self;
	fn sub(self, other: Self) -> Self {
		return Complex{r: self.r - other.r, i: self.i - other.i};
	}
}

impl Mul for Complex {
	type Output = Self;
	fn mul(self, other: Self) -> Self {
		return Complex{
			r: self.r * other.r - self.i * other.i,
			i: self.r * other.i + self.i * other.r
		};
	}
}

impl Mul<f64> for Complex {
	type Output = Self;
	fn mul(self, other: f64) -> Self {
		return Complex{
			r: self.r * other,
			i: self.i * other
		};
	}
}

impl Div for Complex {
	type Output = Self;
	fn div(self, other: Self) -> Self {
		let d = other.r * other.r + other.i * other.i;
		return Complex{
			r: (self.r * other.r + self.i * other.i) / d,
			i: (self.i * other.r - self.r * other.i) / d
		};
	}
}

impl fmt::Display for Complex {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		let mut plus = "";
		if self.i >= 0.0 {
			plus = "+";
		}
		return write!(f, "{}{}{}i", self.r, plus, self.i);
	}
}

impl Zero for Complex {
	fn zero() -> Self {
		return Complex{r: 0.0, i: 0.0};
	}
	fn is_zero(&self) -> bool {
		return *self == Self::zero();
	}
}

impl One for Complex {
	fn one() -> Self {
		return Complex{r: 1.0, i: 0.0};
	}
	fn is_one(&self) -> bool {
		return *self == Self::one();
	}
}

pub trait Conjugate {
	fn conjugate(self) -> Self;
}

impl Conjugate for f32 {
	fn conjugate(self) -> Self {
		return self;
	}
}

impl Conjugate for f64 {
	fn conjugate(self) -> Self {
		return self;
	}
}

impl Conjugate for i64 {
	fn conjugate(self) -> Self {
		return self;
	}
}

impl Conjugate for Complex {
	fn conjugate(self) -> Self {
		return Complex{r: self.r, i: -self.i};
	}
}

pub trait Modulus {
	fn modulus(self) -> f64;
}

impl Modulus for f32 {
	fn modulus(self) -> f64 {
		return self.abs() as f64;
	}
}

impl Modulus for f64 {
	fn modulus(self) -> f64 {
		return self.abs();
	}
}

impl Modulus for i32 {
	fn modulus(self) -> f64 {
		return (self as f64).abs();
	}
}

impl Modulus for i64 {
	fn modulus(self) -> f64 {
		return (self as f64).abs();
	}
}

impl Modulus for Complex {
	fn modulus(self) -> f64 {
		return (self.r * self.r + self.i * self.i).powf(0.5);
	}
}

impl Scalar for Complex {}
