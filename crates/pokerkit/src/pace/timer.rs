use crate::*;

/// Everything a player chooses about a table's timing. The client sends it,
/// the room resolves it into a [`Pacing`], and every countdown either side
/// draws reads that.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Timer {
    tempo: Tempo,
    window: Window,
    bank: Bank,
    advance: Advance,
}

impl Timer {
    pub fn tempo(self) -> Tempo {
        self.tempo
    }

    pub fn window(self) -> Window {
        self.window
    }

    pub fn bank(self) -> Bank {
        self.bank
    }

    pub fn advance(self) -> Advance {
        self.advance
    }

    #[must_use]
    pub fn with_tempo(self, tempo: Tempo) -> Self {
        Self { tempo, ..self }
    }

    #[must_use]
    pub fn with_window(self, window: Window) -> Self {
        Self { window, ..self }
    }

    #[must_use]
    pub fn with_bank(self, bank: Bank) -> Self {
        Self { bank, ..self }
    }

    #[must_use]
    pub fn with_advance(self, advance: Advance) -> Self {
        Self { advance, ..self }
    }
}
