use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct GetHandRecap {
    pub id: uuid::Uuid,
}

impl GetHandRecap {
    #[must_use]
    pub fn id(&self) -> uuid::Uuid {
        self.id
    }
}
