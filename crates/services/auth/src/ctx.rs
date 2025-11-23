use axum::extract::FromRef;
use derive_more::{AsRef, Deref, From};
use fred::prelude::Client;
use mongodb::{Collection, bson::Document};

use crate::email_worker::EmailQueue;

#[derive(Clone, FromRef)]
pub struct Ctx {
  pub users: UsersCollection,
  pub in_memory_database: Client,
  pub email_queue: EmailQueue,
}
#[derive(Clone, AsRef, Deref, From)]
pub struct UsersCollection(Collection<Document>);
