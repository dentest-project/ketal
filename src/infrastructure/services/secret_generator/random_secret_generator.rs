use crate::business::services::SecretGenerator;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use rand_core::{OsRng, RngCore};

const SECRET_BYTES: usize = 32;

#[derive(Default)]
pub struct RandomSecretGenerator;

impl RandomSecretGenerator {
    pub fn new() -> Self {
        Self
    }
}

impl SecretGenerator for RandomSecretGenerator {
    fn generate(&self) -> String {
        let mut secret = [0_u8; SECRET_BYTES];
        OsRng.fill_bytes(&mut secret);

        URL_SAFE_NO_PAD.encode(secret)
    }
}
