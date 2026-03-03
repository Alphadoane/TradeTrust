use axum::{
    extract::State,
    Json,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use std::sync::Arc;

use crate::services::credential_service::CredentialService;
use crate::error::AppError;

#[derive(Deserialize)]
pub struct VerifyCredentialRequest {
    pub credential_id: Uuid,
}

#[derive(Serialize)]
pub struct VerifyCredentialResponse {
    pub is_valid: bool,
}

pub async fn verify_credential(
    State(credential_service): State<Arc<CredentialService>>,
    Json(req): Json<VerifyCredentialRequest>,
) -> Result<Json<VerifyCredentialResponse>, AppError> {
    let is_valid = credential_service.verify_credential(req.credential_id).await?;
    Ok(Json(VerifyCredentialResponse { is_valid }))
}
