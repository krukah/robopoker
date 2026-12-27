use super::*;
use actix_web::HttpResponse;
use actix_web::Responder;
use actix_web::web;
use pokerkit::ID;
use pokerkit::Unique;
use std::sync::Arc;
use tokio_postgres::Client;

/// Namespace for the handlers routines.
pub struct Handlers;

impl Handlers {
    pub async fn register(
        db: web::Data<Arc<Client>>,
        tokens: web::Data<Crypto>,
        req: web::Json<RegisterRequest>,
    ) -> impl Responder {
        if req.username().len() < 3 || req.username().len() > 32 {
            return HttpResponse::BadRequest().body("username must be 3-32 characters");
        }
        if req.password().len() < 8 {
            return HttpResponse::BadRequest().body("password must be at least 8 characters");
        }
        match db.exists(req.username(), req.email()).await {
            Ok(false) => {}
            Ok(true) => return HttpResponse::Conflict().body("username or email already exists"),
            Err(e) => return HttpResponse::InternalServerError().body(e.to_string()),
        }
        let ref hashword = match password::Password::hash(req.password()) {
            Ok(h) => h,
            Err(e) => return HttpResponse::InternalServerError().body(e.to_string()),
        };
        let ref member = Member::new(ID::default(), req.username().to_string(), req.email().to_string());
        if let Err(e) = db.create(member, hashword).await {
            return HttpResponse::InternalServerError().body(e.to_string());
        }
        Self::admit(&db, &tokens, member).await
    }

    pub async fn login(
        db: web::Data<Arc<Client>>,
        tokens: web::Data<Crypto>,
        req: web::Json<LoginRequest>,
    ) -> impl Responder {
        let (member, hashword) = match db.lookup(req.username()).await {
            Ok(Some(row)) => row,
            Ok(None) => return HttpResponse::Unauthorized().body("invalid credentials"),
            Err(e) => return HttpResponse::InternalServerError().body(e.to_string()),
        };
        if !password::Password::verify(req.password(), &hashword) {
            return HttpResponse::Unauthorized().body("invalid credentials");
        }
        Self::admit(&db, &tokens, &member).await
    }

    /// Opens a session for `member` and answers with its token, of which the session keeps the hash.
    async fn admit(db: &Arc<Client>, tokens: &Crypto, member: &Member) -> HttpResponse {
        let id = ID::default();
        let token = match tokens.encode(&Claims::new(member.id(), id, member.username().to_string())) {
            Ok(t) => t,
            Err(e) => return HttpResponse::InternalServerError().body(e.to_string()),
        };
        if let Err(e) = db.signin(&Session::new(id, member.id(), Crypto::hash(&token))).await {
            return HttpResponse::InternalServerError().body(e.to_string());
        }
        HttpResponse::Ok().json(AuthResponse {
            token,
            user: UserInfo {
                id: member.id().to_string(),
                username: member.username().to_string(),
            },
        })
    }

    pub async fn logout(db: web::Data<Arc<Client>>, auth: Auth) -> impl Responder {
        match db.revoke(auth.claims().session()).await {
            Ok(()) => HttpResponse::Ok().json(serde_json::json!({"status": "logged_out"})),
            Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
        }
    }

    #[allow(clippy::needless_pass_by_value, reason = "actix extractors arrive by value")]
    pub fn me(auth: Auth) -> impl Future<Output = impl Responder> {
        std::future::ready(HttpResponse::Ok().json(UserInfo {
            id: auth.user().to_string(),
            username: auth.claims().username().to_string(),
        }))
    }
}
