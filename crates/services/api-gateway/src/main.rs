mod error;
mod middleware;

use axum::{Router, http::HeaderValue, routing::get};
use axum_reverse_proxy::ReverseProxy;
use tower_governor::{
  GovernorLayer, governor::GovernorConfigBuilder, key_extractor::SmartIpKeyExtractor,
};

use crate::error::rate_limit_error_handler;

#[tokio::main]
async fn main() {
  lib_core::telemetry::init();
  let auth_proxy = ReverseProxy::new("/", "http://localhost:6002");

  let governor_conf = GovernorConfigBuilder::default()
    .key_extractor(SmartIpKeyExtractor)
    .per_second(15 * 60)
    .burst_size(1_000)
    .use_headers()
    .finish()
    .unwrap();

  let health_app = Router::new().route("/gateway-health", get(async || "welcome to api-gateway"));
  let rate_limited_app = Router::new()
    .merge(auth_proxy)
    .layer(GovernorLayer::new(governor_conf).error_handler(rate_limit_error_handler));

  let app = Router::new()
    .merge(rate_limited_app)
    .layer(axum::middleware::map_response(crate::middleware::main_response_mapper_mw))
    .merge(health_app)
    .layer(
      tower_http::cors::CorsLayer::new()
        .allow_origin("http://localhost:3000".parse::<HeaderValue>().unwrap())
        .allow_headers([axum::http::header::AUTHORIZATION, axum::http::header::CONTENT_TYPE])
        .allow_credentials(true),
    )
    .layer(axum::middleware::from_fn(crate::middleware::add_request_id_mw));

  lib_web::startup::run(app, "127.0.0.1:6001").await.unwrap();
}
