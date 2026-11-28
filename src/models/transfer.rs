use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Deserialize)]
pub struct TransferReq {
    from: Uuid,
    to: Uuid,
    amount: String,
    idempotency_key: Option<String>,
}

impl TransferReq {
    pub fn get_from(&self) -> Uuid {
        self.from
    }

    pub fn get_to(&self) -> Uuid {
        self.to
    }

    pub fn get_amount(&self) -> &String {
        &self.amount
    }

    pub fn get_idempotency_key(&self) -> &Option<String> {
        &self.idempotency_key
    }
}

#[derive(Serialize)]
pub struct TransferResp {
    pub id: Uuid,
    pub status: String,
    pub idempotent_replay: bool,
}