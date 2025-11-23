use std::fmt::Debug;

use axum::response::{IntoResponse, Response};
use tower_http::trace::{DefaultMakeSpan, DefaultOnResponse};
use tracing::{Span, info, instrument};

use crate::{error::AppError, extractors::RequestId};

pub fn telemetry_mw() -> tower_http::trace::TraceLayer<
  tower_http::classify::SharedClassifier<tower_http::classify::ServerErrorsAsFailures>,
> {
  tower_http::trace::TraceLayer::new_for_http()
    .make_span_with(DefaultMakeSpan::new().include_headers(true))
    .on_response(DefaultOnResponse::new().include_headers(true))
}

#[allow(clippy::unused_async, clippy::missing_panics_doc)]
#[instrument(fields(server_error=tracing::field::Empty, user_error_body=tracing::field::Empty), skip_all)]
pub async fn main_response_mapper<E: AppError + Debug + Send + Sync + 'static>(
  res: Response,
  request_id: RequestId,
) -> Response {
  let app_error = res.extensions().get::<E>();
  let error_response = app_error.map(|e| {
    let mut client_error = e.as_client_error();
    Span::current().record("server_error", tracing::field::debug(e)).record(
      "user_error_body",
      serde_json::to_string(&client_error).expect("client error should be serializable"),
    );
    info!("server responded with error");
    client_error.request_id = Some(request_id.as_ref());
    (client_error.status, axum::Json(client_error)).into_response()
  });

  error_response.unwrap_or(res)
}
