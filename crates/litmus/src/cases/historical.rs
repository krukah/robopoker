use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct Historical {
    pub baseline_value: Option<f32>,
    pub context: Option<String>,
}

impl Historical {
    #[must_use]
    pub fn baseline_value(&self) -> Option<f32> {
        self.baseline_value
    }

    #[must_use]
    pub fn context(&self) -> Option<&String> {
        self.context.as_ref()
    }
}
