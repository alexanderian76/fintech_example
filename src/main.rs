mod db;
mod error;
mod money;
mod store;
mod models;
mod services;

use axum::{extract::{Path, State}, routing::{get, post}, Json, Router};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use tracing_subscriber::EnvFilter;
use uuid::Uuid;

use error::AppError;
use money::{from_minor, to_minor};
use store::AccountStore;

use crate::{models::{account::{CreateAccountReq, CreateAccountResp}, transfer::{TransferReq, TransferResp}}, services::account_service::{create_account, get_balance, transfer}};



async fn health() -> &'static str { "ok" }


#[tokio::main(flavor = "multi_thread", worker_threads = 8)]
async fn main() {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info"));

    
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .init();

    let db_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite://payments.db".into());

    let pool = db::init_pool(&db_url).await.expect("db init");
    let clone = pool.clone();
    let clone2 = pool.clone();
    let store = AccountStore::new(clone);
    let store2 = AccountStore::new(clone2);

    let app = Router::new()
      //  .route("/health", get(health))
        .route("/accounts", post(create_account))
        .route("/accounts/:id/balance", get(get_balance))
        .route("/transfers", post(transfer))
        .with_state(store);



    let app2 = Router::new()
        .route("/health", get(health))
       // .route("/accounts", post(create_account))
      //  .route("/accounts/:id/balance", get(get_balance))
      //  .route("/transfers", post(transfer))
        .with_state(store2);


    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    tracing::info!("listening on 0.0.0.0:8080");

    let listener2 = tokio::net::TcpListener::bind("0.0.0.0:1234").await.unwrap();
    tracing::info!("listening on 0.0.0.0:1234");

  //  axum::serve(listener2, app2).await.unwrap();
  //  axum::serve(listener, app).await.unwrap();

    let t0 = tokio::task::spawn(async move { axum::serve(listener2, app2).await.unwrap() });
    let t1 = tokio::task::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let _ = tokio::join!(t0, t1);
}