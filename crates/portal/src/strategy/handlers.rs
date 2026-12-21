use super::StrategyAPI;
use crate::PortalError;
use actix_web::HttpResponse;
use actix_web::Responder;
use actix_web::web;
use kicker::*;

/// Namespace for the handlers routines.
pub struct Handlers;

impl Handlers {
    pub async fn policy(api: web::Data<StrategyAPI>, req: web::Json<GetPolicy>) -> impl Responder {
        let started = std::time::Instant::now();
        match Witness::try_build_with(req.turn(), req.seen(), req.stacks(), req.past().to_vec()) {
            Err(e) => HttpResponse::BadRequest().body(format!("invalid action sequence: {e}")),
            Ok(recall) => api
                .policy(recall)
                .await
                .map(|opt| opt.map(|p| ApiSolved::blueprint(p, started.elapsed())))
                .map_or_else(
                    |e| HttpResponse::InternalServerError().body(e.to_string()),
                    |opt| HttpResponse::Ok().json(opt),
                ),
        }
    }

    #[expect(
        clippy::unused_async,
        clippy::unused_async_trait_impl,
        reason = "actix-web route handlers must return a future"
    )]
    pub async fn strategies(api: web::Data<StrategyAPI>, req: web::Json<GetPolicy>) -> impl Responder {
        match Witness::try_build_with(req.turn(), req.seen(), req.stacks(), req.past().to_vec()) {
            Err(e) => HttpResponse::BadRequest().body(format!("invalid action sequence: {e}")),
            Ok(recall) => api.strategies(recall).map_or_else(
                |e| HttpResponse::InternalServerError().body(e.to_string()),
                |range| HttpResponse::Ok().json(range),
            ),
        }
    }

    pub async fn solve_depth(api: web::Data<StrategyAPI>, req: web::Json<GetPolicy>) -> impl Responder {
        Handlers::solve(req, |recall| api.solve_depth(recall)).await
    }

    pub async fn solve_world(api: web::Data<StrategyAPI>, req: web::Json<GetPolicy>) -> impl Responder {
        Handlers::solve(req, |recall| api.solve_world(recall)).await
    }

    pub async fn solve_full(api: web::Data<StrategyAPI>, req: web::Json<GetPolicy>) -> impl Responder {
        Handlers::solve(req, |recall| api.solve_full(recall)).await
    }

    /// Validates the witness and dispatches to the kind-specific solver.
    /// Wrapper exists because the three solve handlers share everything
    /// except *which* `StrategyAPI::solve_*` they call.
    async fn solve<F, Fut>(req: web::Json<GetPolicy>, dispatch: F) -> HttpResponse
    where
        F: FnOnce(Witness) -> Fut,
        Fut: std::future::Future<Output = Result<ApiSolved, PortalError>>,
    {
        match Witness::try_build_with(req.turn(), req.seen(), req.stacks(), req.past().to_vec()) {
            Err(e) => HttpResponse::BadRequest().body(format!("invalid action sequence: {e}")),
            Ok(recall) => dispatch(recall).await.map_or_else(
                |e| HttpResponse::InternalServerError().body(e.to_string()),
                |solved| HttpResponse::Ok().json(solved),
            ),
        }
    }

    #[expect(
        clippy::unused_async,
        clippy::unused_async_trait_impl,
        reason = "actix-web route handlers must return a future"
    )]
    pub async fn range(api: web::Data<StrategyAPI>, req: web::Json<GetPolicy>) -> impl Responder {
        Handlers::posterior(&req, |r| api.range(r))
    }

    #[expect(
        clippy::unused_async,
        clippy::unused_async_trait_impl,
        reason = "actix-web route handlers must return a future"
    )]
    pub async fn signalled(api: web::Data<StrategyAPI>, req: web::Json<GetPolicy>) -> impl Responder {
        Handlers::posterior(&req, |r| api.signalled(r))
    }

    fn posterior<F>(req: &GetPolicy, compute: F) -> HttpResponse
    where
        F: FnOnce(Witness) -> Result<ApiOpponentRange, PortalError>,
    {
        match Witness::try_build_with(req.turn(), req.seen(), req.stacks(), req.past().to_vec()) {
            Err(e) => HttpResponse::BadRequest().body(format!("invalid action sequence: {e}")),
            Ok(recall) => compute(recall).map_or_else(
                |e| HttpResponse::InternalServerError().body(e.to_string()),
                |range| HttpResponse::Ok().json(range),
            ),
        }
    }

    pub async fn grid_usage(api: web::Data<StrategyAPI>) -> impl Responder {
        match api.grid_usage().await {
            Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
            Ok(rows) => HttpResponse::Ok().json(rows),
        }
    }
}
