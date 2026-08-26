use std::ops::{Add, Sub, Mul};

pub fn lerp<K: Copy + Add<Output = K> + Sub<Output = K> + Mul<f64, Output = K>>
(a: K, b: K, t: f64) -> K {
	return a + (b - a) * t;
}
