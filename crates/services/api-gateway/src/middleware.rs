use axum::{body::Body, http::Request, middleware::Next, response::Response};
use lib_web::extractors::RequestId;

pub(crate) async fn main_response_mapper_mw(request_id: RequestId, response: Response) -> Response {
  lib_web::middleware::main_response_mapper::<crate::error::Error>(response, request_id).await
}

pub(crate) async fn add_request_id_mw(mut req: Request<Body>, next: Next) -> Response {
  req.headers_mut().insert(
    "X-REQUEST-ID",
    uuid::Uuid::new_v4().to_string().try_into().expect("Failed to convert UUID v4 to HeaderValue"),
  );

  next.run(req).await
}
