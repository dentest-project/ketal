use crate::{
    business::{
        RequestContext,
        error::{UnexpectedError, use_case_error},
        usecases::outputs::user::UserDetailedOutput,
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};

#[derive(Default)]
pub struct WhoAmI;

use_case_error! {
    pub enum WhoAmIError {
        Unexpected(UnexpectedError),
    }
}

#[UseCase(guards = [AuthenticatedUserGuard])]
impl WhoAmI {
    async fn execute(&self, _input: ()) -> Result<UserDetailedOutput, WhoAmIError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;
        let user = context.user.as_ref().ok_or(UnexpectedError)?;

        Ok(user.into())
    }
}
