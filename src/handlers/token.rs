use std::fs::TryLockError::Error;

use axum::{Json, error_handling::HandleError, extract::{Path, State}, http::{ StatusCode}};
use uuid::Uuid;

use crate::{AppState, error::AppError, services::token_service::AccessClaims};



pub async fn get_token(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<String, AppError> {
    let res = state
        .token_service
        .sign_access_token(id.as_str()).unwrap();

    Ok(res)
}

pub async fn verify_token(
    State(state): State<AppState>,
    Path(token): Path<String>,
) -> Result<Json<AccessClaims>, StatusCode> {
    let res = state
        .token_service
        .verify_access_token(token.as_str());
    match res {
        Ok(x) => Ok(Json(x)),
        Err(x) => Err(StatusCode::UNAUTHORIZED)
    }
    //Ok(Json(r))
}