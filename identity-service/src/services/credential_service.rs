use sqlx::PgPool;
use uuid::Uuid;
use chrono::Utc;
use serde_json::Value;

use crate::models::merchant::Merchant;
use crate::models::credential::{Credential, Revocation};
use crate::services::identity_service::IdentityService;
use crate::crypto::signing::{sign_payload, verify_signature};
use crate::error::AppError;

pub struct CredentialService {
    pool: PgPool,
    identity_service: std::sync::Arc<IdentityService>,
}

impl CredentialService {
    pub fn new(pool: PgPool, identity_service: std::sync::Arc<IdentityService>) -> Self {
        Self { pool, identity_service }
    }

    pub async fn issue_credential(
        &self, 
        merchant_id: Uuid, 
        credential_type: &str, 
        payload: Value, 
        expires_at: chrono::NaiveDateTime
    ) -> Result<Credential, AppError> {
        let current_merchant = sqlx::query_as!(
            Merchant,
            "SELECT * FROM merchants WHERE id = $1",
            merchant_id
        )
        .fetch_optional(&self.pool)
        .await?.ok_or(AppError::NotFound)?;

        let signing_key = self.identity_service.get_decrypted_private_key(merchant_id, current_merchant.key_version).await?;

        // We sign the raw payload
        let signature_b64 = sign_payload(&signing_key, &payload)?;

        // Decode B64 to raw bytes for DB storage
        use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
        let signature_bytes = BASE64.decode(&signature_b64).map_err(|_| AppError::InvalidSignatureFormat)?;

        let now = Utc::now().naive_utc();
        let cred_id = Uuid::now_v7();

        let credential = sqlx::query_as!(
            Credential,
            r#"
            INSERT INTO credentials (id, merchant_id, credential_type, payload, signature, key_version, issued_at, expires_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            RETURNING *
            "#,
            cred_id,
            merchant_id,
            credential_type,
            payload,
            signature_bytes,
            current_merchant.key_version,
            now,
            expires_at
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(credential)
    }

    pub async fn verify_credential(
        &self, 
        credential_id: Uuid
    ) -> Result<bool, AppError> {
         let cred = sqlx::query_as!(
            Credential,
            "SELECT * FROM credentials WHERE id = $1",
            credential_id
        )
        .fetch_optional(&self.pool)
        .await?.ok_or(AppError::NotFound)?;

        if cred.revoked.unwrap_or(false) {
            return Ok(false);
        }

        let now = Utc::now().naive_utc();
        if cred.expires_at < now {
            return Ok(false); // Expired
        }

        let merchant = sqlx::query_as!(
            Merchant,
            "SELECT * FROM merchants WHERE id = $1",
            cred.merchant_id
        )
        .fetch_optional(&self.pool)
        .await?.ok_or(AppError::NotFound)?;

        // If the key rotated, we might need to fetch the older public key by calculating it from the old merchant_keys row.
        // For simplicity in this demo, if it doesn't match the current, we reject, OR we grab the exact public key tied to that version.
        // If we want exact verifiability of old keys, we need to decrypt the old keypair to get the old public key,
        // or just store the public key alongside the merchant_keys rows. Let's just use current for the very simplest MVP check.
        if merchant.key_version != cred.key_version {
             let signing_key = self.identity_service.get_decrypted_private_key(cred.merchant_id, cred.key_version).await?;
             let pub_key = signing_key.verifying_key();
             
             use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
             let sig_b64 = BASE64.encode(&cred.signature);

             return verify_signature(&pub_key, &cred.payload, &sig_b64);
        }

        use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
        let sig_b64 = BASE64.encode(&cred.signature);

        let pub_key_bytes: [u8; 32] = merchant.public_key.clone().try_into().map_err(|_| AppError::InvalidSignatureFormat)?;
        let pub_key = ed25519_dalek::VerifyingKey::from_bytes(&pub_key_bytes).map_err(|_| AppError::InvalidSignatureFormat)?;

        verify_signature(&pub_key, &cred.payload, &sig_b64)
    }

    pub async fn revoke_credential(&self, credential_id: Uuid, reason: Option<String>) -> Result<(), AppError> {
        let mut tx = self.pool.begin().await?;

        sqlx::query!(
            "UPDATE credentials SET revoked = TRUE WHERE id = $1",
            credential_id
        )
        .execute(&mut *tx)
        .await?;

        sqlx::query!(
            "INSERT INTO revocations (credential_id, revoked_at, reason) VALUES ($1, $2, $3)",
            credential_id,
            Utc::now().naive_utc(),
            reason
        )
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;
        Ok(())
    }
}
