mod default_search_users;
mod search_users_input;

use crate::{
    business::{
        entities::user::{
            User,
            user_gateway::{UserGateway, UserGatewayError},
        },
        error::{GatewayError, UnexpectedError, use_case_error},
        usecases::outputs::user::UserListOutput,
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::UseCase;
use macros::Transactional;
use std::sync::Arc;

pub use search_users_input::SearchUsersInput;

pub struct SearchUsers {
    user_gateway: Arc<dyn UserGateway>,
}

use_case_error! {
    pub enum SearchUsersError {

        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<UserGatewayError> for SearchUsersError {
    fn from(error: UserGatewayError) -> Self {
        match error {
            UserGatewayError::Gateway(error) => error.into(),
            UserGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase(guards = [AuthenticatedUserGuard])]
impl SearchUsers {
    async fn execute(&self, input: SearchUsersInput) -> Result<UserListOutput, SearchUsersError> {
        let users = self.search_users(&input.search).await?;

        Ok(users.as_slice().into())
    }

    async fn search_users(&self, search: &str) -> Result<Vec<User>, SearchUsersError> {
        if search.is_empty() {
            return Ok(Vec::new());
        }

        Ok(self
            .user_gateway
            .find_by_username_containing(search)
            .await?)
    }
}
