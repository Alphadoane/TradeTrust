use axum::{
    extract::{State, Path},
    Json,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;
use chrono::NaiveDateTime;
use std::sync::Arc;
use base64::{engine::general_purpose::STANDARD as BASE64, Engine};

use crate::services::credential_service::CredentialService;
use crate::error::AppError;

#[derive(Deserialize)]
pub struct IssueCredentialRequest {
    pub merchant_id: Uuid,
    pub credential_type: String,
    pub payload: Value,
    pub expires_at: NaiveDateTime,
}

#[derive(Serialize)]
pub struct CredentialResponse {
    pub credential_id: Uuid,
    pub credential_type: String,
    pub payload: Value,
    pub signature: String,
    pub issued_at: NaiveDateTime,
    pub expires_at: NaiveDateTime,
}

pub async fn issue_credential(
    State(credential_service): State<Arc<CredentialService>>,
    Json(req): Json<IssueCredentialRequest>,
) -> Result<Json<CredentialResponse>, AppError> {
    let cred = credential_service.issue_credential(
        req.merchant_id,
        &req.credential_type,
        req.payload,
        req.expires_at,
    ).await?;

    Ok(Json(CredentialResponse {
        credential_id: cred.id,
        credential_type: cred.credential_type,
        payload: cred.payload,
        signature: BASE64.encode(&cred.signature),
        issued_at: cred.issued_at,
        expires_at: cred.expires_at,
    }))
}

#[derive(Deserialize)]
pub struct RevokeCredentialRequest {
    pub reason: Option<String>,
}

pub async fn revoke_credential(
    State(credential_service): State<Arc<CredentialService>>,
    Path(id): Path<Uuid>,
    Json(req): Json<RevokeCredentialRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    credential_service.revoke_credential(id, req.reason).await?;
    Ok(Json(serde_json::json!({ "revoked": true })))
}
