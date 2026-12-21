use super::*;
use pokerkit::ID;
use pokerkit::Unique;

/// Persisted session for token management.
#[derive(Debug, Clone)]
pub struct Session {
    id: ID<Self>,
    user: ID<Member>,
    hash: Vec<u8>,
    expires: std::time::SystemTime,
    revoked: bool,
}

impl Unique for Session {
    fn id(&self) -> ID<Self> {
        self.id
    }
}

impl Session {
    #[must_use]
    pub fn new(id: ID<Self>, user: ID<Member>, hash: Vec<u8>) -> Self {
        Self {
            id,
            user,
            hash,
            expires: std::time::SystemTime::now() + Crypto::duration(),
            revoked: false,
        }
    }

    #[must_use]
    pub fn user(&self) -> ID<Member> {
        self.user
    }

    #[must_use]
    pub fn hash(&self) -> &[u8] {
        &self.hash
    }

    #[must_use]
    pub fn expires_at(&self) -> std::time::SystemTime {
        self.expires
    }

    #[must_use]
    pub fn revoked(&self) -> bool {
        self.revoked
    }
}

#[cfg(feature = "server")]
mod schema {
    use super::*;
    use daybook::*;
    use std::sync::OnceLock;

    impl Schema for Session {
        fn name() -> &'static str {
            sessions()
        }

        fn columns() -> &'static [tokio_postgres::types::Type] {
            &[
                tokio_postgres::types::Type::UUID,
                tokio_postgres::types::Type::UUID,
                tokio_postgres::types::Type::BYTEA,
                tokio_postgres::types::Type::TIMESTAMPTZ,
                tokio_postgres::types::Type::BOOL,
            ]
        }

        fn creates() -> &'static str {
            static SQL: OnceLock<&str> = OnceLock::<&str>::new();
            SQL.get_or_init(|| {
                daybook::Pool::leaked(format!(
                    "CREATE TABLE IF NOT EXISTS {} (
                    id          UUID PRIMARY KEY,
                    user_id     UUID NOT NULL REFERENCES {}(id) ON DELETE CASCADE,
                    token_hash  BYTEA NOT NULL,
                    expires_at  TIMESTAMPTZ NOT NULL,
                    revoked     BOOLEAN DEFAULT FALSE
                );",
                    sessions(),
                    users()
                ))
            })
        }

        fn indices() -> &'static str {
            static SQL: OnceLock<&str> = OnceLock::<&str>::new();
            SQL.get_or_init(|| {
                daybook::Pool::leaked(format!(
                    "CREATE INDEX IF NOT EXISTS idx_sessions_user ON {} (user_id);
                 CREATE INDEX IF NOT EXISTS idx_sessions_token ON {} (token_hash);
                 CREATE INDEX IF NOT EXISTS idx_sessions_expires ON {} (expires_at) WHERE NOT revoked;",
                    sessions(),
                    sessions(),
                    sessions()
                ))
            })
        }

        fn copy() -> &'static str {
            unimplemented!()
        }

        fn truncates() -> &'static str {
            unimplemented!()
        }

        fn freeze() -> &'static str {
            unimplemented!()
        }
    }
}
