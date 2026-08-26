mod vector;
mod matrix;
mod function;
mod complex;
mod scalar;
mod rational;
extern crate num_traits;
extern crate rand;

use vector::Vector;
use matrix::Matrix;
use vector::linear_combination;
use vector::angle_cos;
use vector::cross_product;
use function::lerp;
use matrix::projection;
use std::f64::consts::PI;
use complex::Complex;
use rational::Fraction;
use rand::random_range;
use num_traits::Zero;

fn main() {
	let c1 = Complex{r: 1.0, i: 1.0};
	let c2 = Complex{r: 3.0, i: 2.0};
	println!("{}", lerp(c1, c2, 0.5));

	let f1 = Fraction{n: 2, d: 3};
	let f2 = Fraction{n: 1, d: 4};
	println!("{}", lerp(f1, f2, 0.5));

	let v1 = Vector::from([1.0, 0.0]);
	let v2 = Vector::from([0.5, 2.0]);
	let mut v3 = v1 + v2;

	println!("{}{}{}", v1, v2, v3);
	v3 = v3 - v1;
	println!("{}", v3);
	v3 = v3 * 1.2;
	println!("{}\n", v3);

	let m1 = Matrix::from([
		[0.9, 0.8],
		[0.6, 0.3]
	]);
	let m2 = Matrix::from([
		[0.7, 0.8],
		[0.4, 0.7]
	]);
	let m3 = m1 + m2;
	let m4 = m1 - m3;
	let m5 = m3 * 10.0;
	println!("{}", m1);
	println!("{}", m2);
	println!("{}", m3);
	println!("{}", m4);
	println!("{}", m5);	

	let vs = [
		Vector::from([1., 1., 1.]),
		Vector::from([2., 2., 2.]),
		Vector::from([5., 5., 5.])
	];
	let cs = [1. / 3.; 3];
	let r = linear_combination(&vs, &cs);
	println!("{}", r);
	let v = lerp(v1, v2, 0.25);
	println!("{v}");

	let d = v1.dot(v2);
	println!("Dot Product of v1 and v2: {d}");
	
	println!("Norms: {} {} {}", v2.norm_1(), v2.norm(), v2.norm_inf());
	println!("Cosine: {}", angle_cos(&v1, &v2));
	
	let v_a = Vector::from([1.0, 0.0, 0.0]);
	let v_b = Vector::from([0.0, 1.0, 0.0]);
	println!("Cross-Product:\n{}", cross_product(&v_a, &v_b));

	let m_a = Matrix::from([
		[3., 3.],
		[0., 1.],
		[2., 0.]
	]);
	let m_b = Matrix::from([
		[2., 2., 0., 1.],
		[1., 1., 1., 1.]
	]);
	print!("A {m_a}B {m_b}");
	println!("C {}", m_a * m_b);
	let m_d = Matrix::from([
		[0.0, -1.0, 0.0],
		[1.0, 0.0, 0.0],
		[0.0, 0.0, 1.0]
	]);
	print!("A {v_a}");
	print!("D {m_d}");
	println!("E {}", m_d * v_a);

	println!("{}", m_d.trace());
	println!("Transpose {}", m_a.transpose());
	let m_c = Matrix::from([
		[9., 27., 3.],
		[2., 6., 4.],
		[1., 5., 8.]
	]);
	println!("Row echelon {}", m_c.row_echelon());
	println!("Determinant {}", m_c.determinant());
	let inverse = m_c.inverse();
	if inverse.is_ok() {
		let v = inverse.unwrap();
		println!("Inverse {}", v);
	}
	println!("Rank {}", m_c.rank());
	let proj = projection(0.5 * PI, 1.0, 1., 100.);
	println!("Projection {}", proj);
	let clip = proj * Vector::from([1.0, 1.0, -3.0, 1.0]);
	println!("Clip {}", clip);
	println!("NDC {}", clip * (1.0 / clip[3]));

	let mut input = [[Fraction::zero(); 3]; 3];
	for x in 0..3 {
		for y in 0..3 {
			input[x][y] = Fraction{
				n: random_range(1..10),
				d: random_range(1..10)
			};
		}
	}
	let m_i = Matrix::from(input);
	println!("Complex Matrix: {}", m_i);
	println!("Row Echelon Form: {}", m_i.row_echelon());
}
