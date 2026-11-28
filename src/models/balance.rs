use serde::Serialize;

#[derive(Serialize)]
pub struct BalanceResp { pub(crate) balance: String }