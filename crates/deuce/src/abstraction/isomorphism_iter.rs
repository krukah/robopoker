use crate::*;

/// Iterator over canonical isomorphisms for a street.
///
/// Wraps an [`ObservationIterator`] and filters to only yield observations
/// that are already in canonical form. This avoids generating duplicates
/// when building the abstraction hierarchy.
pub struct IsomorphismIterator(ObservationIterator);

impl Iterator for IsomorphismIterator {
    type Item = Isomorphism;

    fn next(&mut self) -> Option<Self::Item> {
        for observation in self.0.by_ref() {
            if Isomorphism::is_canonical(&observation) {
                return Some(Isomorphism::from(observation));
            }
        }
        None
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.0.street().n_isomorphisms();
        (n, Some(n))
    }
}

impl From<Street> for IsomorphismIterator {
    fn from(street: Street) -> Self {
        Self(ObservationIterator::from(street))
    }
}
