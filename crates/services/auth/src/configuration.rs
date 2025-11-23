use std::{env, path::PathBuf};

use anyhow::Context;
use mongodb::options::{ClientOptions, Credential, ServerAddress};
use secrecy::{ExposeSecret, SecretString};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Settings {
  pub server: AppSettings,
  pub database: DatabaseSettings,
  pub in_memory_database: InMemoryDatabaseSettings,
  pub email: EmailSettings,
}

#[derive(Deserialize)]
pub struct AppSettings {
  pub port: u16,
  pub host: String,
}

#[derive(Deserialize)]
pub struct DatabaseSettings {
  pub username: String,
  pub password: SecretString,
  pub host: String,
  pub port: u16,
  pub database_name: String,
  pub authentication_database_name: String,
}

impl DatabaseSettings {
  pub fn with_db(&self) -> ClientOptions {
    ClientOptions::builder()
      .credential(Some(
        Credential::builder()
          .username(Some(self.username.clone()))
          .password(Some(self.password.expose_secret().to_owned()))
          .source(Some(self.authentication_database_name.clone()))
          .build(),
      ))
      .hosts(vec![ServerAddress::Tcp { host: self.host.clone(), port: Some(self.port) }])
      .default_database(Some(self.database_name.clone()))
      .build()
  }
}

#[derive(Deserialize)]
pub struct InMemoryDatabaseSettings {
  pub host: String,
  pub port: u16,
}

impl InMemoryDatabaseSettings {
  pub fn connection_info(&self) -> anyhow::Result<fred::types::config::Config> {
    use fred::prelude::*;

    let url = format!("redis://{host}:{port}", host = self.host, port = self.port);

    let mut config =
      Config::from_url(&url).context("Failed to construct redis connection config")?;
    config.tracing.enabled = true;
    Ok(config)
  }
}

#[derive(Deserialize)]
pub struct EmailSettings {
  pub secure: bool,
  pub host: String,
  pub port: u16,
  pub username: Option<String>,
  pub password: Option<SecretString>,
  pub sender_email: String,
  pub sender_name: Option<String>,
}

pub fn load_settings() -> Result<Settings, config::ConfigError> {
  let package_name = env!("CARGO_PKG_NAME").to_uppercase();

  let manifest_path: PathBuf = env::var(format!("{package_name}_CONFIG_DIR")).map_or_else(
    |_| {
      let manifest_path: PathBuf = env!("CARGO_MANIFEST_PATH").into();

      manifest_path.parent().expect("manifest file path is empty").join("configuration")
    },
    std::convert::Into::into,
  );

  let config_base_dir = manifest_path;

  let environment =
    env::var(format!("{package_name}_ENVIRONMENT")).unwrap_or_else(|_| "base".to_string());

  let settings = config::Config::builder()
    .add_source(config::File::from(config_base_dir.join("base.yaml")))
    .add_source(config::File::from(config_base_dir.join(format!("{environment}.yaml"))))
    .add_source(
      config::Environment::with_prefix(&package_name).prefix_separator("_").separator("__"),
    )
    .build()?;

  settings.try_deserialize()
}
