mod db;
mod error;
mod handlers;
mod models;
mod money;
mod services;
mod store;

use std::sync::Arc;

use axum::{
 Router, extract::{Request, State}, http::{ StatusCode, header}, middleware::{Next, from_fn_with_state}, response::{Response}, routing::{get, post},
};

use tracing_subscriber::EnvFilter;

use store::AccountStore;

use crate::{
    handlers::{
        account::{create_account, get_balance, transfer},
        token::{get_token, verify_token},
    },
    models::{
        account::{CreateAccountReq}
    },
    services::{account_service::AccountService, token_service::TokenService},
};

#[derive(Clone)]
pub struct AppState {
    pub account_service: Arc<AccountService>,
    pub account_store: Arc<AccountStore>,
    pub token_service: Arc<TokenService>,
}

// impl Clone for AppState {
//     fn clone(&self) -> Self {
//         Self {
//             account_service: self.account_service.clone(),
//             account_store: self.account_store.clone(),
//             token_service: self.token_service.clone(),
//         }
//     }
// }

async fn health() -> &'static str {
    "ok"
}

#[tokio::main(flavor = "multi_thread", worker_threads = 8)]
async fn main() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    tracing_subscriber::fmt().with_env_filter(filter).init();

    let db_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://payments.db".into());

    let pool = db::init_pool(&db_url).await.expect("db init");

    let clone2 = pool.clone();

    let app_state = AppState {
        account_service: Arc::new(AccountService::new()),
        account_store: Arc::new(AccountStore::new(pool)),
        token_service: Arc::new(TokenService::new()),
    };
    let store2 = AccountStore::new(clone2);

    

pub async fn auth_middleware(
    State(state): State<AppState>,
    mut req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    // 1. Достаём заголовок Authorization: Bearer <token>
    let auth_header = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok());

    let token = match auth_header.and_then(|h| h.strip_prefix("Bearer ")) {
        Some(t) => t,
        None => return Err(StatusCode::UNAUTHORIZED),
    };

    // 2. Валидируем JWT (и проверяем, что это именно access-токен)
    let claims = state.token_service.verify_access_token(token)
        .map_err(|_| StatusCode::UNAUTHORIZED)?;

    if claims.typ != "access" {
       return Err(StatusCode::UNAUTHORIZED);
    }

    // 3. Кладём claims в extensions, чтобы хендлеры могли их прочитать
    req.extensions_mut().insert(claims);

    Ok(next.run(req).await)
}

    let app = Router::new()
        .route("/health", get(health))
        .route("/accounts", post(create_account))
        .route("/accounts/:id/balance", get(get_balance))
        .route("/transfers", post(transfer))
        .route("/get_token/:id", get(get_token))
        .route("/verify_token/:token", get(verify_token))
        .route(
            "/auth_health",
            get(health).layer(from_fn_with_state(app_state.clone(), auth_middleware)),
        )
        .with_state(app_state);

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
