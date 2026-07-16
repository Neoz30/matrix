use std::ops::Index;
use std::marker::Copy;
use std::fmt;
use std::ops::{Add, Sub, Mul};
use scalar::Scalar;

#[derive(Copy, Clone)]
pub struct Matrix<K, const N: usize, const M: usize> {
	mat: [[K; M]; N]
}

impl<K: Scalar, const N: usize, const M: usize>
fmt::Display for Matrix<K, N, M> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		let mut r: fmt::Result = writeln!(f, "Matrix");
		for n in 0..N {
			r = write!(f, "|");
			if r.is_err() {return r;}
			for m in 0..M - 1 {
				r = write!(f, "{} ", self.mat[n][m]);
				if r.is_err() {return r;}
			}
			if M > 0 {
				r = write!(f, "{}", self.mat[n][M - 1]);
				if r.is_err() {return r;}
			}
			r = writeln!(f, "|");
			if r.is_err() {return r;}
		}
		return r;
	}
}

impl<K: Scalar, const N: usize, const M: usize>
From<[[K; M]; N]> for Matrix<K, N, M> {
	fn from(item: [[K; M]; N]) -> Self {
		return Matrix {mat: item};
	}
}

impl<K: Scalar, const N: usize, const M: usize> Add for Matrix<K, N, M> {
	type Output = Self;
	fn add(self, other: Self) -> Self {	
		let mut r = self.mat;
		for n in 0..N {
			for m in 0..M {
				r[n][m] = r[n][m] + other.mat[n][m];
			}
		}
		return Matrix::from(r);
	}
}

impl<K: Scalar, const N: usize, const M: usize> Sub for Matrix<K, N, M> {
	type Output = Self;
	fn sub(self, other: Self) -> Self {
		let mut r = self.mat;
		for n in 0..N {
			for m in 0..M {
				r[n][m] = r[n][m] - other.mat[n][m];
			}
		}
		return Matrix::from(r);
	}
}

impl<K: Scalar, const N: usize, const M: usize> Mul<K> for Matrix<K, N, M> {
	type Output = Self;
	fn mul(self, s: K) -> Self {
		let mut r = self.mat;
		for n in 0..N {
			for m in 0..M {
				r[n][m] = r[n][m] * s;
			}
		}
		return Matrix::from(r);
	}
}
impl<K: Scalar, const N: usize, const M: usize, const P: usize>
Mul<Matrix<K, M, P>> for Matrix<K, N, M> {
	type Output = Matrix<K, N, P>;
	fn mul(self, other: Matrix<K, M, P>) -> Matrix<K, N, P> {
		let mut r = [[self.mat[0][0]; P]; N];
		for n in 0..N {
			for p in 0..P {
				r[n][p] = self.mat[n][0] * other.mat[0][p];
				for m in 1..M {
					r[n][p] = r[n][p] + self.mat[n][m] * other.mat[m][p];
				}
			}	
		}
		return Matrix::from(r);
	}
}

impl<K, const N: usize, const M: usize> Index<usize> for Matrix<K, N, M> {
	type Output = [K; M];
	fn index(&self, i: usize) -> &[K; M] {
		return &self.mat[i];
	}
}
