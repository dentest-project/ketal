use super::{access_token_access::AccessTokenAccess, jwt_token_decoder::JwtTokenDecoder};
use crate::{
    business::{
        RequestContext,
        entities::user::{
            User,
            user_gateway::{UserGateway, UserGatewayError},
        },
    },
    infrastructure::{
        config::jwt_secrets,
        transaction::{TransactionError, run_in_transaction},
    },
};
use jsonrpc_usecase::{ContextBuilderRequest, RequestHeaders};
use std::sync::Arc;

#[derive(Clone)]
pub struct RequestContextBuilder {
    user_gateway: Arc<dyn UserGateway>,
    access_token_access: AccessTokenAccess,
    token_decoder: Arc<JwtTokenDecoder>,
}

impl RequestContextBuilder {
    pub fn new(user_gateway: Arc<dyn UserGateway>, access_token_access: AccessTokenAccess) -> Self {
        let jwt_secrets = jwt_secrets();
        let token_decoder = JwtTokenDecoder::from_public_key(jwt_secrets.public_key())
            .expect("JWT_PUBLIC_KEY should contain a usable RSA PEM public key");

        Self {
            user_gateway,
            access_token_access,
            token_decoder: Arc::new(token_decoder),
        }
    }

    pub async fn build(&self, request: ContextBuilderRequest) -> RequestContext {
        self.build_from_headers(request.headers()).await
    }

    async fn build_from_headers(&self, headers: &RequestHeaders) -> RequestContext {
        if let Some(context) = self.access_token_access.context_carried_by(headers).await {
            return context;
        }
        let user = match bearer_token(headers) {
            Some(token) => self.user_from_token(token).await,
            None => None,
        };

        RequestContext::of_signed_in(user)
    }

    async fn user_from_token(&self, token: &str) -> Option<User> {
        let username = self.token_decoder.decode_username(token).ok()?;

        self.find_user_by_username(&username).await.ok().flatten()
    }

    async fn find_user_by_username(
        &self,
        username: &str,
    ) -> Result<Option<User>, TransactionError> {
        run_in_transaction(async {
            self.user_gateway
                .find_one_by_username(username)
                .await
                .map_err(|error| match error {
                    UserGatewayError::Gateway(error) => error.into(),
                    UserGatewayError::Unexpected(error) => error.into(),
                })
        })
        .await
    }
}

pub(super) fn bearer_token(headers: &RequestHeaders) -> Option<&str> {
    let authorization = headers.get("authorization")?;
    let mut parts = authorization.split_whitespace();
    let scheme = parts.next()?;
    let token = parts.next()?;

    if parts.next().is_some() || !scheme.eq_ignore_ascii_case("bearer") {
        return None;
    }

    Some(token)
}
