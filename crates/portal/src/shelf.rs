use actix_web::HttpResponse;
use actix_web::HttpResponseBuilder;

/// How long a successful lookup may sit in the edge cache. Only a 200 carries it,
/// so an error is never cached.
#[derive(Clone, Copy)]
pub enum Shelf {
    /// Reads of the blueprint, which a live server republishes.
    Blueprint,
    /// Reads of the abstraction tables, which change only with a new clustering.
    Topology,
}

impl Shelf {
    fn control(self) -> &'static str {
        match self {
            Shelf::Blueprint => "public, max-age=300, s-maxage=3600, stale-while-revalidate=86400",
            Shelf::Topology => "public, max-age=86400, s-maxage=604800",
        }
    }

    #[must_use]
    pub fn ok(self) -> HttpResponseBuilder {
        HttpResponse::Ok()
            .insert_header((actix_web::http::header::CACHE_CONTROL, self.control()))
            .take()
    }
}
