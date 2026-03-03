use axum::{
    extract::{State, Path},
    Json,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::NaiveDateTime;
use std::sync::Arc;

use crate::services::identity_service::IdentityService;
use crate::error::AppError;

#[derive(Deserialize)]
pub struct CreateMerchantRequest {
    pub legal_name: String,
    pub country_code: String,
}

#[derive(Serialize)]
pub struct MerchantResponse {
    pub merchant_id: Uuid,
    pub public_key: String,
    pub key_version: i32,
    pub created_at: NaiveDateTime,
}

pub async fn create_merchant(
    State(identity_service): State<Arc<IdentityService>>,
    Json(payload): Json<CreateMerchantRequest>,
) -> Result<Json<MerchantResponse>, AppError> {
    let merchant = identity_service.create_merchant(&payload.legal_name, &payload.country_code).await?;
    
    use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
    let pub_key_b64 = BASE64.encode(&merchant.public_key);

    Ok(Json(MerchantResponse {
        merchant_id: merchant.id,
        public_key: pub_key_b64,
        key_version: merchant.key_version,
        created_at: merchant.created_at,
    }))
}

pub async fn rotate_key(
    State(identity_service): State<Arc<IdentityService>>,
    Path(id): Path<Uuid>,
) -> Result<Json<MerchantResponse>, AppError> {
    let merchant = identity_service.rotate_merchant_key(id).await?;
    
    use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
    let pub_key_b64 = BASE64.encode(&merchant.public_key);

    Ok(Json(MerchantResponse {
        merchant_id: merchant.id,
        public_key: pub_key_b64,
        key_version: merchant.key_version,
        created_at: merchant.updated_at,
    }))
}

pub async fn revoke_key(
    State(identity_service): State<Arc<IdentityService>>,
    Path(id): Path<Uuid>,
) -> Result<Json<MerchantResponse>, AppError> {
    let merchant = identity_service.revoke_merchant_key(id).await?;
    
    use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
    let pub_key_b64 = BASE64.encode(&merchant.public_key);

    Ok(Json(MerchantResponse {
        merchant_id: merchant.id,
        public_key: pub_key_b64,
        key_version: merchant.key_version,
        created_at: merchant.updated_at,
    }))
}
