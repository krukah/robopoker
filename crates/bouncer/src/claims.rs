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
    pub fn new(user: ID<Member>, session: ID<Session>, username: String) -> Self {
        let now = Claims::now();
        Self {
            sub: user.inner(),
            sid: session.inner(),
            usr: username,
            iat: now,
            exp: now + i64::try_from(Crypto::duration().as_secs()).expect("token lifetime fits i64"),
        }
    }

    pub fn expired(&self) -> bool {
        self.exp() < Claims::now()
    }

    /// Seconds since the unix epoch.
    fn now() -> i64 {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("time")
            .as_secs();
        i64::try_from(secs).expect("unix time fits i64")
    }

    pub fn sub(&self) -> uuid::Uuid {
        self.sub
    }

    pub fn sid(&self) -> uuid::Uuid {
        self.sid
    }

    pub fn exp(&self) -> i64 {
        self.exp
    }

    pub fn user(&self) -> ID<Member> {
        ID::from(self.sub())
    }

    pub fn session(&self) -> ID<Session> {
        ID::from(self.sid())
    }

    pub fn username(&self) -> &str {
        &self.usr
    }
}
