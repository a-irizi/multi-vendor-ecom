use derive_more::{AsRef, Deref};
use validator::ValidateEmail;

#[derive(AsRef, Deref, Clone)]
pub struct Email(String);

impl TryFrom<String> for Email {
  type Error = &'static str;

  fn try_from(value: String) -> Result<Self, Self::Error> {
    if !value.validate_email() {
      return Err("invalid email");
    }

    Ok(Email(value))
  }
}
