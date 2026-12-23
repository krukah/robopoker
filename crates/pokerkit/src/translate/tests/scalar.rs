use super::super::scalar::*;
use super::super::*;

struct T;
impl Axis for T {}

#[test]
#[should_panic(expected = "Scalar must be finite")]
fn rejects_nan() {
    let _ = Scalar::<T>::new(f64::NAN);
}

#[test]
#[should_panic(expected = "Scalar must be finite")]
fn rejects_infinity() {
    let _ = Scalar::<T>::new(f64::INFINITY);
}
