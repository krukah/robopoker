use super::reservoir::*;
use mccfr::*;

#[test]
fn capacity_bounds_residents() {
    let mut memory = Reservoir::new(1 << 6);
    (0..1 << 12).for_each(|x| memory.insert(x));
    assert_eq!(memory.len(), 1 << 6);
    assert_eq!(memory.seen(), 1 << 12);
}

#[test]
fn residents_are_uniform_over_arrivals() {
    let mut memory = Reservoir::new(1 << 10);
    (0..1 << 16).for_each(|x| memory.insert(x));
    let late = memory.iter().filter(|&&x| x >= 1 << 15).count().to_f32() / memory.len().to_f32();
    assert!((late - 0.5).abs() < 0.1, "late arrivals hold {late:.3} of the reservoir, not ~0.5");
}
