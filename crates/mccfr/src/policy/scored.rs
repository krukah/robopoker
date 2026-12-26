use crate::units::Probability;

/// Something and the scalar it carries: a probability, a reach, or a regret, as whatever holds it
/// says.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scored<T>(pub T, pub Probability);

/// For the maps of `std`, which take pairs.
impl<T> From<Scored<T>> for (T, Probability) {
    fn from(Scored(item, score): Scored<T>) -> Self {
        (item, score)
    }
}
