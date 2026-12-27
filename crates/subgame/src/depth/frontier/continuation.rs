/// One of the strategies a player may follow past a horizon. The default is the blueprint's own. The
/// solve only counts the rest; what each one plays is the [`Frontier`](crate::Frontier)'s to say.
#[derive(Debug, Default, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct Continuation(usize);

impl Continuation {
    pub fn all<const D: usize>() -> impl Iterator<Item = Self> + Clone {
        (0..D).map(Self)
    }

    pub fn index(self) -> usize {
        self.0
    }
}

impl From<usize> for Continuation {
    fn from(index: usize) -> Self {
        Self(index)
    }
}
