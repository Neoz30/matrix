use std::ops::{Add, Sub, Mul, Div};
use std::cmp::{Ord, Ordering};
use std::fmt;
use crate::complex::{Conjugate, Modulus};
use crate::scalar::Scalar;
use crate::num_traits::{Zero, One};

#[derive(Copy, Clone)]
pub struct Fraction {
	pub n: i64,
	pub d: i64
}

fn pgcd(mut a: i64, mut b: i64) -> i64 {
	a = a.abs();
	b = b.abs();
	while b != 0 {
		let t = b;
		b = a % b;
		a = t;
	}
	return a;
}

impl Fraction {
	fn simplify(&mut self) {
		let gcd: i64 = pgcd(self.n, self.d);
		self.n /= gcd;
		self.d /= gcd;
		if self.d < 0 {
			self.n = -self.n;
			self.d = -self.d;
		}
	}
}

impl Add for Fraction {
	type Output = Self;
	fn add(self, other: Self) -> Self {
		let mut f = Fraction {
			n: self.n * other.d + other.n * self.d,
			d: self.d * other.d
		};
		f.simplify();
		return f;
	}
}

impl Sub for Fraction {
	type Output = Self;
	fn sub(self, other: Self) -> Self {
		let mut f = Fraction {
			n: self.n * other.d - other.n * self.d,
			d: self.d * other.d
		};
		f.simplify();
		return f;
	}
}

impl Mul for Fraction {
	type Output = Self;
	fn mul(self, other: Self) -> Self {
		let mut f = Fraction {
			n: self.n * other.n,
			d: self.d * other.d
		};
		f.simplify();
		return f;
	}
}

impl Mul<f64> for Fraction {
	type Output = Self;
	fn mul(self, other: f64) -> Self {
		let mut f = Fraction{
			n: (self.n as f64 * other) as i64,
			d: self.d
		};
		f.simplify();
		return f;
	}
}

impl Div for Fraction {
	type Output = Self;
	fn div(self, other: Self) -> Self {
		let mut f: Fraction = Fraction {
			n: self.n * other.d,
			d: self.d * other.n
		};
		f.simplify();
		return f;
	}
}

impl std::cmp::PartialEq for Fraction {
	fn eq(&self, other: &Self) -> bool {
		return self.n * other.d == other.n * self.d;
	}
	fn ne(&self, other: &Self) -> bool {
		return !(self == other);
	}
}

impl std::cmp::Eq for Fraction {}

impl std::cmp::PartialOrd for Fraction {
	fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
		return Some(self.cmp(other));
	}

	fn lt(&self, other: &Self) -> bool {
		return self.n * other.d < other.n * self.d;
	}
	fn le(&self, other: &Self) -> bool {
		return self.n * other.d <= other.n * self.d;
	}
	fn gt(&self, other: &Self) -> bool {
		return self.n * other.d > other.n * self.d;
	}
	fn ge(&self, other: &Self) -> bool {
		return self.n * other.d >= other.n * self.d;
	}
}

impl Ord for Fraction {
	fn cmp(&self, other: &Self) -> Ordering {
		if self < other {
			return Ordering::Less;
		}
		if self > other {
			return Ordering::Greater;
		}
		return Ordering::Equal;
	}
	fn max(self, other: Self) -> Self {
		let mut f = other;
		if f < self {
			f = self;
		}
		return f;
	}
	fn min(self, other: Self) -> Self {
		let mut f = other;
		if f > self {
			f = self;
		}
		return f;
	}
	fn clamp(self, min: Self, max: Self) -> Self {
		return min.min(max.max(self));
	}
}

impl fmt::Display for Fraction {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		return write!(f, "{}/{}", self.n, self.d);
	}
}

impl Zero for Fraction {
	fn zero() -> Self {
		return Fraction{n: 0, d: 1};
	}
	fn is_zero(&self) -> bool {
		return *self == Self::zero();
	}
}

impl One for Fraction {
	fn one() -> Self {
		return Fraction{n: 1, d: 1};
	}
	fn is_one(&self) -> bool {
		return *self == Self::one();
	}
}

impl Conjugate for Fraction {
	fn conjugate(self) -> Self {
		return self;
	}
}

impl Modulus for Fraction {
	fn modulus(self) -> f64 {
		return (self.n / self.d) as f64;
	}
}

impl Scalar for Fraction {}
