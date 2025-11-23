use std::sync::Arc;

use axum::http::StatusCode;
use lib_web::error::{AppError, ClientResponse};
use tower_governor::GovernorError;

#[derive(Debug, Clone, thiserror::Error)]
pub enum Error {
  #[error(transparent)]
  Governor(#[from] Arc<GovernorError>),
}

pub fn rate_limit_error_handler(governor_error: GovernorError) -> axum::response::Response {
  let error: Error = Arc::new(governor_error).into();
  error.into_axum_response()
}

impl AppError for Error {
  fn as_client_error(&self) -> lib_web::error::ClientResponse<'_> {
    match self {
      Error::Governor(governor) => match governor.as_ref() {
        GovernorError::TooManyRequests { wait_time, .. } => ClientResponse {
          status: StatusCode::TOO_MANY_REQUESTS,
          message: "Request rate limit exceeded.".into(),
          details: Some(format!("Try again after {wait_time}s")),
          request_id: None,
        },
        GovernorError::Other { code, msg, .. } => ClientResponse {
          status: *code,
          message: msg.as_deref().unwrap_or("Request rate limit exceeded.").into(),
          details: None,
          request_id: None,
        },
        GovernorError::UnableToExtractKey => ClientResponse::internal_server_error(),
      },
    }
  }
}
