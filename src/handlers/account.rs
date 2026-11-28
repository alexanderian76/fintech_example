// src/api/transfer_handler.rs
use crate::{CreateAccountReq, error::AppError, models::{balance::{self, BalanceResp}, transfer::{TransferReq, TransferResp}}, money::to_minor};
use axum::{Json, extract::{Path, State}};
use rust_decimal::Decimal;
use uuid::Uuid;

use crate::{AppState, models::account::CreateAccountResp};


pub async fn create_account(
    State(state): State<AppState>,
    Json(req): Json<CreateAccountReq>,
) -> Result<Json<CreateAccountResp>, AppError> {
    let res = state
        .account_service
        .create_account(state.account_store, Json(req))
        .await?;

    Ok(Json(CreateAccountResp {
        id: res.id,
    }))
}

pub async fn get_balance(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<BalanceResp>, AppError> {
    let res = state
        .account_service
        .get_balance(state.account_store, id)
        .await?;

    Ok(Json(BalanceResp {
        balance: res.balance.to_string()
    }))
}

pub async fn transfer(
    State(state): State<AppState>,
    Json(req): Json<TransferReq>,
) -> Result<Json<TransferResp>, AppError> {
    let res = state
        .account_service
        .transfer(state.account_store, Json(req))
        .await?;

    Ok(Json(TransferResp {
        id: res.id,
        status: res.status.clone(),
        idempotent_replay: res.idempotent_replay,
    }))
}