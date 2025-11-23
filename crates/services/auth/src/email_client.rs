use anyhow::Context;
use lettre::{
  AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
  message::{Mailbox, header::ContentType},
  transport::smtp::authentication::Credentials,
};
use secrecy::ExposeSecret;

use crate::{configuration::EmailSettings, domain::email::Email};

#[derive(Clone)]
pub struct EmailClient {
  sender: Mailbox,
  smtp_client: AsyncSmtpTransport<Tokio1Executor>,
}

impl TryFrom<EmailSettings> for EmailClient {
  type Error = anyhow::Error;

  fn try_from(settings: EmailSettings) -> Result<Self, Self::Error> {
    let credentials = Credentials::new(
      settings.username.as_deref().unwrap_or_default().to_string(),
      settings.password.map(|secret| secret.expose_secret().to_string()).unwrap_or_default(),
    );
    let smtp_client: AsyncSmtpTransport<Tokio1Executor> = if settings.secure {
      AsyncSmtpTransport::<Tokio1Executor>::relay(&settings.host)?
        .port(settings.port)
        .credentials(credentials)
        .build()
    } else {
      AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous("127.0.0.1")
        .port(1025)
        .credentials(credentials)
        .build()
    };

    let sender = Mailbox::new(
      settings.sender_name,
      settings
        .sender_email
        .parse()
        .context("sender email could not be parsed as lettre Address")?,
    );

    Ok(Self { sender, smtp_client })
  }
}

impl EmailClient {
  #[tracing::instrument(skip_all)]
  pub async fn send_email(
    &self,
    recipient_email: &Email,
    recipient_name: Option<impl Into<String>>,
    subject: impl Into<String>,
    body: impl Into<String>,
  ) -> anyhow::Result<()> {
    self
      .send_email_inner(
        recipient_email,
        recipient_name.map(std::convert::Into::into),
        subject.into(),
        body.into(),
      )
      .await
  }

  async fn send_email_inner(
    &self,
    recipient_email: &Email,
    recipient_name: Option<String>,
    subject: String,
    body: String,
  ) -> anyhow::Result<()> {
    let message = Message::builder()
      .from(self.sender.clone())
      .to(Mailbox::new(
        recipient_name,
        recipient_email.parse().context("recipient email could not be parsed as lettre Address")?,
      ))
      .subject(subject)
      .header(ContentType::TEXT_HTML)
      .body(body)
      .context("Failed to build OTP email message")?;

    self.smtp_client.send(message).await.context("Failed to send email")?;

    Ok(())
  }
}
