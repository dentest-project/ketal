#[cfg(test)]
pub mod fake_secret_generator;

#[cfg(test)]
pub(crate) use fake_secret_generator::FakeSecretGenerator;

use sha2::{Digest, Sha256};

pub trait SecretGenerator: Send + Sync {
    fn generate(&self) -> String;
}

pub(crate) fn hashed(secret: &str) -> String {
    Sha256::digest(secret.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
