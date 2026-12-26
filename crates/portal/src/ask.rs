use actix_web::FromRequest;
use actix_web::HttpRequest;
use actix_web::web;
use serde::de::DeserializeOwned;

/// A lookup read from `?q=<json>` on a GET, so the edge can key its cache on the URL,
/// or from the JSON body on a POST, which the bots and scripts still send.
pub struct Ask<T>(T);

impl<T> std::ops::Deref for Ask<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T> FromRequest for Ask<T>
where
    T: DeserializeOwned + 'static,
{
    type Error = actix_web::Error;
    type Future = futures::future::LocalBoxFuture<'static, Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, payload: &mut actix_web::dev::Payload) -> Self::Future {
        if req.method() == actix_web::http::Method::GET {
            Box::pin(std::future::ready(Ask::query(req.query_string())))
        } else {
            let body = web::Json::<T>::from_request(req, payload);
            Box::pin(async move { body.await.map(|json| Ask(json.into_inner())) })
        }
    }
}

impl<T> Ask<T>
where
    T: DeserializeOwned,
{
    fn query(query: &str) -> Result<Self, actix_web::Error> {
        web::Query::<std::collections::HashMap<String, String>>::from_query(query)?
            .get("q")
            .ok_or_else(|| actix_web::error::ErrorBadRequest("missing q"))
            .and_then(|q| serde_json::from_str(q).map_err(actix_web::error::ErrorBadRequest))
            .map(Ask)
    }
}
