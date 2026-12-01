use std::ops::Index;
use std::marker::Copy;
use std::fmt;
use std::ops::{Add, Sub, Mul};
use crate::scalar::Scalar;
use crate::vector::Vector;

#[derive(Copy, Clone)]
pub struct Matrix<K, const N: usize, const M: usize> {
	mat: [[K; M]; N]
}

impl<K: Scalar + fmt::Display, const N: usize, const M: usize>
fmt::Display for Matrix<K, N, M> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		let mut r: fmt::Result = writeln!(f, "Matrix");
		for m in 0..M {
			r = write!(f, "|");
			if r.is_err() {return r;}
			for n in 1..N {
				r = write!(f, "{} ", self.mat[n - 1][m]);
				if r.is_err() {return r;}
			}
			if N > 0 {
				r = write!(f, "{}", self.mat[N - 1][m]);
				if r.is_err() {return r;}
			}
			r = writeln!(f, "|");
			if r.is_err() {return r;}
		}
		return r;
	}
}

impl<K: Scalar, const N: usize, const M: usize>
From<[[K; N]; M]> for Matrix<K, N, M> {
	fn from(item: [[K; N]; M]) -> Self {
		let mut mat = [[K::zero(); M]; N];
		for n in 0..N {
			for m in 0..M {
				mat[n][m] = item[m][n];
			}
		}
		return Matrix{mat: mat};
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
		return Matrix{mat: r};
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
		return Matrix{mat: r};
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
		return Matrix{mat: r};
	}
}

impl<K: Scalar, const N: usize, const M: usize, const P: usize>
Mul<Matrix<K, P, N>> for Matrix<K, N, M> {
	type Output = Matrix<K, P, M>;
	fn mul(self, other: Matrix<K, P, N>) -> Matrix<K, P, M> {
		let mut r = [[K::zero(); M]; P];
		for p in 0..P {
			for m in 0..M {
				r[p][m] = self.mat[0][m] * other.mat[p][0];
				for n in 1..N {
					r[p][m] = r[p][m] + self.mat[n][m] * other.mat[p][n];
				}
			}	
		}
		return Matrix{mat: r};
	}
}

impl<K: Scalar, const N: usize, const M: usize>
Mul<Vector<K, N>> for Matrix<K, N, M> {
	type Output = Vector<K, M>;
	fn mul(self, other: Vector<K, N>) -> Vector<K, M> {
		let mut r = [K::zero(); M];
		for m in 0..M {
			r[m] = self.mat[0][m] * other[0];
			for n in 1..N {
				r[m] = r[m] + self.mat[n][m] * other[n];
			}
		}	
		return Vector::from(r);
	}
}

impl<K, const N: usize, const M: usize> Index<usize> for Matrix<K, N, M> {
	type Output = [K; M];
	fn index(&self, i: usize) -> &[K; M] {
		return &self.mat[i];
	}
}

impl<K: Scalar, const N: usize> Matrix<K, N, N> {
	pub fn trace(self) -> K {
		let mut sum = K::zero();
		for n in 0..N {
			sum = sum + self.mat[n][n];
		}
		return sum;
	}
}

impl<K: Scalar, const N: usize, const M: usize> Matrix<K, N, M> {
	pub fn transpose(self) -> Matrix<K, M, N> {
		let mut mat = [[K::zero(); N]; M];
		for m in 0..M {
			for n in 0..N {
				mat[m][n] = self.mat[n][m];
			}
		}
		return Matrix{mat: mat};
	}
}

impl<K: Scalar, const N: usize, const M: usize> Matrix<K, N, M> {
	pub fn row_echelon(self) -> Self {
		let mut mat = self.mat;
		let mut column = 0;
		for n in 0..N {
			if mat[n][column] == K::zero() {
				let mut m = column + 1;
				while m < M && mat[n][m] == K::zero() {
					m += 1;
				}
				if m >= M {continue ;}
				for n2 in n..N {
					let tmp = mat[n2][column];
					mat[n2][column] = mat[n2][m];
					mat[n2][m] = tmp;
				}
			}
			for m in column+1..M {
				let tmp = mat[n][m] / mat[n][column];
				for n2 in n..N {
					mat[n2][m] = mat[n2][m] - tmp * mat[n2][column]; 
				}	
			}
			column += 1;
			if column >= M {break ;}
		}
		return Matrix{mat: mat};
	}

	pub fn rank(self) -> usize {
		let mut r = 0;
		let echelon = self.row_echelon();
		for m in 0..M {
			let mut no_z = false;
			for n in 0..N {
				if echelon[n][m] != K::zero() {
					no_z = true;
					break ;
				}
			}
			if no_z {r += 1;}
		}
		return r;
	}
}

impl <K: Scalar, const N: usize> Matrix<K, N, N> {
	pub fn determinant(self) -> K {
		if N == 0 {return K::zero();}
		if N == 1 {return self.mat[0][0];}
		let echelon = self.row_echelon();
		let mut mul = echelon[0][0];
		for n in 1..N {
			mul = mul * echelon[n][n];
		}
		return mul;
	}
}

impl <K: Scalar, const N: usize> Matrix<K, N, N> {
	pub fn inverse(self) -> Result<Self, ()> {
		let mut mat = self.mat;
		let mut invert = [[K::zero(); N]; N];
		for n in 0..N {
			invert[n][n] = K::one();
		}
		for n in 0..N {
			if mat[n][n] == K::zero() {
				let mut m = n + 1;
				while m < N && mat[n][m] == K::zero() {
					m += 1;
				}
				if m >= N {return Err(()) ;}
				for n2 in 0..N {
					let mut tmp = mat[n2][n];
					mat[n2][n] = mat[n2][m];
					mat[n2][m] = tmp;
					tmp = invert[n2][n];
					invert[n2][n] = invert[n2][m];
					invert[n2][m] = tmp;
				}
			}
			let mut tmp = mat[n][n];
			for n2 in 0..N {
				mat[n2][n] = mat[n2][n] / tmp;
				invert[n2][n] = invert[n2][n] / tmp;
			}
			for m in 0..N {
				if m == n {continue ;}
				tmp = mat[n][m];
				for n2 in 0..N {
					mat[n2][m] = mat[n2][m] - tmp * mat[n2][n];
					invert[n2][m] = invert[n2][m] - tmp * invert[n2][n];
				}
			}
		}
		return Ok(Matrix{mat: invert});
	}
}

pub fn projection(fov: f64, ratio: f64, near: f64, far: f64)
 -> Matrix<f64, 4, 4> {
	let t = (fov * 0.5).tan();
	return Matrix::from([
		[1.0 / (ratio * t), 0.0, 0.0, 0.0],
		[0.0, 1.0 / t, 0.0, 0.0],
		[0.0, 0.0, (near + far) / (near - far), 2.0 * near * far / (near - far)],
		[0.0, 0.0, -1.0, 0.0]
	]);
}

