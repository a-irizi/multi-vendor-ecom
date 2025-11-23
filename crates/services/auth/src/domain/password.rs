use derive_more::{AsRef, Deref};
use secrecy::{ExposeSecret, SecretString};

#[derive(Debug, AsRef, Deref)]
pub struct Password(SecretString);

impl TryFrom<SecretString> for Password {
  type Error = &'static str;

  fn try_from(value: SecretString) -> Result<Self, Self::Error> {
    if value.expose_secret().len() < 8 {
      return Err("password must contain at least 8 characters.");
    }

    Ok(Password(value))
  }
}
