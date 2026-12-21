use serde::Deserialize;

/// Slumbot's single response shape, returned by both endpoints.
#[derive(Debug, Deserialize)]
pub struct Response {
    #[serde(default)]
    pub token: Option<String>,
    pub client_pos: usize,
    pub hole_cards: Vec<String>,
    pub board: Vec<String>,
    pub action: String,
    pub old_action: Option<String>,
    #[serde(default)]
    pub winnings: Option<i64>,
}

impl Response {
    #[must_use]
    pub fn token(&self) -> Option<&str> {
        self.token.as_deref()
    }

    #[must_use]
    pub fn client_pos(&self) -> usize {
        self.client_pos
    }

    #[must_use]
    pub fn hole_cards(&self) -> &[String] {
        &self.hole_cards
    }

    #[must_use]
    pub fn board(&self) -> &[String] {
        &self.board
    }

    #[must_use]
    pub fn action(&self) -> &str {
        &self.action
    }

    #[must_use]
    pub fn old_action(&self) -> Option<&str> {
        self.old_action.as_deref()
    }

    #[must_use]
    pub fn winnings(&self) -> Option<i64> {
        self.winnings
    }
}
