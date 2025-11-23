use anyhow::Context;
use axum::{
  Json,
  extract::State,
  http::StatusCode,
  response::{ErrorResponse, IntoResponse},
};
use fred::prelude::Client;
use mongodb::bson::doc;
use serde_json::json;
use tracing::instrument;

use crate::{
  controller::auth::{
    otp::{check_otp_restrictions, send_otp, track_otp_requests},
    types::UserCreationBody,
  },
  ctx::UsersCollection,
  domain::{email::Email, new_user::NewUser},
  email_worker::EmailQueue,
  util::err_unexpected,
};

#[utoipa::path(
  post,
  path = "/users",
  responses(
    (status = 200, description = "user registered successfully."),
    (status = CONFLICT, description = "user with given email already exists.")
  ),
)]
#[instrument(skip_all)]
pub async fn register_user(
  users_collection: State<UsersCollection>,
  redis_client: State<Client>,
  email_queue: State<EmailQueue>,
  Json(new_user_body): Json<UserCreationBody>,
) -> Result<impl IntoResponse, ErrorResponse> {
  let new_user: NewUser = new_user_body.try_into()?;
  let exists =
    check_user_exists(&new_user.email, &users_collection).await.map_err(err_unexpected)?;
  if exists {
    return Err(
      crate::Error::BadRequest {
        message: "user with given email already exists.".into(),
        details: Some("try to login with the given email instead or try a different email.".into()),
      }
      .into(),
    );
  }

  check_otp_restrictions(&new_user.email, &redis_client).await?;
  track_otp_requests(&new_user.email, &redis_client).await?;
  send_otp(new_user.email, new_user.name, &email_queue, &redis_client)
    .await
    .map_err(err_unexpected)?;

  Ok((
    StatusCode::OK,
    Json(json!({"message": "OTP sent to your email. Please verify your account."})),
  ))
}

#[instrument(skip_all)]
async fn check_user_exists(
  email: &Email,
  collection: &UsersCollection,
) -> Result<bool, anyhow::Error> {
  collection
    .find_one(doc! {"email": email.as_ref()})
    .projection(doc! {"_id": 1})
    .await
    .map(|record| record.is_some())
    .context("Failed to check if user exists by email.")
}
