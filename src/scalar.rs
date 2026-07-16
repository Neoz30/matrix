use std::ops::{
	Add, Sub, Mul, Div
};

pub trait Scalar:
	std::fmt::Display + Copy + Default
	+ Add<Output = Self> + Sub<Output = Self>
	+ Mul<Output = Self> + Div<Output = Self>
{}

impl<T> Scalar for T where T:
	std::fmt::Display + Copy + Default
	+ Add<Output = Self> + Sub<Output = Self>
	+ Mul<Output = Self> + Div<Output = Self>
{}
