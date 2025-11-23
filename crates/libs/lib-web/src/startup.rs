use std::net::SocketAddr;

use anyhow::Context;
use axum::Router;
use tokio::net::ToSocketAddrs;

use crate::middleware;

pub async fn run(app: Router, addr: impl ToSocketAddrs) -> anyhow::Result<()> {
  let app = app.layer(middleware::telemetry_mw());

  let listener = tokio::net::TcpListener::bind(addr).await.context("Failed to bind port")?;

  tracing::info!(
    "listening on {}",
    listener.local_addr().context("Failed to get local address of listener")?
  );

  axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>())
    .await
    .context("Failed to serve app")?;

  Ok(())
}
