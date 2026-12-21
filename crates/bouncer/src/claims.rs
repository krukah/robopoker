use super::*;
use pokerkit::ID;

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct Claims {
    pub sub: uuid::Uuid,
    pub sid: uuid::Uuid,
    pub usr: String,
    pub iat: i64,
    pub exp: i64,
}

impl Claims {
    #[must_use]
    pub fn new(user: ID<Member>, session: ID<Session>, username: String) -> Self {
        let now = Claims::now();
        Self {
            sub: user.inner(),
            sid: session.inner(),
            usr: username,
            iat: now,
            exp: now + Crypto::duration().as_secs() as i64,
        }
    }

    #[must_use]
    pub fn expired(&self) -> bool {
        self.exp() < Claims::now()
    }

    /// Seconds since the unix epoch.
    fn now() -> i64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("time")
            .as_secs() as i64
    }

    #[must_use]
    pub fn sub(&self) -> uuid::Uuid {
        self.sub
    }

    #[must_use]
    pub fn sid(&self) -> uuid::Uuid {
        self.sid
    }

    #[must_use]
    pub fn exp(&self) -> i64 {
        self.exp
    }

    #[must_use]
    pub fn user(&self) -> ID<Member> {
        ID::from(self.sub())
    }

    #[must_use]
    pub fn session(&self) -> ID<Session> {
        ID::from(self.sid())
    }

    #[must_use]
    pub fn username(&self) -> &str {
        &self.usr
    }
}
