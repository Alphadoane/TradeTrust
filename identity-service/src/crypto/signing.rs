use ed25519_dalek::{SigningKey, Signer, Verifier, Signature, VerifyingKey};
use sha2::{Sha256, Digest};
use serde_json::Value;
use std::collections::BTreeMap;
use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use subtle::ConstantTimeEq;
use crate::error::AppError;

/// Function to canonicalize JSON into a predictable byte array
pub fn canonicalize_json(payload: &Value) -> Result<Vec<u8>, AppError> {
    // A quick way to get deterministic JSON output without full JCS (JSON Canonicalization Scheme)
    // is to serialize it mapping objects to BTreeMaps so keys are sorted.
    let string_rep = match payload {
        Value::Object(map) => {
            let btree: BTreeMap<String, Value> = map.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
            serde_json::to_string(&btree).map_err(|_| AppError::SerializationError)?
        },
        _ => serde_json::to_string(payload).map_err(|_| AppError::SerializationError)?
    };
    Ok(string_rep.into_bytes())
}

pub fn sign_payload(keypair: &SigningKey, payload: &Value) -> Result<String, AppError> {
    let canonical = canonicalize_json(payload)?;
    
    let mut hasher = Sha256::new();
    hasher.update(&canonical);
    let hash = hasher.finalize();
    
    let signature = keypair.sign(&hash);
    Ok(BASE64.encode(signature.to_bytes()))
}

pub fn verify_signature(public_key: &VerifyingKey, payload: &Value, signature_b64: &str) -> Result<bool, AppError> {
    let sig_bytes = BASE64.decode(signature_b64).map_err(|_| AppError::InvalidSignatureFormat)?;
    if sig_bytes.len() != 64 {
        return Ok(false);
    }
    let signature = Signature::from_slice(&sig_bytes).map_err(|_| AppError::InvalidSignatureFormat)?;
    
    let canonical = canonicalize_json(payload)?;
    let mut hasher = Sha256::new();
    hasher.update(&canonical);
    let hash = hasher.finalize();
    
    // Constant time comparison happens within verifying
    match public_key.verify(&hash, &signature) {
        Ok(_) => Ok(true),
        Err(_) => Ok(false)
    }
}
