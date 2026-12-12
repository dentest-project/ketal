use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode};
use serde::Deserialize;
use thiserror::Error;

#[derive(Clone)]
pub struct JwtTokenDecoder {
    decoding_key: DecodingKey,
    validation: Validation,
}

impl JwtTokenDecoder {
    pub fn from_public_key(public_key: &[u8]) -> Result<Self, JwtTokenDecoderError> {
        let decoding_key = DecodingKey::from_rsa_pem(public_key)
            .map_err(JwtTokenDecoderError::InvalidDecodingKey)?;

        Ok(Self::from_decoding_key(decoding_key, Algorithm::RS256))
    }

    pub fn decode_username(&self, token: &str) -> Result<String, JwtTokenDecoderError> {
        let token = decode::<JwtClaims>(token, &self.decoding_key, &self.validation)
            .map_err(JwtTokenDecoderError::InvalidToken)?;
        let username = token.claims.username.trim();

        if username.is_empty() {
            return Err(JwtTokenDecoderError::InvalidUsername);
        }

        Ok(username.to_owned())
    }

    pub(crate) fn from_decoding_key(decoding_key: DecodingKey, algorithm: Algorithm) -> Self {
        let mut validation = Validation::new(algorithm);
        validation.validate_aud = false;

        Self {
            decoding_key,
            validation,
        }
    }
}

#[derive(Debug, Error)]
pub enum JwtTokenDecoderError {
    #[error("JWT public key should be usable for token decoding: {0}")]
    InvalidDecodingKey(jsonwebtoken::errors::Error),
    #[error("JWT should be valid: {0}")]
    InvalidToken(jsonwebtoken::errors::Error),
    #[error("JWT username should not be blank")]
    InvalidUsername,
}

#[derive(Debug, Deserialize)]
struct JwtClaims {
    username: String,
}
