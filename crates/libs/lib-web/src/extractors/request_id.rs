use std::ops::Deref;

use axum::{
  extract::{FromRequest, FromRequestParts},
  http::StatusCode,
  response::IntoResponse,
};
use tracing::info;

pub struct RequestId(String);

impl AsRef<str> for RequestId {
  fn as_ref(&self) -> &str {
    &self.0
  }
}
impl Deref for RequestId {
  type Target = str;

  fn deref(&self) -> &Self::Target {
    self.as_ref()
  }
}

pub enum RequestIdExtractionError {
  HeaderNotFound,
  InvalidUTF8,
}

impl IntoResponse for RequestIdExtractionError {
  fn into_response(self) -> axum::response::Response {
    let mut response = StatusCode::INTERNAL_SERVER_ERROR.into_response();
    *response.body_mut() = "internal server error".into();
    response
  }
}

impl<S> FromRequestParts<S> for RequestId
where
  S: Send + Sync,
{
  type Rejection = RequestIdExtractionError;

  async fn from_request_parts(
    parts: &mut axum::http::request::Parts,
    _state: &S,
  ) -> Result<Self, Self::Rejection> {
    let header =
      parts.headers.get("X-REQUEST-ID").ok_or(RequestIdExtractionError::HeaderNotFound)?;

    header.to_str().map(|request_id| RequestId(request_id.to_owned())).map_err(|_| {
      info!("request id header does not exist");
      RequestIdExtractionError::InvalidUTF8
    })
  }
}
