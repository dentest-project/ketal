use crate::business::{
    entities::{assistant_scope::AssistantScope, user::User},
    error::{
        AccessTokenCannotManageAccountError, AccessTokenNotAllowedToWriteError, use_case_error,
    },
    grants, is_kept_from_delegates,
};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RequestContext {
    pub user: Option<User>,
    pub access_token_scopes: Option<Vec<AssistantScope>>,
}

use_case_error! {
    pub enum AccessTokenRefusal {
        AccessTokenCannotManageAccount(AccessTokenCannotManageAccountError),
        AccessTokenNotAllowedToWrite(AccessTokenNotAllowedToWriteError),
    }
}

impl RequestContext {
    pub fn of_signed_in(user: Option<User>) -> Self {
        Self {
            user,
            access_token_scopes: None,
        }
    }

    pub fn ensure_can_call(&self, use_case: &str) -> Result<(), AccessTokenRefusal> {
        let Some(scopes) = &self.access_token_scopes else {
            return Ok(());
        };
        if is_kept_from_delegates(use_case) {
            return Err(AccessTokenCannotManageAccountError::calling(use_case).into());
        }
        if !grants(scopes, use_case) {
            return Err(AccessTokenNotAllowedToWriteError::calling(use_case).into());
        }

        Ok(())
    }
}
