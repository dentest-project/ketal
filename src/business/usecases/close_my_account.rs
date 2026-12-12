mod default_close_my_account;

use crate::{
    business::{
        RequestContext,
        entities::{
            organization::organization_gateway::{OrganizationGateway, OrganizationGatewayError},
            organization_user::organization_user_gateway::{
                OrganizationUserGateway, OrganizationUserGatewayError,
            },
            project::project_gateway::{ProjectGateway, ProjectGatewayError},
            project_user::project_user_gateway::{ProjectUserGateway, ProjectUserGatewayError},
            user::{
                User,
                user_gateway::{UserGateway, UserGatewayError},
            },
        },
        error::{GatewayError, UnexpectedError, use_case_error},
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;

pub struct CloseMyAccount {
    user_gateway: Arc<dyn UserGateway>,
    organization_gateway: Arc<dyn OrganizationGateway>,
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    project_gateway: Arc<dyn ProjectGateway>,
    project_user_gateway: Arc<dyn ProjectUserGateway>,
}

use_case_error! {
    pub enum CloseMyAccountError {

        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<UserGatewayError> for CloseMyAccountError {
    fn from(error: UserGatewayError) -> Self {
        match error {
            UserGatewayError::Gateway(error) => error.into(),
            UserGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<OrganizationGatewayError> for CloseMyAccountError {
    fn from(error: OrganizationGatewayError) -> Self {
        match error {
            OrganizationGatewayError::OrganizationAlreadyExists(_) => UnexpectedError.into(),
            OrganizationGatewayError::Gateway(error) => error.into(),
            OrganizationGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<OrganizationUserGatewayError> for CloseMyAccountError {
    fn from(error: OrganizationUserGatewayError) -> Self {
        match error {
            OrganizationUserGatewayError::UserAlreadyPartOfOrganization(_) => {
                UnexpectedError.into()
            }
            OrganizationUserGatewayError::Gateway(error) => error.into(),
            OrganizationUserGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectGatewayError> for CloseMyAccountError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(_) => UnexpectedError.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectUserGatewayError> for CloseMyAccountError {
    fn from(error: ProjectUserGatewayError) -> Self {
        match error {
            ProjectUserGatewayError::UserAlreadyPartOfProject(_) => UnexpectedError.into(),
            ProjectUserGatewayError::Gateway(error) => error.into(),
            ProjectUserGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase(guards = [AuthenticatedUserGuard])]
impl CloseMyAccount {
    async fn execute(&self, _input: ()) -> Result<(), CloseMyAccountError> {
        let user = self.authenticated_user()?;
        self.archive_projects_left_without_administrator(&user)
            .await?;
        self.archive_organizations_left_without_administrator(&user)
            .await?;
        self.close_account(&user).await?;

        Ok(())
    }

    fn authenticated_user(&self) -> Result<User, CloseMyAccountError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn archive_projects_left_without_administrator(
        &self,
        user: &User,
    ) -> Result<(), CloseMyAccountError> {
        for mut project in self.project_gateway.find_by_member(user).await? {
            let members = self.project_user_gateway.find_by_project(&project).await?;
            let organization_members = self
                .organization_user_gateway
                .find_by_project(&project)
                .await?;
            let membership = self
                .project_user_gateway
                .find_one_by_project_and_user(&project, user)
                .await?
                .ok_or(UnexpectedError)?;
            if project.archive_when_its_last_administrator_leaves(
                &membership,
                &members,
                &organization_members,
            ) {
                self.project_gateway.save(&project).await?;
            }
        }

        Ok(())
    }

    async fn archive_organizations_left_without_administrator(
        &self,
        user: &User,
    ) -> Result<(), CloseMyAccountError> {
        for mut organization in self.organization_user_gateway.find_by_user(user).await? {
            let members = self
                .organization_user_gateway
                .find_by_organization(&organization)
                .await?;
            let membership = self
                .organization_user_gateway
                .find_one_by_organization_and_user(&organization, user)
                .await?
                .ok_or(UnexpectedError)?;
            if organization.archive_when_its_last_administrator_leaves(&membership, &members) {
                self.organization_gateway.save(&organization).await?;
            }
        }

        Ok(())
    }

    async fn close_account(&self, user: &User) -> Result<(), CloseMyAccountError> {
        Ok(self.user_gateway.delete(user).await?)
    }
}
