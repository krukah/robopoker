use crate::*;

/// One info set's encounters. A menu is short, so finding an edge by comparing is quicker than
/// hashing it, and the whole table is one allocation.
#[derive(Debug, Clone)]
pub struct Table<E>(Vec<Learned<E>>);

impl<E> Default for Table<E> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<E> Table<E>
where
    E: CfrEdge,
{
    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &Learned<E>> {
        self.0.iter()
    }

    pub fn edges(&self) -> impl Iterator<Item = &E> {
        self.iter().map(|Learned(edge, _)| edge)
    }

    pub fn encounters(&self) -> impl Iterator<Item = &Encounter> {
        self.iter().map(|Learned(_, encounter)| encounter)
    }

    pub fn get(&self, edge: &E) -> Option<&Encounter> {
        self.iter()
            .find(|Learned(e, _)| e == edge)
            .map(|Learned(_, encounter)| encounter)
    }

    /// The edge's encounter, or its defaults if it has none yet.
    pub fn read(&self, edge: &E) -> Encounter {
        self.get(edge).copied().unwrap_or_else(|| Encounter::from(edge))
    }

    /// The edge's encounter, starting from the edge's own defaults if it has none yet.
    pub fn entry(&mut self, edge: &E) -> &mut Encounter {
        let index = self.edges().position(|e| e == edge).unwrap_or(self.len());
        if index == self.len() {
            self.0.push(Learned(*edge, Encounter::from(edge)));
        }
        &mut self.0[index].1
    }
}

impl<E> FromIterator<Learned<E>> for Table<E> {
    fn from_iter<I>(learned: I) -> Self
    where
        I: IntoIterator<Item = Learned<E>>,
    {
        Self(learned.into_iter().collect())
    }
}
