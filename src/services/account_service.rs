

use std::sync::Arc;

use axum::{Json, extract::{Path, State}};
use rust_decimal::Decimal;
use serde::Serialize;
use uuid::Uuid;

use crate::{error::AppError, models::{account::{CreateAccountReq, CreateAccountResp}, balance::BalanceResp, transfer::{TransferReq, TransferResp}}, money::to_minor, store::AccountStore};

pub struct AccountService;

impl AccountService {
    pub fn new() -> Self {
        Self
    }
pub async fn create_account(
    &self,
    store: Arc<AccountStore>,
    Json(req): Json<CreateAccountReq>,
) -> Result<Json<CreateAccountResp>, AppError> {
    let id = req.id.unwrap_or_else(Uuid::new_v4);
    let balance: Decimal = req.balance.parse()
        .map_err(|_| AppError::InvalidAmount("invalid decimal".into()))?;
    let minor = to_minor(balance).map_err(AppError::InvalidAmount)?;
    if minor < 0 { return Err(AppError::InvalidAmount("balance must be >= 0".into())); }
    store.create_account(id, balance).await?;
    Ok(Json(CreateAccountResp { id }))
}



pub async fn get_balance(
    &self,
    store: Arc<AccountStore>,
    id: Uuid,
) -> Result<Json<BalanceResp>, AppError> {
    let minor = store.balance(id).await?;
    Ok(Json(BalanceResp { balance: minor.to_string() }))
}



pub async fn transfer(
    &self,
    store: Arc<AccountStore>,
    Json(req): Json<TransferReq>,
) -> Result<Json<TransferResp>, AppError> {
    let amount: Decimal = req.get_amount().parse()
        .map_err(|_| AppError::InvalidAmount("invalid decimal".into()))?;
    //let minor = to_minor(amount).map_err(AppError::InvalidAmount)?;

    let res = store
        .transfer(req.get_from(), req.get_to(), amount, req.get_idempotency_key().as_deref())
        .await?;

    Ok(Json(TransferResp {
        id: res.id,
        status: res.status,
        idempotent_replay: res.idempotent_replay,
    }))
}
}