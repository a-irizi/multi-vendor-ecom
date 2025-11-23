use crate::domain::{
  email::Email, one_time_password::OTP, password::Password, user_name::UserName,
};

pub struct NewUser {
  pub name: UserName,
  pub password: Password,
  pub email: Email,
}

pub struct NewUserVerification {
  pub name: UserName,
  pub password: Password,
  pub email: Email,
  pub otp: OTP,
}
