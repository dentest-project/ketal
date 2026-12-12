use crate::business::{
    error::PasswordDecoderError,
    services::{PasswordDecoder, PasswordDecoderResult},
};

#[derive(Default)]
pub struct BcryptPasswordDecoder;

impl BcryptPasswordDecoder {
    pub fn new() -> Self {
        Self
    }
}

impl PasswordDecoder for BcryptPasswordDecoder {
    fn matches(&self, password: &str, encoded_password: &str) -> PasswordDecoderResult<bool> {
        if !is_bcrypt_hash(encoded_password) {
            return Ok(false);
        }

        bcrypt::verify(password, encoded_password)
            .map_err(|error| PasswordDecoderError::new(error.to_string()))
    }
}

fn is_bcrypt_hash(encoded_password: &str) -> bool {
    ["$2a$", "$2b$", "$2x$", "$2y$"]
        .iter()
        .any(|prefix| encoded_password.starts_with(prefix))
}
