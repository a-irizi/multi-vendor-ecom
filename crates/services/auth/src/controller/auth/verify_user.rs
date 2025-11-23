use axum::{
  Json,
  response::{ErrorResponse, IntoResponse},
};

use crate::{controller::auth::types::UserVerificationBody, domain::new_user::NewUserVerification};

pub async fn verify_user(
  Json(user_verification_body): Json<UserVerificationBody>,
) -> Result<impl IntoResponse, ErrorResponse> {
  let user_verification: NewUserVerification = user_verification_body.try_into()?;

  Ok(())
}
