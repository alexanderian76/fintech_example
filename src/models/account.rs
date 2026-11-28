use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Deserialize)]
pub struct CreateAccountReq { pub id: Option<Uuid>, pub balance: String }

#[derive(Serialize)]
pub struct CreateAccountResp { pub id: Uuid }