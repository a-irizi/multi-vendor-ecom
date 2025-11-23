use std::sync::Arc;

pub fn err_unexpected(error: anyhow::Error) -> crate::Error {
  crate::Error::Unexpected(Arc::new(error))
}

pub fn format_duration(seconds: i64) -> String {
  if seconds < 60 {
    format!("{seconds} seconds")
  } else if seconds < 3600 {
    let minutes = seconds / 60;
    let secs = seconds % 60;
    if secs == 0 {
      format!("{minutes} minutes")
    } else {
      format!("{minutes} minutes and {secs} seconds")
    }
  } else {
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    format!("{hours} hours and {minutes} minutes")
  }
}
