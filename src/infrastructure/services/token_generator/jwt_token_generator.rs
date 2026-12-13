use crate::{
    business::{
        entities::user::User,
        error::TokenGeneratorError,
        services::{TokenGenerator, TokenGeneratorResult, token_generator::TokenSubject},
    },
    infrastructure::config::jwt_secrets,
};
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode, get_current_timestamp};
use rsa::{RsaPrivateKey, pkcs1::EncodeRsaPrivateKey, pkcs8::DecodePrivateKey};
use serde::Serialize;

const TOKEN_LIFETIME_SECONDS: u64 = 14 * 24 * 60 * 60;

pub struct JwtTokenGenerator {
    encoding_key: EncodingKey,
}

impl JwtTokenGenerator {
    pub fn new() -> Self {
        let jwt_secrets = jwt_secrets();
        let encoding_key = encoding_key_from_private_key(
            jwt_secrets.secret_key(),
            jwt_secrets.passphrase().as_bytes(),
        )
        .expect("JWT_SECRET_KEY should contain a usable encrypted RSA PEM private key");

        Self { encoding_key }
    }
}

impl TokenGenerator for JwtTokenGenerator {
    fn generate_for(&self, user: &User) -> TokenGeneratorResult<String> {
        let subject = TokenSubject::from(user);
        let issued_at = get_current_timestamp();
        let claims = JwtClaims {
            iat: issued_at,
            exp: issued_at + TOKEN_LIFETIME_SECONDS,
            roles: vec!["ROLE_USER"],
            username: &subject.username,
        };

        encode(&Header::new(Algorithm::RS256), &claims, &self.encoding_key)
            .map_err(|error| TokenGeneratorError::new(error.to_string()))
    }
}

#[derive(Serialize)]
struct JwtClaims<'a> {
    iat: u64,
    exp: u64,
    roles: Vec<&'static str>,
    username: &'a str,
}

pub(crate) fn encoding_key_from_private_key(
    private_key: &[u8],
    passphrase: &[u8],
) -> Result<EncodingKey, TokenGeneratorError> {
    private_key_from_pem(private_key, passphrase)
        .and_then(|private_key| {
            private_key
                .to_pkcs1_der()
                .map_err(|error| TokenGeneratorError::new(error.to_string()))
        })
        .map(|private_key| EncodingKey::from_rsa_der(private_key.as_bytes()))
}

fn private_key_from_pem(
    private_key: &[u8],
    passphrase: &[u8],
) -> Result<RsaPrivateKey, TokenGeneratorError> {
    let private_key = std::str::from_utf8(private_key)
        .map_err(|error| TokenGeneratorError::new(error.to_string()))?;

    RsaPrivateKey::from_pkcs8_encrypted_pem(private_key, passphrase)
        .map_err(|error| TokenGeneratorError::new(error.to_string()))
}
