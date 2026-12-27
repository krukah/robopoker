use mccfr::*;

/// The way into a solve: what was played before it, and the line from where it starts to the
/// decision it is for.
///
/// `past` holds the turns as they were walked. Replaying its edges would round
/// each move and draw chance afresh, and the turns could come out different.
#[derive(Debug, Clone)]
pub struct Entry<G>
where
    G: CfrGame,
{
    past: Prefix<G>,
    line: Line<G>,
}

impl<G> Entry<G>
where
    G: CfrGame,
{
    pub fn new<I>(past: I, line: Line<G>) -> Self
    where
        I: IntoIterator<Item = DescentOf<G>>,
    {
        Self {
            past: past.into_iter().collect(),
            line,
        }
    }

    /// Enters a line of play after its first `steps`.
    pub fn cut(line: &Line<G>, steps: usize) -> Self {
        Self::new(
            line.steps(line.root())
                .take(steps)
                .map(|Played(game, edge)| Descent(game.turn(), edge)),
            Line::new(
                line.hero(),
                line.edges()[..steps]
                    .iter()
                    .fold(line.root(), |game, edge| game.apply(*edge)),
                line.edges()[steps..].iter().copied(),
            ),
        )
    }

    pub fn past(&self) -> &Prefix<G> {
        &self.past
    }

    pub fn line(&self) -> &Line<G> {
        &self.line
    }

    /// Where the solve starts.
    pub fn root(&self) -> G {
        self.line().root()
    }

    /// Whose decision it is for.
    pub fn hero(&self) -> G::T {
        self.line().hero()
    }
}
