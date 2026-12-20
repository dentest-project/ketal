mod create_project_input;
mod default_create_project;

use crate::{
    business::{
        EntityBuilder, RelationshipBuilder, RequestContext,
        entities::{
            organization::{
                Organization,
                organization_gateway::{OrganizationGateway, OrganizationGatewayError},
            },
            organization_user::organization_user_gateway::{
                OrganizationUserGateway, OrganizationUserGatewayError,
            },
            project::{
                Project, ProjectBuilder, ProjectVisibility,
                project_gateway::{ProjectGateway, ProjectGatewayError},
                project_presenter::ProjectSeenBy,
            },
            project_user::{
                ProjectUser, ProjectUserBuilder,
                project_user_gateway::{ProjectUserGateway, ProjectUserGatewayError},
            },
            user::User,
        },
        error::{
            GatewayError, OrganizationArchivedError, OrganizationNotFoundError,
            ProjectAlreadyExistsError, UnexpectedError,
            UserNotAllowedToCreateProjectInOrganizationError, use_case_error,
        },
        usecases::outputs::project::ProjectDetailedOutput,
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use create_project_input::CreateProjectInput;

pub struct CreateProject {
    organization_gateway: Arc<dyn OrganizationGateway>,
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    project_gateway: Arc<dyn ProjectGateway>,
    project_user_gateway: Arc<dyn ProjectUserGateway>,
}

use_case_error! {
    pub enum CreateProjectError {
        OrganizationArchived(OrganizationArchivedError),
        UserNotAllowedToCreateProjectInOrganization(UserNotAllowedToCreateProjectInOrganizationError),
        ProjectAlreadyExists(ProjectAlreadyExistsError),
        OrganizationNotFound(OrganizationNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationGatewayError> for CreateProjectError {
    fn from(error: OrganizationGatewayError) -> Self {
        match error {
            OrganizationGatewayError::OrganizationAlreadyExists(_) => UnexpectedError.into(),
            OrganizationGatewayError::Gateway(error) => error.into(),
            OrganizationGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<OrganizationUserGatewayError> for CreateProjectError {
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
impl From<ProjectGatewayError> for CreateProjectError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(error) => error.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectUserGatewayError> for CreateProjectError {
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
impl CreateProject {
    async fn execute(
        &self,
        input: CreateProjectInput,
    ) -> Result<ProjectDetailedOutput, CreateProjectError> {
        let user = self.authenticated_user()?;
        let organization = match input.organization_id {
            Some(organization_id) => {
                let organization = self.retrieve_organization(organization_id).await?;
                self.ensure_can_create_projects_in(&organization, &user)
                    .await?;
                organization.ensure_is_not_archived()?;
                Some(organization)
            }
            None => None,
        };
        let project = self
            .create_project(
                input.title,
                input.description,
                input.visibility,
                organization.as_ref(),
            )
            .await?;
        let membership = self.make_creator_administrate(&project, &user).await?;

        Ok(ProjectSeenBy {
            project: &project,
            membership: Some(&membership),
            organization_membership: None,
        }
        .into())
    }

    fn authenticated_user(&self) -> Result<User, CreateProjectError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_organization(
        &self,
        organization_id: Uuid,
    ) -> Result<Organization, CreateProjectError> {
        self.organization_gateway
            .find_one_by_id(organization_id)
            .await?
            .ok_or_else(|| OrganizationNotFoundError.into())
    }

    async fn ensure_can_create_projects_in(
        &self,
        organization: &Organization,
        user: &User,
    ) -> Result<(), CreateProjectError> {
        let membership = self
            .organization_user_gateway
            .find_one_by_organization_and_user(organization, user)
            .await?
            .ok_or(UserNotAllowedToCreateProjectInOrganizationError)?;
        membership.ensure_can_create_projects()?;

        Ok(())
    }

    async fn create_project(
        &self,
        title: String,
        description: String,
        visibility: ProjectVisibility,
        organization: Option<&Organization>,
    ) -> Result<Project, CreateProjectError> {
        let builder = ProjectBuilder::init()
            .with_title(title)
            .with_description(description)
            .with_visibility(visibility);
        let project = match organization {
            Some(organization) => builder.within(organization),
            None => builder,
        }
        .build();
        self.project_gateway.save(&project).await?;

        Ok(project)
    }

    async fn make_creator_administrate(
        &self,
        project: &Project,
        creator: &User,
    ) -> Result<ProjectUser, CreateProjectError> {
        let mut membership = ProjectUserBuilder::between(project, creator).build();
        membership.make_admin();
        self.project_user_gateway.save(&membership).await?;

        Ok(membership)
    }
}
