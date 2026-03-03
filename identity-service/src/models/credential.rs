use uuid::Uuid;
use chrono::NaiveDateTime;
use serde::{Serialize, Deserialize};
use serde_json::Value;

#[derive(Debug, Serialize, Deserialize)]
pub struct Credential {
    pub id: Uuid,
    pub merchant_id: Uuid,
    pub credential_type: String,
    pub payload: Value,
    pub signature: Vec<u8>,
    pub key_version: i32,
    pub issued_at: NaiveDateTime,
    pub expires_at: NaiveDateTime,
    pub revoked: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Revocation {
    pub credential_id: Uuid,
    pub revoked_at: NaiveDateTime,
    pub reason: Option<String>,
}
