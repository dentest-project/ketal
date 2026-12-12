mod default_list_organization_projects;
mod list_organization_projects_input;

use crate::business::{
    RequestContext,
    entities::{
        organization::{
            Organization,
            organization_gateway::{OrganizationGateway, OrganizationGatewayError},
        },
        organization_user::{
            OrganizationUser,
            organization_user_gateway::{OrganizationUserGateway, OrganizationUserGatewayError},
        },
        project::{
            Project,
            project_gateway::{ProjectGateway, ProjectGatewayError},
        },
        project_user::{
            ProjectUser,
            project_user_gateway::{ProjectUserGateway, ProjectUserGatewayError},
        },
        user::User,
    },
    error::{GatewayError, OrganizationNotFoundError, UnexpectedError, use_case_error},
    usecases::outputs::project::ProjectListOutput,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use list_organization_projects_input::ListOrganizationProjectsInput;

pub struct ListOrganizationProjects {
    organization_gateway: Arc<dyn OrganizationGateway>,
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    project_gateway: Arc<dyn ProjectGateway>,
    project_user_gateway: Arc<dyn ProjectUserGateway>,
}

use_case_error! {
    pub enum ListOrganizationProjectsError {
        OrganizationNotFound(OrganizationNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationGatewayError> for ListOrganizationProjectsError {
    fn from(error: OrganizationGatewayError) -> Self {
        match error {
            OrganizationGatewayError::OrganizationAlreadyExists(_) => UnexpectedError.into(),
            OrganizationGatewayError::Gateway(error) => error.into(),
            OrganizationGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<OrganizationUserGatewayError> for ListOrganizationProjectsError {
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
impl From<ProjectGatewayError> for ListOrganizationProjectsError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(_) => UnexpectedError.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectUserGatewayError> for ListOrganizationProjectsError {
    fn from(error: ProjectUserGatewayError) -> Self {
        match error {
            ProjectUserGatewayError::UserAlreadyPartOfProject(_) => UnexpectedError.into(),
            ProjectUserGatewayError::Gateway(error) => error.into(),
            ProjectUserGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase]
impl ListOrganizationProjects {
    async fn execute(
        &self,
        input: ListOrganizationProjectsInput,
    ) -> Result<ProjectListOutput, ListOrganizationProjectsError> {
        let requester = self.requester()?;
        let organization = self.retrieve_organization(input.organization_id).await?;
        let organization_membership = self
            .organization_membership_of(&organization, requester.as_ref())
            .await?;
        let project_memberships = self.project_memberships_of(requester.as_ref()).await?;
        let projects = self.retrieve_projects(&organization).await?;
        let listed_projects: Vec<Project> = projects
            .into_iter()
            .filter(|project| {
                let project_membership = project_memberships
                    .iter()
                    .find(|membership| membership.concerns(project));
                project.can_be_read_by(project_membership, organization_membership.as_ref())
            })
            .collect();

        Ok(listed_projects.as_slice().into())
    }

    fn requester(&self) -> Result<Option<User>, ListOrganizationProjectsError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone())
    }

    async fn retrieve_organization(
        &self,
        organization_id: Uuid,
    ) -> Result<Organization, ListOrganizationProjectsError> {
        self.organization_gateway
            .find_one_by_id(organization_id)
            .await?
            .ok_or_else(|| OrganizationNotFoundError.into())
    }

    async fn organization_membership_of(
        &self,
        organization: &Organization,
        requester: Option<&User>,
    ) -> Result<Option<OrganizationUser>, ListOrganizationProjectsError> {
        match requester {
            Some(user) => Ok(self
                .organization_user_gateway
                .find_one_by_organization_and_user(organization, user)
                .await?),
            None => Ok(None),
        }
    }

    async fn project_memberships_of(
        &self,
        requester: Option<&User>,
    ) -> Result<Vec<ProjectUser>, ListOrganizationProjectsError> {
        match requester {
            Some(user) => Ok(self.project_user_gateway.find_by_user(user).await?),
            None => Ok(Vec::new()),
        }
    }

    async fn retrieve_projects(
        &self,
        organization: &Organization,
    ) -> Result<Vec<Project>, ListOrganizationProjectsError> {
        Ok(self
            .project_gateway
            .find_by_organization(organization)
            .await?)
    }
}
