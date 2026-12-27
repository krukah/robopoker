use super::*;
use crate::*;
use actix_web::HttpResponse;
use actix_web::Responder;
use actix_web::web;
use kicker::*;

/// Namespace for the handlers routines.
pub struct Handlers;

impl Handlers {
    pub async fn policy(api: web::Data<StrategyAPI>, req: Ask<GetPolicy>) -> impl Responder {
        let started = std::time::Instant::now();
        match Witness::try_from(&*req) {
            Err(e) => HttpResponse::BadRequest().body(format!("invalid action sequence: {e}")),
            Ok(recall) => api
                .policy(recall)
                .await
                .map(|opt| opt.map(|p| ApiSolved::blueprint(p, started.elapsed())))
                .map_or_else(
                    |e| HttpResponse::InternalServerError().body(e.to_string()),
                    |opt| Shelf::Blueprint.ok().json(opt),
                ),
        }
    }

    #[allow(
        clippy::unused_async,
        clippy::unused_async_trait_impl,
        reason = "actix handlers take extractors by value and return a future"
    )]
    pub async fn strategies(api: web::Data<StrategyAPI>, req: Ask<GetPolicy>) -> impl Responder {
        match Witness::try_from(&*req) {
            Err(e) => HttpResponse::BadRequest().body(format!("invalid action sequence: {e}")),
            Ok(recall) => api.strategies(recall).map_or_else(
                |e| HttpResponse::InternalServerError().body(e.to_string()),
                |range| Shelf::Blueprint.ok().json(range),
            ),
        }
    }

    pub async fn solve(api: web::Data<StrategyAPI>, req: Ask<GetPolicy>) -> impl Responder {
        match Witness::try_from(&*req) {
            Err(e) => HttpResponse::BadRequest().body(format!("invalid action sequence: {e}")),
            Ok(recall) => api.solve(recall).await.map_or_else(
                |e| HttpResponse::InternalServerError().body(e.to_string()),
                |solved| Shelf::Blueprint.ok().json(solved),
            ),
        }
    }

    #[allow(
        clippy::unused_async,
        clippy::unused_async_trait_impl,
        reason = "actix handlers take extractors by value and return a future"
    )]
    pub async fn range(api: web::Data<StrategyAPI>, req: Ask<GetPolicy>) -> impl Responder {
        Handlers::posterior(&req, |r| api.range(r))
    }

    #[allow(
        clippy::unused_async,
        clippy::unused_async_trait_impl,
        reason = "actix handlers take extractors by value and return a future"
    )]
    pub async fn signalled(api: web::Data<StrategyAPI>, req: Ask<GetPolicy>) -> impl Responder {
        Handlers::posterior(&req, |r| api.signalled(r))
    }

    fn posterior<F>(req: &GetPolicy, compute: F) -> HttpResponse
    where
        F: FnOnce(Witness) -> Result<ApiOpponentRange, StrategyError>,
    {
        match Witness::try_from(req) {
            Err(e) => HttpResponse::BadRequest().body(format!("invalid action sequence: {e}")),
            Ok(recall) => compute(recall).map_or_else(
                |e| HttpResponse::InternalServerError().body(e.to_string()),
                |range| Shelf::Blueprint.ok().json(range),
            ),
        }
    }

    pub async fn grid_usage(api: web::Data<StrategyAPI>) -> impl Responder {
        match api.grid_usage().await {
            Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
            Ok(rows) => Shelf::Blueprint.ok().json(rows),
        }
    }
}
