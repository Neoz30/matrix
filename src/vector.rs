use std::ops::Index;
use std::marker::Copy;
use std::fmt;
use std::ops::{Add, Sub, Mul};
use crate::scalar::Scalar;
use crate::complex::Conjugate;
use crate::complex::Modulus;

#[derive(Copy, Clone)]
pub struct Vector<K, const N: usize> {
	vec: [K; N]
}

impl<K: Scalar + fmt::Display, const N: usize> fmt::Display for Vector<K, N> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		let mut r = writeln!(f, "Vector");
		for i in 1..N {
			r = writeln!(f, "|{}|", self.vec[i - 1]);
			if r.is_err() {return r;}
		}
		if N > 0 {
			r = writeln!(f, "|{}|", self.vec[N - 1]);
			if r.is_err() {return r;}
		}
		return r;
	}
}

impl<K: Scalar, const N: usize> From<[K; N]> for Vector<K, N> {
	fn from(item: [K; N]) -> Self {
		return Vector {vec: item};
	}
}

impl<K: Scalar, const N: usize> Add for Vector<K, N> {
	type Output = Self;
	fn add(self, other: Self) -> Self {
		let mut v = self.vec;
		for i in 0..N {
			v[i] = v[i] + other.vec[i];
		}
		return Vector::from(v);
	}
}

impl<K: Scalar, const N: usize> Sub for Vector<K, N> {
	type Output = Self;
	fn sub(self, other: Self) -> Self {
		let mut v = self.vec;
		for i in 0..N {
			v[i] = v[i] - other.vec[i];
		}
		return Vector::from(v);
	}
}

impl<K: Scalar, const N: usize> Mul<K> for Vector<K, N> {
	type Output = Self;
	fn mul(self, s: K) -> Self {
		let mut v = self.vec;
		for i in 0..N {
			v[i] = v[i] * s;
		}
		return Vector::from(v);
	}
}

impl<K: Scalar, const N: usize> Index<usize> for Vector<K, N> {
	type Output = K;
	fn index(&self, i: usize) -> &K {
		return &self.vec[i];
	}
}

impl<K: Scalar + Conjugate, const N: usize> Vector<K, N> {
	pub fn dot(self, other: Self) -> K {
		let mut sum: K = K::zero();
		for i in 0..N {
			sum = sum + self.vec[i] * other[i].conjugate();
		}
		return sum;
	}
}

impl<K: Scalar + Modulus, const N: usize> Vector<K, N> {
	pub fn norm_1(self) -> f64 {
		let mut len = 0.0;
		for i in 0..N {
			len = len + self.vec[i].modulus();
		}
		return len;
	}

	pub fn norm(self) -> f64 {
		let mut len = 0.0;
		for i in 0..N {
			let v = self.vec[i].modulus();
			len = len + v * v;
		}
		return len.powf(0.5);
	}

	pub fn norm_inf(self) -> f64 {
		let mut len = 0.0;
		for i in 0..N {
			let m = self.vec[i].modulus();
			if len < m {
				len = m;
			}
		}
		return len;
	}
}

pub fn linear_combination<K: Scalar, const N: usize, const M: usize>
(u: &[Vector<K, M>; N], coefs: &[K; N]) -> Vector<K, M> {
	let mut v = [K::zero(); M];
	for n in 0..N {
		for m in 0..M {
			v[m] = v[m] + coefs[n] * u[n][m];
		}
	}
	return Vector::from(v);
}

pub fn angle_cos<K: Scalar + Conjugate + Modulus, const N: usize>
(a: &Vector<K, N>, b: &Vector<K, N>) -> f64 {
	return a.dot(*b).modulus() / (a.norm() * b.norm());
}

pub fn cross_product<K: Scalar>
(a: &Vector<K, 3>, b: &Vector<K, 3>)
 -> Vector<K, 3> {
	return Vector::from([
		a[1] * b[2] - a[2] * b[1],
		a[2] * b[0] - a[0] * b[2],
		a[0] * b[1] - a[1] * b[0]
	]);
}
