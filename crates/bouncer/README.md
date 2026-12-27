# bouncer

JWT and Argon2 authentication for robopoker. A login issues an HS256 token that lasts 15 minutes,
and saves a `Session` row, so a session can be revoked before its token expires. The `server`
feature adds the actix-web handlers, the request extractors, and the PostgreSQL repository.

```mermaid
sequenceDiagram
    actor Client
    participant H as Handlers
    participant P as password (Argon2)
    participant DB as AuthRepository
    participant C as Crypto (JWT)
    Client->>H: POST credentials
    alt register
        H->>P: hash(password)
        P-->>H: PHC hash string
        H->>DB: create(member, hash)
    else login
        H->>DB: lookup(username)
        DB-->>H: Member + stored hash
        H->>P: verify(password, hash)
    end
    H->>C: encode(Claims)
    C-->>H: signed JWT
    H->>DB: signin(session), with the token's hash
    H-->>Client: AuthResponse, token + UserInfo
```

Each request to a protected route checks both the token and the session.

```mermaid
flowchart LR
    R["Request with<br/>Bearer token"] --> A["Auth extractor"]
    A --> D["Crypto.decode + expiry check"]
    D -->|invalid or expired| U["401 Unauthorized"]
    D -->|ok| S["query session revoked flag"]
    S -->|revoked or missing| U
    S -->|active| OK["Claims → protected handler"]
```
