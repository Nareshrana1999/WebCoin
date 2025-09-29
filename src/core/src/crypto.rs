//! Cryptographic primitives and utilities for WebCoin

use ed25519_dalek::{Keypair, PublicKey, SecretKey, Signature, Signer, Verifier};
use rand::rngs::OsRng;
use sha2::{Digest, Sha256};
use std::fmt;
use thiserror::Error;

/// Error type for cryptographic operations
#[derive(Error, Debug)]
pub enum CryptoError {
    #[error("invalid key format")]
    InvalidKeyFormat,
    #[error("invalid signature")]
    InvalidSignature,
    #[error("signing error: {0}")]
    SigningError(String),
    #[error("verification error: {0}")]
    VerificationError(String),
}

/// A key pair for signing and verifying messages
#[derive(Debug, Clone)]
pub struct KeyPair {
    keypair: Keypair,
}

impl KeyPair {
    /// Generate a new random key pair
    pub fn generate() -> Self {
        let mut csprng = OsRng;
        let keypair = Keypair::generate(&mut csprng);
        Self { keypair }
    }

    /// Create a key pair from a secret key
    pub fn from_secret_key(sk: &[u8]) -> Result<Self, CryptoError> {
        let secret = SecretKey::from_bytes(sk)
            .map_err(|_| CryptoError::InvalidKeyFormat)?;
        let public = PublicKey::from(&secret);
        let keypair = Keypair { secret, public };
        Ok(Self { keypair })
    }

    /// Get the public key
    pub fn public_key(&self) -> PublicKey {
        self.keypair.public
    }

    /// Sign a message
    pub fn sign(&self, message: &[u8]) -> Signature {
        self.keypair.sign(message)
    }

    /// Verify a signature for a message
    pub fn verify(&self, message: &[u8], signature: &Signature) -> Result<(), CryptoError> {
        self.keypair
            .verify(message, signature)
            .map_err(|e| CryptoError::VerificationError(e.to_string()))
    }
}

/// Hash data using SHA-256
pub fn hash(data: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hasher.finalize().into()
}

/// Hash data and return as hex string
pub fn hash_hex(data: &[u8]) -> String {
    hex::encode(hash(data))
}

/// Verify an Ed25519 signature
pub fn verify_signature(
    public_key: &[u8],
    message: &[u8],
    signature: &[u8],
) -> Result<(), CryptoError> {
    let public_key = PublicKey::from_bytes(public_key)
        .map_err(|_| CryptoError::InvalidKeyFormat)?;
    
    let signature = Signature::from_bytes(signature)
        .map_err(|_| CryptoError::InvalidSignature)?;
    
    public_key.verify(message, &signature)
        .map_err(|e| CryptoError::VerificationError(e.to_string()))
}

/// Derive an address from a public key
pub fn public_key_to_address(public_key: &PublicKey) -> String {
    let public_key_bytes = public_key.as_bytes();
    let hash = hash(public_key_bytes);
    // Take last 20 bytes of the hash as the address
    let address_bytes = &hash[12..];
    format!("0x{}", hex::encode(address_bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_keypair_generation() {
        let keypair = KeyPair::generate();
        let message = b"test message";
        let signature = keypair.sign(message);
        
        assert!(keypair.verify(message, &signature).is_ok());
    }

    #[test]
    fn test_signature_verification() {
        let keypair = KeyPair::generate();
        let message = b"test message";
        let signature = keypair.sign(message);
        
        let public_key = keypair.public_key();
        assert!(verify_signature(
            public_key.as_bytes(),
            message,
            signature.to_bytes().as_ref()
        ).is_ok());
    }

    #[test]
    fn test_address_generation() {
        let keypair = KeyPair::generate();
        let address = public_key_to_address(&keypair.public_key());
        
        assert!(address.starts_with("0x"));
        assert_eq!(address.len(), 42); // 0x + 40 hex chars
    }
}
