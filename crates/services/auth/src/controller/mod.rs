use axum::{Router, routing::post};
use utoipa::OpenApi;

use crate::ctx::Ctx;

mod auth;

#[derive(OpenApi)]
#[openapi(paths(auth::register_user))]
pub struct ApiDoc;

pub fn routes() -> Router<Ctx> {
  Router::new().route("/", post(auth::register_user))
}
