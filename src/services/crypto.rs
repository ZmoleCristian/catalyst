use rand::RngCore;
use sha2::{Digest, Sha256};

/// Session token prefix. Makes tokens identifiable when leaked into logs.
pub const SESSION_TOKEN_PREFIX: &str = "cb_";

/// Random body length in bytes (base58-encoded as the public token suffix).
const TOKEN_BYTES: usize = 24;

/// Generate a fresh opaque session token of shape `cb_<base58>`.
/// The plaintext is returned exactly once; only its SHA-256 hash is persisted.
pub fn generate_session_token() -> String {
    let mut buf = [0u8; TOKEN_BYTES];
    rand::rngs::OsRng.fill_bytes(&mut buf);
    let body = bs58::encode(buf).into_string();
    format!("{SESSION_TOKEN_PREFIX}{body}")
}

/// SHA-256 of the raw token. Stored in `sessions.token_hash`.
pub fn sha256(input: &str) -> Vec<u8> {
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    hasher.finalize().to_vec()
}
