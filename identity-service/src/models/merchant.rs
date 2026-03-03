use uuid::Uuid;
use chrono::NaiveDateTime;
use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Merchant {
    pub id: Uuid,
    pub legal_name: String,
    pub country_code: String,
    pub public_key: Vec<u8>,
    pub key_version: i32,
    pub status: String,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MerchantKeyInfo {
    pub id: Uuid,
    pub merchant_id: Uuid,
    pub encrypted_private_key: Vec<u8>,
    pub encrypted_dek: Vec<u8>,
    pub dek_nonce: Vec<u8>,
    pub private_key_nonce: Vec<u8>,
    pub key_version: i32,
    pub rmk_version: i32,
    pub created_at: NaiveDateTime,
}
