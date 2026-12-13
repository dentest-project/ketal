use crate::{
    business::{
        entities::assistant_scope::AssistantScope,
        error::TokenGeneratorError,
        services::{
            AssistantAccessGrant, AssistantAccessToken, AssistantAccessTokens, AuthorizationServer,
        },
    },
    infrastructure::{
        config::jwt_secrets, services::token_generator::encoding_key_from_private_key,
    },
};
use jsonwebtoken::{
    Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode, get_current_timestamp,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use uuid::Uuid;

const LIFETIME_SECONDS: u64 = 60 * 60;

pub struct JwtAssistantAccessTokens {
    keys: Result<Keys, TokenGeneratorError>,
    authorization_server: Arc<dyn AuthorizationServer>,
}

struct Keys {
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
}

impl JwtAssistantAccessTokens {
    pub fn new(authorization_server: Arc<dyn AuthorizationServer>) -> Self {
        Self {
            keys: configured_keys(),
            authorization_server,
        }
    }

    fn validation(&self) -> Validation {
        let mut validation = Validation::new(Algorithm::RS256);
        validation.set_audience(&[self.authorization_server.protected_resource()]);
        validation.set_issuer(&[self.authorization_server.issuer()]);
        validation.set_required_spec_claims(&["exp", "iss", "aud", "sub"]);

        validation
    }
}

impl AssistantAccessTokens for JwtAssistantAccessTokens {
    fn issue(
        &self,
        grant: &AssistantAccessGrant,
    ) -> Result<AssistantAccessToken, TokenGeneratorError> {
        let issued_at = get_current_timestamp();
        let claims = AssistantClaims {
            iss: self.authorization_server.issuer(),
            aud: self.authorization_server.protected_resource(),
            sub: grant.username.clone(),
            iat: issued_at,
            exp: issued_at + LIFETIME_SECONDS,
            sid: grant.connection_id,
            client_id: grant.assistant_id.clone(),
            scope: AssistantScope::spelled(&grant.scopes),
        };
        let keys = self
            .keys
            .as_ref()
            .map_err(|error| TokenGeneratorError::new(error.to_string()))?;
        let token = encode(&Header::new(Algorithm::RS256), &claims, &keys.encoding_key)
            .map_err(|error| TokenGeneratorError::new(error.to_string()))?;

        Ok(AssistantAccessToken {
            token,
            expires_in: LIFETIME_SECONDS,
        })
    }

    fn read(&self, token: &str) -> Option<AssistantAccessGrant> {
        let keys = self.keys.as_ref().ok()?;
        let claims = decode::<AssistantClaims>(token, &keys.decoding_key, &self.validation())
            .ok()?
            .claims;

        Some(AssistantAccessGrant {
            connection_id: claims.sid,
            username: claims.sub,
            assistant_id: claims.client_id,
            scopes: AssistantScope::requested_in(Some(&claims.scope)).ok()?,
        })
    }
}

#[derive(Deserialize, Serialize)]
struct AssistantClaims {
    iss: String,
    aud: String,
    sub: String,
    iat: u64,
    exp: u64,
    sid: Uuid,
    client_id: String,
    scope: String,
}

fn configured_keys() -> Result<Keys, TokenGeneratorError> {
    let jwt_secrets = jwt_secrets();
    let encoding_key = encoding_key_from_private_key(
        jwt_secrets.secret_key(),
        jwt_secrets.passphrase().as_bytes(),
    )?;
    let decoding_key = DecodingKey::from_rsa_pem(jwt_secrets.public_key())
        .map_err(|error| TokenGeneratorError::new(error.to_string()))?;

    Ok(Keys {
        encoding_key,
        decoding_key,
    })
}
