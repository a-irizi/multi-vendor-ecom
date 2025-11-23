use derive_more::{Deref, From};
use tokio::sync::mpsc;

use crate::{domain::email::Email, email_client::EmailClient};

#[derive(Clone, Deref, From)]
pub struct EmailQueue(mpsc::Sender<EmailMessage>);

pub struct EmailWorker {
  rx: mpsc::Receiver<EmailMessage>,
  email_client: EmailClient,
}

impl EmailWorker {
  pub fn new(rx: mpsc::Receiver<EmailMessage>, email_client: EmailClient) -> Self {
    Self { rx, email_client }
  }

  pub async fn run_until_stopped(mut self) {
    tracing::debug!("started email worker");
    while let Some(request) = self.rx.recv().await {
      let _ = self
        .email_client
        .send_email(&request.recipient_email, request.recipient_name, request.subject, request.body)
        .await
        .inspect_err(|e| tracing::warn!(cause = ?e, "Failed to send email"));
    }
  }
}

pub struct EmailMessage {
  pub recipient_email: Email,
  pub recipient_name: Option<String>,
  pub subject: String,
  pub body: String,
}
