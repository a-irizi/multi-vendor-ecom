use derive_more::{AsRef, Deref};

pub(crate) const MIN_NAME_LENGTH: usize = 3;

#[derive(AsRef, Deref, Debug, Clone)]
pub struct UserName(String);

impl UserName {
  pub fn unwrap(self) -> String {
    self.0
  }
}

impl TryFrom<String> for UserName {
  type Error = &'static str;

  fn try_from(value: String) -> Result<Self, Self::Error> {
    let trimmed_value = value.trim();

    if trimmed_value.trim().is_empty() {
      return Err("user name cannot be empty.");
    }

    if trimmed_value.len() < MIN_NAME_LENGTH {
      return Err("user name must contain at least 3 characters.");
    }

    Ok(Self(if trimmed_value.len() == value.len() { value } else { trimmed_value.to_string() }))
  }
}
