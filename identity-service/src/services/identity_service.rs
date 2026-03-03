use sqlx::PgPool;
use uuid::Uuid;
use chrono::Utc;

use crate::crypto::keys::{MasterKey, DataEncryptionKey, generate_ed25519_keypair};
use crate::models::merchant::{Merchant, MerchantKeyInfo};
use crate::error::AppError;

pub struct IdentityService {
    pool: PgPool,
    master_key: MasterKey, // In a real system, fetched per request based on version or cached
}

impl IdentityService {
    pub fn new(pool: PgPool, master_key: MasterKey) -> Self {
        Self { pool, master_key }
    }

    pub async fn create_merchant(&self, legal_name: &str, country_code: &str) -> Result<Merchant, AppError> {
        let mut tx = self.pool.begin().await?;

        let merchant_id = Uuid::now_v7();
        let key_version = 1;
        let now = Utc::now().naive_utc();

        // 1. Generate Ed25519 signing key
        let signing_key = generate_ed25519_keypair();
        
        // 2. Generate random 32-byte DEK
        let dek = DataEncryptionKey::generate();

        // 3. Encrypt private key with DEK (AES-256-GCM)
        let (encrypted_private_key, private_key_nonce) = dek.encrypt_private_key(&signing_key.to_bytes())?;

        // 4. Encrypt DEK with RMK
        let (encrypted_dek, dek_nonce) = self.master_key.encrypt_dek(&dek)?;

        // 5. Store DB records
        let merchant = sqlx::query_as!(
            Merchant,
            r#"
            INSERT INTO merchants (id, legal_name, country_code, public_key, key_version, status, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            RETURNING *
            "#,
            merchant_id,
            legal_name,
            country_code,
            signing_key.verifying_key().to_bytes().to_vec(),
            key_version,
            "ACTIVE",
            now,
            now
        )
        .fetch_one(&mut *tx)
        .await?;

        // We assume MasterKey version 1 exists in DB for this demo
        sqlx::query!(
            r#"
            INSERT INTO merchant_keys (id, merchant_id, encrypted_private_key, encrypted_dek, dek_nonce, private_key_nonce, key_version, rmk_version, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            "#,
            Uuid::now_v7(),
            merchant_id,
            encrypted_private_key,
            encrypted_dek,
            dek_nonce.to_vec(),
            private_key_nonce.to_vec(),
            key_version,
            self.master_key.version,
            now
        )
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(merchant)
    }

    pub async fn rotate_merchant_key(&self, merchant_id: Uuid) -> Result<Merchant, AppError> {
        let mut tx = self.pool.begin().await?;

        let now = Utc::now().naive_utc();

        // 1. Fetch current merchant to get context
        let current_merchant = sqlx::query_as!(
            Merchant,
            "SELECT * FROM merchants WHERE id = $1 FOR UPDATE",
            merchant_id
        )
        .fetch_one(&mut *tx)
        .await?;

        let new_key_version = current_merchant.key_version + 1;

        // 2. Generate new Ed25519 signing key and DEK
        let signing_key = generate_ed25519_keypair();
        let dek = DataEncryptionKey::generate();

        // 3. Encrypt
        let (encrypted_private_key, private_key_nonce) = dek.encrypt_private_key(&signing_key.to_bytes())?;
        let (encrypted_dek, dek_nonce) = self.master_key.encrypt_dek(&dek)?;

        // 4. Update merchant
        let updated_merchant = sqlx::query_as!(
            Merchant,
            r#"
            UPDATE merchants 
            SET public_key = $1, key_version = $2, updated_at = $3
            WHERE id = $4
            RETURNING *
            "#,
            signing_key.verifying_key().to_bytes().to_vec(),
            new_key_version,
            now,
            merchant_id
        )
        .fetch_one(&mut *tx)
        .await?;

        // 5. Insert new key record
        sqlx::query!(
            r#"
            INSERT INTO merchant_keys (id, merchant_id, encrypted_private_key, encrypted_dek, dek_nonce, private_key_nonce, key_version, rmk_version, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            "#,
            Uuid::now_v7(),
            merchant_id,
            encrypted_private_key,
            encrypted_dek,
            dek_nonce.to_vec(),
            private_key_nonce.to_vec(),
            new_key_version,
            self.master_key.version,
            now
        )
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(updated_merchant)
    }

    pub async fn revoke_merchant_key(&self, merchant_id: Uuid) -> Result<Merchant, AppError> {
        let mut tx = self.pool.begin().await?;
        let now = Utc::now().naive_utc();

        // 1. Fetch current merchant
        let current_merchant = sqlx::query_as!(
            Merchant,
            "SELECT * FROM merchants WHERE id = $1 FOR UPDATE",
            merchant_id
        )
        .fetch_one(&mut *tx)
        .await?;

        // 2. Mark the merchant as REVOKED (This instantly invalidates the key mesh)
        let updated_merchant = sqlx::query_as!(
            Merchant,
            r#"
            UPDATE merchants 
            SET status = 'REVOKED', updated_at = $1
            WHERE id = $2
            RETURNING *
            "#,
            now,
            merchant_id
        )
        .fetch_one(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(updated_merchant)
    }

    pub async fn get_decrypted_private_key(&self, merchant_id: Uuid, key_version: i32) -> Result<ed25519_dalek::SigningKey, AppError> {
        let key_info = sqlx::query_as!(
            MerchantKeyInfo,
            "SELECT * FROM merchant_keys WHERE merchant_id = $1 AND key_version = $2",
            merchant_id,
            key_version
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or(AppError::NotFound)?;
        
        // Ensure RMK version matches
        if key_info.rmk_version != self.master_key.version {
             // In a full implementation, we'd fetch the matching historical RMK here
             // For now we error out if it doesn't match the active loaded RMK
             return Err(AppError::DecryptionError);
        }
        
        let dek_nonce_bytes: [u8; 12] = key_info.dek_nonce.try_into().map_err(|_| AppError::DecryptionError)?;
        let pk_nonce_bytes: [u8; 12] = key_info.private_key_nonce.try_into().map_err(|_| AppError::DecryptionError)?;
        
        let dek = self.master_key.decrypt_dek(&key_info.encrypted_dek, &dek_nonce_bytes)?;
        let pk_bytes = dek.decrypt_private_key(&key_info.encrypted_private_key, &pk_nonce_bytes)?;
        
        let secret = ed25519_dalek::SigningKey::from_bytes(&pk_bytes);
        Ok(secret)
    }

    pub async fn get_merchant(&self, merchant_id: Uuid) -> Result<Option<Merchant>, AppError> {
        let merchant = sqlx::query_as!(
            Merchant,
            "SELECT * FROM merchants WHERE id = $1",
            merchant_id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(merchant)
    }
}
