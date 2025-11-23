use axum::response::Response;
use lib_web::extractors::RequestId;

pub(crate) async fn main_response_mapper_mw(request_id: RequestId, response: Response) -> Response {
  lib_web::middleware::main_response_mapper::<crate::error::Error>(response, request_id).await
}
