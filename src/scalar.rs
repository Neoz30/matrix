use std::ops::{Add, Sub, Mul, Div};
use std::cmp::PartialEq;
use num_traits::{Zero, One};

pub trait Scalar: Copy + Clone +
	Add<Output = Self> + Sub<Output = Self> +
	Mul<Output = Self> + Div<Output = Self> +
	Zero + One + PartialEq
{}

impl Scalar for f32 {}
impl Scalar for f64 {}
impl Scalar for i32 {}
impl Scalar for i64 {}

