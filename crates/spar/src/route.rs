/// One of Slumbot's two HTTP endpoints, as it appears in the request path.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Route {
    NewHand,
    Act,
}

impl std::fmt::Display for Route {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::NewHand => "new_hand",
            Self::Act => "act",
        })
    }
}
