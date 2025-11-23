use secrecy::{SecretBox, SecretString};
use serde::Deserialize;
use utoipa::ToSchema;

use crate::domain::{
  email::Email,
  new_user::{NewUser, NewUserVerification},
  one_time_password::OTP,
  password::Password,
  user_name::UserName,
};

#[derive(Debug, Deserialize, ToSchema)]
pub struct UserCreationBody {
  #[schema(min_length = 3)]
  pub name: String,
  pub email: String,
  #[schema(value_type = String, min_length = 8)]
  pub password: SecretString,
}

impl TryFrom<UserCreationBody> for NewUser {
  type Error = crate::Error;

  fn try_from(value: UserCreationBody) -> Result<Self, Self::Error> {
    let name: UserName = value.name.try_into().map_err(|e: &str| crate::Error::BadRequest {
      message: "invalid user name".into(),
      details: Some(e.into()),
    })?;
    let email: Email = value.email.try_into().map_err(|e: &str| crate::Error::BadRequest {
      message: "invalid user email.".into(),
      details: Some(e.into()),
    })?;
    let password: Password = value.password.try_into().map_err(|e: &str| {
      crate::Error::BadRequest { message: "invalid user password.".into(), details: Some(e.into()) }
    })?;

    Ok(NewUser { name, password, email })
  }
}

#[derive(Deserialize)]
pub struct UserVerificationBody {
  pub name: String,
  pub email: String,
  pub password: SecretString,
  pub otp: SecretBox<u32>,
}

impl TryFrom<UserVerificationBody> for NewUserVerification {
  type Error = crate::Error;

  fn try_from(value: UserVerificationBody) -> Result<Self, Self::Error> {
    let name: UserName = value.name.try_into().map_err(|e: &str| crate::Error::BadRequest {
      message: "invalid user name".into(),
      details: Some(e.into()),
    })?;
    let email: Email = value.email.try_into().map_err(|e: &str| crate::Error::BadRequest {
      message: "invalid user email.".into(),
      details: Some(e.into()),
    })?;
    let password: Password = value.password.try_into().map_err(|e: &str| {
      crate::Error::BadRequest { message: "invalid user password.".into(), details: Some(e.into()) }
    })?;
    let otp: OTP = value.otp.try_into().map_err(|e: &str| crate::Error::BadRequest {
      message: "invalid OTP.".to_string(),
      details: Some(e.into()),
    })?;

    Ok(Self { name, password, email, otp })
  }
}
