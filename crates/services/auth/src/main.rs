mod configuration;
mod controller;
mod ctx;
mod domain;
mod email_client;
mod email_worker;
mod error;
mod middleware;
mod templates;
mod util;

use anyhow::Context;
use axum::{Router, routing::get};
use fred::prelude::{ClientLike, KeysInterface};
use rustls::crypto::CryptoProvider;
use tokio::sync::mpsc;
use tracing::info;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::{
  configuration::load_settings,
  controller::ApiDoc,
  ctx::Ctx,
  email_client::EmailClient,
  email_worker::{EmailMessage, EmailQueue, EmailWorker},
};

pub use self::error::{Error, Result};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
  lib_core::telemetry::init();

  let settings = load_settings().context("Failed to load configuration")?;

  CryptoProvider::install_default(rustls::crypto::ring::default_provider()).unwrap();
  let client = mongodb::Client::with_options(settings.database.with_db()).unwrap();

  let redis_client = settings.in_memory_database.connection_info()?;
  let redis_client = fred::prelude::Builder::from_config(redis_client).build()?;
  redis_client.init().await?;

  let a: Option<String> = redis_client.get("anass").await?;

  tracing::info!("a {a:?}");

  let email_client: EmailClient =
    settings.email.try_into().context("Failed to construct EmailClient")?;
  let (tx, rx) = mpsc::channel::<EmailMessage>(1_000);
  let email_worker = EmailWorker::new(rx, email_client);

  let ctx: Ctx = Ctx {
    users: client.database(&settings.database.database_name).collection("users").into(),
    in_memory_database: redis_client,
    email_queue: tx.into(),
  };

  let app = Router::new()
    .merge(SwaggerUi::new("/api/docs/swagger-ui").url("/api/docs/openapi.json", ApiDoc::openapi()))
    .route("/", get(async || "Hello from auth"))
    .nest("/users", controller::routes())
    .layer(axum::middleware::map_response(crate::middleware::main_response_mapper_mw))
    .with_state(ctx);
  let application = lib_web::startup::run(app, (settings.server.host, settings.server.port));

  // In some test or main function:
  println!("anyhow::Error size: {}", size_of::<anyhow::Error>());
  println!(
    "Result<i64, anyhow::Error> size: {}",
    size_of::<core::result::Result<i64, anyhow::Error>>()
  );

  tokio::select! {
    _ = application => {tracing::info!("application closed")}
    _ = email_worker.run_until_stopped() => {tracing::info!("email worker closed")}
  };

  Ok(())
}
