use anyhow::Context;
use askama::Template;
use fred::{
  prelude::{Client, KeysInterface, TransactionInterface},
  types::Expiration,
};
use secrecy::ExposeSecret;

use crate::{
  domain::{email::Email, one_time_password::OTP, user_name::UserName},
  email_worker::{EmailMessage, EmailQueue},
  templates::OtpEmailTemplate,
  util::format_duration,
};

const OTP_SPAM_LOCK_EXPIRATION_SECONDS: i64 = 60 * 60; // one hour
const OTP_EXPIRATION_SECONDS: i64 = 5 * 60; // 5 minutes
const OTP_COOLDOWN_EXPIRATION_SECONDS: i64 = 60; // 1 minutes

#[tracing::instrument(skip_all)]
pub async fn check_otp_restrictions(
  recipient_email: &Email,
  redis_client: &Client,
) -> crate::Result<()> {
  let lock_ttl = redis_client
    .ttl::<i64, _>(otp_lock_key(recipient_email))
    .await
    .context("Failed to run OTP lock command")?;
  if lock_ttl > 0 {
    return Err(crate::Error::TooManyRequests {
      message: "Account locked due to multiple failed attempts".to_string(),
      details: Some(format!("Try again after {ttl}", ttl = format_duration(lock_ttl))),
    });
  }

  let spam_ttl = redis_client
    .ttl::<i64, _>(otp_spam_lock_key(recipient_email))
    .await
    .context("Failed to run OTP spam command")?;
  if spam_ttl > 0 {
    return Err(crate::Error::TooManyRequests {
      message: "Too many OTP requests".to_string(),
      details: Some(format!("Try again after {ttl}", ttl = format_duration(spam_ttl))),
    });
  }

  let cool_down_ttl = redis_client
    .ttl::<i64, _>(otp_cooldown_key(recipient_email))
    .await
    .context("Failed to run OTP cool down command")?;
  if cool_down_ttl > 0 {
    return Err(crate::Error::TooManyRequests {
      message: "OTP cool down still active".to_string(),
      details: Some(format!("Try again after {ttl}", ttl = format_duration(cool_down_ttl))),
    });
  }

  Ok(())
}

#[tracing::instrument(skip_all)]
pub async fn track_otp_requests(
  recipient_email: &Email,
  redis_client: &Client,
) -> crate::Result<()> {
  let count_key = otp_request_count_key(recipient_email);
  let transaction = redis_client.multi();
  transaction.incr::<(), _>(&count_key).await.context("Failed to increment OTP request count")?;
  transaction
    .expire::<(), _>(count_key, OTP_SPAM_LOCK_EXPIRATION_SECONDS, None)
    .await
    .context("Failed to set OTP request count expiration")?;
  let (count, ..) = transaction
    .exec::<(i64, ())>(true)
    .await
    .context("Failed to execute OTP request count increment and expiration transaction")?;

  if count > 2 {
    redis_client
      .set::<(), _, _>(
        otp_spam_lock_key(recipient_email),
        "locked",
        Some(Expiration::EX(OTP_SPAM_LOCK_EXPIRATION_SECONDS)),
        None,
        false,
      )
      .await
      .context("Failed to set OTP spam lock")?;

    return Err(crate::Error::TooManyRequests {
      message: "Too many OTP requests".to_string(),
      details: Some(format!(
        "Try again after {}",
        format_duration(OTP_SPAM_LOCK_EXPIRATION_SECONDS)
      )),
    });
  }

  Ok(())
}

#[tracing::instrument(skip_all)]
pub async fn send_otp(
  recipient_email: Email,
  name: UserName,
  email_queue: &EmailQueue,
  redis_client: &Client,
) -> anyhow::Result<()> {
  let otp = OTP::new();

  tokio::try_join!(
    send_otp_email(recipient_email.clone(), name.clone(), otp.clone(), email_queue),
    store_otp_and_cool_down(&recipient_email, &otp, redis_client),
  )?;

  Ok(())
}

#[tracing::instrument(skip_all)]
async fn send_otp_email(
  recipient_email: Email,
  name: UserName,
  otp: OTP,
  email_queue: &EmailQueue,
) -> anyhow::Result<()> {
  let otp_template =
    OtpEmailTemplate { otp, name: &name, otp_expiration_sec: OTP_EXPIRATION_SECONDS }
      .render()
      .context("Failed to render OTP email template.")?;

  let msg = EmailMessage {
    recipient_email,
    recipient_name: Some(name.unwrap()),
    subject: "Verify Your Email".to_string(),
    body: otp_template,
  };
  email_queue.send(msg).await.context("Failed to send OTP email")?;

  Ok(())
}

#[tracing::instrument(skip_all)]
async fn store_otp_and_cool_down(
  recipient_email: &Email,
  otp: &OTP,
  redis_client: &Client,
) -> anyhow::Result<()> {
  tokio::try_join!(
    store_otp(recipient_email, otp, redis_client),
    store_otp_cool_down(recipient_email, redis_client),
  )?;

  Ok(())
}

#[tracing::instrument(skip_all)]
async fn store_otp(
  recipient_email: &Email,
  otp: &OTP,
  redis_client: &Client,
) -> anyhow::Result<()> {
  redis_client
    .set::<(), _, _>(
      otp_key(recipient_email),
      *otp.expose_secret(),
      Some(Expiration::EX(OTP_EXPIRATION_SECONDS)),
      None,
      false,
    )
    .await
    .context("Failed to set OTP code in redis")?;

  Ok(())
}

#[tracing::instrument(skip_all)]
async fn store_otp_cool_down(recipient_email: &Email, redis_client: &Client) -> anyhow::Result<()> {
  redis_client
    .set::<(), _, _>(
      otp_cooldown_key(recipient_email),
      "true",
      Some(Expiration::EX(OTP_COOLDOWN_EXPIRATION_SECONDS)),
      None,
      false,
    )
    .await
    .context("Failed to set OTP code cooldown in redis")?;

  Ok(())
}

fn otp_key(recipient_email: &Email) -> String {
  format!("otp:{}", recipient_email.as_ref())
}

fn otp_cooldown_key(recipient_email: &Email) -> String {
  format!("otp_cool_down:{}", recipient_email.as_ref())
}

fn otp_request_count_key(recipient_email: &Email) -> String {
  format!("otp_request_count:{}", recipient_email.as_ref())
}

fn otp_spam_lock_key(recipient_email: &Email) -> String {
  format!("otp_spam_lock:{}", recipient_email.as_ref())
}

fn otp_lock_key(recipient_email: &Email) -> String {
  format!("otp_lock:{}", recipient_email.as_ref())
}
