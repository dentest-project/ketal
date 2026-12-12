mod default_update_my_personal_information;
mod update_my_personal_information_input;

use crate::{
    business::{
        RequestContext,
        entities::user::{
            User,
            user_gateway::{UserGateway, UserGatewayError},
        },
        error::{
            GatewayError, PasswordEncoderError, UnexpectedError, UserAlreadyExistsError,
            use_case_error,
        },
        services::PasswordEncoder,
        usecases::outputs::user::UserDetailedOutput,
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;

pub use update_my_personal_information_input::UpdateMyPersonalInformationInput;

pub struct UpdateMyPersonalInformation {
    user_gateway: Arc<dyn UserGateway>,
    password_encoder: Arc<dyn PasswordEncoder>,
}

use_case_error! {
    pub enum UpdateMyPersonalInformationError {
        UserAlreadyExists(UserAlreadyExistsError),
        Gateway(GatewayError),
        PasswordEncoder(PasswordEncoderError),
        Unexpected(UnexpectedError),
    }
}

impl From<UserGatewayError> for UpdateMyPersonalInformationError {
    fn from(error: UserGatewayError) -> Self {
        match error {
            UserGatewayError::Gateway(error) => error.into(),
            UserGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase(guards = [AuthenticatedUserGuard])]
impl UpdateMyPersonalInformation {
    async fn execute(
        &self,
        input: UpdateMyPersonalInformationInput,
    ) -> Result<UserDetailedOutput, UpdateMyPersonalInformationError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;
        let mut authenticated_user = context.user.clone().ok_or(UnexpectedError)?;

        self.ensure_username_and_email_are_not_used_by_another_user(
            &authenticated_user,
            &input.username,
            &input.email,
        )
        .await?;
        let encoded_password = self.encode_new_password(input.password.as_deref())?;
        self.update_personal_information(
            &mut authenticated_user,
            input.username,
            input.email,
            encoded_password,
        )
        .await?;

        Ok((&authenticated_user).into())
    }

    async fn ensure_username_and_email_are_not_used_by_another_user(
        &self,
        authenticated_user: &User,
        username: &str,
        email: &str,
    ) -> Result<(), UpdateMyPersonalInformationError> {
        if self
            .user_gateway
            .find_one_by_email_or_username_excluding_user(email, username, authenticated_user)
            .await?
            .is_some()
        {
            return Err(UserAlreadyExistsError.into());
        }

        Ok(())
    }

    fn encode_new_password(
        &self,
        password: Option<&str>,
    ) -> Result<Option<String>, UpdateMyPersonalInformationError> {
        Ok(password
            .map(|password| self.password_encoder.encode(password))
            .transpose()?)
    }

    async fn update_personal_information(
        &self,
        authenticated_user: &mut User,
        username: String,
        email: String,
        encoded_password: Option<String>,
    ) -> Result<(), UpdateMyPersonalInformationError> {
        authenticated_user.update_personal_information(username, email, encoded_password);
        self.user_gateway.save(authenticated_user).await?;

        Ok(())
    }
}
