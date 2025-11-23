use std::{fmt::Debug, sync::Arc};

use axum::{http::StatusCode, response::IntoResponse};
use lib_web::error::{AppError, ClientResponse};

pub type Result<T> = core::result::Result<T, Error>;

#[derive(Clone, Debug, thiserror::Error)]
pub enum Error {
  #[error("{message}")]
  BadRequest { message: String, details: Option<String> },
  #[error("{message}")]
  Conflict { message: String, details: Option<String> },
  #[error("{message}")]
  TooManyRequests { message: String, details: Option<String> },
  #[error(transparent)]
  Unexpected(#[from] Arc<anyhow::Error>),
}

impl From<anyhow::Error> for Error {
  fn from(error: anyhow::Error) -> Self {
    Error::Unexpected(Arc::new(error))
  }
}

impl IntoResponse for Error {
  fn into_response(self) -> axum::response::Response {
    self.into_axum_response()
  }
}

impl AppError for Error {
  fn as_client_error(&self) -> lib_web::error::ClientResponse<'_> {
    match self {
      Error::BadRequest { message, details } => ClientResponse {
        status: StatusCode::BAD_REQUEST,
        message: message.clone(),
        details: details.clone(),
        request_id: None,
      },
      Error::Conflict { message, details } => ClientResponse {
        status: StatusCode::CONFLICT,
        message: message.clone(),
        details: details.clone(),
        request_id: None,
      },
      Error::TooManyRequests { message, details } => ClientResponse {
        status: StatusCode::TOO_MANY_REQUESTS,
        message: message.clone(),
        details: details.clone(),
        request_id: None,
      },
      Error::Unexpected(_) => ClientResponse::internal_server_error(),
    }
  }
}
