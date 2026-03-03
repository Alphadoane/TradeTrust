use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use rand::{rngs::OsRng, RngCore};
use zeroize::{Zeroize, ZeroizeOnDrop};
use sha2::Sha256;
use ed25519_dalek::SigningKey;
use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use crate::error::AppError;

/// Root Master Key (RMK). 32 bytes used to encrypt/decrypt DEKs.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct MasterKey {
    pub version: i32,
    pub key: [u8; 32],
}

/// Data Encryption Key (DEK). 32 bytes used to encrypt/decrypt Merchant Private Keys.
#[derive(Zeroize, ZeroizeOnDrop)]
pub struct DataEncryptionKey {
    pub key: [u8; 32],
}

impl MasterKey {
    pub fn generate(version: i32) -> Self {
        let mut key = [0u8; 32];
        OsRng.fill_bytes(&mut key);
        Self { version, key }
    }

    pub fn encrypt_dek(&self, dek: &DataEncryptionKey) -> Result<(Vec<u8>, [u8; 12]), AppError> {
        let cipher = Aes256Gcm::new(&self.key.into());
        let mut nonce_bytes = [0u8; 12];
        OsRng.fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);
        
        let ciphertext = cipher.encrypt(nonce, dek.key.as_ref())
            .map_err(|_| AppError::EncryptionError)?;
            
        Ok((ciphertext, nonce_bytes))
    }

    pub fn decrypt_dek(&self, encrypted_dek: &[u8], nonce_bytes: &[u8; 12]) -> Result<DataEncryptionKey, AppError> {
        let cipher = Aes256Gcm::new(&self.key.into());
        let nonce = Nonce::from_slice(nonce_bytes);
        
        let plaintext = cipher.decrypt(nonce, encrypted_dek)
            .map_err(|_| AppError::DecryptionError)?;
            
        let mut key = [0u8; 32];
        if plaintext.len() != 32 {
            return Err(AppError::DecryptionError);
        }
        key.copy_from_slice(&plaintext);
        Ok(DataEncryptionKey { key })
    }
}

impl DataEncryptionKey {
    pub fn generate() -> Self {
        let mut key = [0u8; 32];
        OsRng.fill_bytes(&mut key);
        Self { key }
    }

    pub fn encrypt_private_key(&self, private_key: &[u8; 32]) -> Result<(Vec<u8>, [u8; 12]), AppError> {
        let cipher = Aes256Gcm::new(&self.key.into());
        let mut nonce_bytes = [0u8; 12];
        OsRng.fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);
        
        let ciphertext = cipher.encrypt(nonce, private_key.as_ref())
            .map_err(|_| AppError::EncryptionError)?;
            
        Ok((ciphertext, nonce_bytes))
    }

    pub fn decrypt_private_key(&self, encrypted_private_key: &[u8], nonce_bytes: &[u8; 12]) -> Result<[u8; 32], AppError> {
        let cipher = Aes256Gcm::new(&self.key.into());
        let nonce = Nonce::from_slice(nonce_bytes);
        
        let plaintext = cipher.decrypt(nonce, encrypted_private_key)
            .map_err(|_| AppError::DecryptionError)?;
            
        let mut key = [0u8; 32];
        if plaintext.len() != 32 {
            return Err(AppError::DecryptionError);
        }
        key.copy_from_slice(&plaintext);
        Ok(key)
    }
}

pub fn generate_ed25519_keypair() -> SigningKey {
    let mut csprng = OsRng;
    SigningKey::generate(&mut csprng)
}
