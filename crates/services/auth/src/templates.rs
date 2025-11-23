use askama::Template;
use secrecy::{ExposeSecret, SecretBox};

use crate::domain::{one_time_password::OTP, user_name::UserName};

#[derive(Debug, Template)]
#[template(path = "otp_email.html")]
pub struct OtpEmailTemplate<'a> {
  pub name: &'a UserName,
  pub otp: OTP,
  pub otp_expiration_sec: i64,
}
