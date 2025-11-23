use axum::{http::StatusCode, response::IntoResponse};
use serde::{Serialize, Serializer};

pub trait AppError: Clone + Send + Sync + 'static {
  fn as_client_error(&self) -> ClientResponse<'_>;
  fn into_axum_response(self) -> axum::response::Response {
    AppErrorWrapper(self).into_response()
  }
}

#[derive(Serialize, Debug)]
pub struct ClientResponse<'s> {
  #[serde(serialize_with = "serialize_status_code")]
  pub status: StatusCode,
  pub message: String,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub details: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub request_id: Option<&'s str>,
}

impl ClientResponse<'_> {
  #[must_use]
  pub fn internal_server_error() -> Self {
    Self {
      status: StatusCode::INTERNAL_SERVER_ERROR,
      message: "Internal server error.".into(),
      details: None,
      request_id: None,
    }
  }
}

#[derive(Clone)]
pub struct AppErrorWrapper<E: AppError>(pub E);

impl<E: AppError> IntoResponse for AppErrorWrapper<E> {
  fn into_response(self) -> axum::response::Response {
    let mut response = ().into_response();
    response.extensions_mut().insert(self.0);
    response
  }
}

fn serialize_status_code<S>(code: &StatusCode, serializer: S) -> Result<S::Ok, S::Error>
where
  S: Serializer,
{
  code.as_u16().serialize(serializer)
}
