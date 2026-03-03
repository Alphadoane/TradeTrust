use sha2::{Sha256, Digest};
use serde_json::Value;
use ed25519_dalek::{SigningKey, Signature, Signer, Verifier, VerifyingKey};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use crate::crypto::signing::canonicalize_json;
use crate::error::AppError;

pub struct MerkleRoot {
    pub hash: [u8; 32],
    pub signature: String,
}

pub fn hash_claim(key: &str, value: &Value) -> Result<[u8; 32], AppError> {
    let canonical_val = canonicalize_json(value)?;
    let mut hasher = Sha256::new();
    hasher.update(key.as_bytes());
    hasher.update(b":");
    hasher.update(&canonical_val);
    let mut out = [0u8; 32];
    out.copy_from_slice(&hasher.finalize());
    Ok(out)
}

// Minimal implementation, expand into full tree if necessary
pub fn build_merkle_root(claims: &serde_json::Map<String, Value>) -> Result<[u8; 32], AppError> {
    let mut hashes: Vec<[u8; 32]> = Vec::new();
    for (key, value) in claims.iter() {
        hashes.push(hash_claim(key, value)?);
    }
    
    // Sort hashes to assure deterministic root for identical claims
    hashes.sort_unstable();
    
    let mut hasher = Sha256::new();
    for h in hashes {
        hasher.update(&h);
    }
    
    let mut out = [0u8; 32];
    out.copy_from_slice(&hasher.finalize());
    Ok(out)
}

pub fn sign_merkle_root(signing_key: &SigningKey, root: [u8; 32]) -> String {
    let signature = signing_key.sign(&root);
    BASE64.encode(signature.to_bytes())
}
