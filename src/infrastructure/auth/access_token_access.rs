use super::request_context_builder::bearer_token;
use crate::{
    business::{
        RequestContext,
        entities::access_token::{
            AccessToken,
            access_token_gateway::{AccessTokenGateway, AccessTokenGatewayError},
        },
    },
    infrastructure::transaction::{TransactionError, run_in_transaction},
};
use jsonrpc_usecase::RequestHeaders;
use std::sync::Arc;

#[derive(Clone)]
pub struct AccessTokenAccess {
    access_token_gateway: Arc<dyn AccessTokenGateway>,
}

impl AccessTokenAccess {
    pub fn new(access_token_gateway: Arc<dyn AccessTokenGateway>) -> Self {
        Self {
            access_token_gateway,
        }
    }

    pub async fn context_carried_by(&self, headers: &RequestHeaders) -> Option<RequestContext> {
        let secret = secret_carried_by(headers)?;
        let context = self.use_token(secret).await.ok().flatten();

        Some(context.unwrap_or_default())
    }

    pub async fn context_granted_through(
        &self,
        headers: &RequestHeaders,
    ) -> Option<RequestContext> {
        let secret = secret_carried_by(headers)?;

        self.read_token(secret).await.ok().flatten()
    }

    async fn use_token(&self, secret: &str) -> Result<Option<RequestContext>, TransactionError> {
        run_in_transaction(async {
            let Some(mut access_token) = self.usable_token(secret).await? else {
                return Ok(None);
            };
            if access_token.remember_use() {
                self.access_token_gateway
                    .save(&access_token)
                    .await
                    .map_err(transaction_error)?;
            }

            Ok(Some(RequestContext::from(&access_token)))
        })
        .await
    }

    async fn read_token(&self, secret: &str) -> Result<Option<RequestContext>, TransactionError> {
        run_in_transaction(async {
            Ok(self
                .usable_token(secret)
                .await?
                .as_ref()
                .map(RequestContext::from))
        })
        .await
    }

    async fn usable_token(&self, secret: &str) -> Result<Option<AccessToken>, TransactionError> {
        Ok(self
            .access_token_gateway
            .find_one_by_secret(secret)
            .await
            .map_err(transaction_error)?
            .filter(|access_token| !access_token.is_expired()))
    }
}

fn secret_carried_by(headers: &RequestHeaders) -> Option<&str> {
    bearer_token(headers).filter(|token| AccessToken::can_be(token))
}

fn transaction_error(error: AccessTokenGatewayError) -> TransactionError {
    match error {
        AccessTokenGatewayError::Gateway(error) => error.into(),
        AccessTokenGatewayError::Unexpected(error) => error.into(),
    }
}
