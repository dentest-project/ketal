mod create_step_input;
mod default_create_step;

use crate::{
    business::{
        OwnedEntityBuilder, RequestContext,
        entities::{
            domain_entity::domain_entity_gateway::{DomainEntityGateway, DomainEntityGatewayError},
            organization_user::organization_user_gateway::{
                OrganizationUserGateway, OrganizationUserGatewayError,
            },
            project::{
                Project,
                project_gateway::{ProjectGateway, ProjectGatewayError},
            },
            project_user::project_user_gateway::{ProjectUserGateway, ProjectUserGatewayError},
            step::{
                Step, StepBuilder,
                step_gateway::{StepGateway, StepGatewayError},
            },
            tag::{
                Tag,
                tag_gateway::{TagGateway, TagGatewayError},
            },
            user::User,
        },
        error::{
            FakeDataWithoutKindError, FixtureElementNotFoundError, GatewayError,
            ProjectArchivedError, ProjectNotFoundError, TagNotFoundError, UnexpectedError,
            UserNotAllowedToWriteInProjectError, use_case_error,
        },
        usecases::{inputs::StepPartInput, outputs::step::StepOutput},
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use create_step_input::CreateStepInput;

pub struct CreateStep {
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    project_gateway: Arc<dyn ProjectGateway>,
    project_user_gateway: Arc<dyn ProjectUserGateway>,
    tag_gateway: Arc<dyn TagGateway>,
    step_gateway: Arc<dyn StepGateway>,
    domain_entity_gateway: Arc<dyn DomainEntityGateway>,
}

use_case_error! {
    pub enum CreateStepError {
        FakeDataWithoutKind(FakeDataWithoutKindError),
        FixtureElementNotFound(FixtureElementNotFoundError),
        ProjectArchived(ProjectArchivedError),
        UserNotAllowedToWriteInProject(UserNotAllowedToWriteInProjectError),
        TagNotFound(TagNotFoundError),
        ProjectNotFound(ProjectNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationUserGatewayError> for CreateStepError {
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
impl From<ProjectGatewayError> for CreateStepError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(_) => UnexpectedError.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectUserGatewayError> for CreateStepError {
    fn from(error: ProjectUserGatewayError) -> Self {
        match error {
            ProjectUserGatewayError::UserAlreadyPartOfProject(_) => UnexpectedError.into(),
            ProjectUserGatewayError::Gateway(error) => error.into(),
            ProjectUserGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<TagGatewayError> for CreateStepError {
    fn from(error: TagGatewayError) -> Self {
        match error {
            TagGatewayError::Gateway(error) => error.into(),
            TagGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<DomainEntityGatewayError> for CreateStepError {
    fn from(error: DomainEntityGatewayError) -> Self {
        match error {
            DomainEntityGatewayError::DomainEntityAlreadyExists(_) => UnexpectedError.into(),
            DomainEntityGatewayError::Gateway(error) => error.into(),
            DomainEntityGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<StepGatewayError> for CreateStepError {
    fn from(error: StepGatewayError) -> Self {
        match error {
            StepGatewayError::Gateway(error) => error.into(),
            StepGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase(guards = [AuthenticatedUserGuard])]
impl CreateStep {
    async fn execute(&self, input: CreateStepInput) -> Result<StepOutput, CreateStepError> {
        let user = self.authenticated_user()?;
        let project = self.retrieve_project(input.project_id).await?;
        self.ensure_can_write(&project, &user).await?;
        project.ensure_is_not_archived()?;
        let tags = self.choose_tags(&project, &input.tag_ids).await?;
        let step = StepBuilder::within(&project)
            .of_type(input.kind)
            .with_extra_param_type(input.extra_param_type)
            .with_extra_param_template(input.extra_param_template)
            .with_parts(
                input
                    .parts
                    .into_iter()
                    .map(StepPartInput::into_part)
                    .collect(),
            )
            .with_tags(tags)
            .build();
        step.ensure_fake_data_has_a_kind()?;
        self.ensure_fixture_elements_exist(&step, &project).await?;
        self.step_gateway.save(&step).await?;

        Ok((&step).into())
    }

    fn authenticated_user(&self) -> Result<User, CreateStepError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_project(&self, project_id: Uuid) -> Result<Project, CreateStepError> {
        self.project_gateway
            .find_one_by_id(project_id)
            .await?
            .ok_or_else(|| ProjectNotFoundError.into())
    }

    async fn ensure_can_write(
        &self,
        project: &Project,
        user: &User,
    ) -> Result<(), CreateStepError> {
        let project_membership = self
            .project_user_gateway
            .find_one_by_project_and_user(project, user)
            .await?;
        let organization_membership = self
            .organization_user_gateway
            .find_one_by_project_and_user(project, user)
            .await?;
        project.ensure_can_be_written_by(
            project_membership.as_ref(),
            organization_membership.as_ref(),
        )?;

        Ok(())
    }

    async fn ensure_fixture_elements_exist(
        &self,
        step: &Step,
        project: &Project,
    ) -> Result<(), CreateStepError> {
        let entities = self.domain_entity_gateway.find_by_project(project).await?;
        step.ensure_fixture_elements_exist_among(&entities)?;

        Ok(())
    }

    async fn choose_tags(
        &self,
        project: &Project,
        tag_ids: &[Uuid],
    ) -> Result<Vec<Tag>, CreateStepError> {
        let available = self.tag_gateway.find_by_project(project).await?;

        Ok(Tag::chosen_among(&available, tag_ids)?)
    }
}
