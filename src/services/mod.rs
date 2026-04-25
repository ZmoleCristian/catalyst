// services layer: stateless adapters (crypto, email, storage, rate_limit).
// One impl per service. Fork to swap. See `doc/SPEC_SERVICES.md`.

pub mod crypto;
pub mod email;
pub mod rate_limit;
pub mod storage;
