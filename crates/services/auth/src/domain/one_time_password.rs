use std::ops::RangeInclusive;

use derive_more::{AsRef, Deref};
use secrecy::{ExposeSecret, SecretBox};

pub const OTP_RANGE: RangeInclusive<u32> = 10_000..=99_999;

#[derive(AsRef, Deref, Clone, Debug)]
pub struct OTP(SecretBox<u32>);

impl OTP {
  pub fn new() -> Self {
    let otp = SecretBox::new(Box::new(rand::random_range(OTP_RANGE)));
    Self(otp)
  }
}

impl TryFrom<SecretBox<u32>> for OTP {
  type Error = &'static str;

  fn try_from(value: SecretBox<u32>) -> Result<Self, Self::Error> {
    if !OTP_RANGE.contains(value.expose_secret()) {
      return Err("Invalid OTP value.");
    }

    Ok(OTP(value))
  }
}
