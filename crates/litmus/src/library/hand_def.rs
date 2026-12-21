use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct HandDef {
    /// Hole-card encoding parsed by `Observation::try_from`. e.g. "`AcKd`".
    pub cards: String,
    pub name: String,
}

impl HandDef {
    #[must_use]
    pub fn cards(&self) -> &str {
        &self.cards
    }

    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }
}
