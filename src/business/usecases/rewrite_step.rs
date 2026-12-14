mod default_rewrite_step;
mod rewrite_step_input;

use crate::{
    business::{
        RequestContext,
        entities::{
            domain_entity::domain_entity_gateway::{DomainEntityGateway, DomainEntityGatewayError},
            feature::{
                Feature,
                feature_gateway::{FeatureGateway, FeatureGatewayError},
            },
            organization_user::organization_user_gateway::{
                OrganizationUserGateway, OrganizationUserGatewayError,
            },
            project::{
                Project,
                project_gateway::{ProjectGateway, ProjectGatewayError},
            },
            project_user::project_user_gateway::{ProjectUserGateway, ProjectUserGatewayError},
            step::{
                Step,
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
            ProjectArchivedError, StepNotFoundError, StepPartUsedInScenariosError,
            TagNotFoundError, UnexpectedError, UserNotAllowedToWriteInProjectError, use_case_error,
        },
        usecases::{inputs::StepPartInput, outputs::step::StepOutput},
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use rewrite_step_input::RewriteStepInput;

pub struct RewriteStep {
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    project_gateway: Arc<dyn ProjectGateway>,
    project_user_gateway: Arc<dyn ProjectUserGateway>,
    tag_gateway: Arc<dyn TagGateway>,
    step_gateway: Arc<dyn StepGateway>,
    domain_entity_gateway: Arc<dyn DomainEntityGateway>,
    feature_gateway: Arc<dyn FeatureGateway>,
}

use_case_error! {
    pub enum RewriteStepError {
        FakeDataWithoutKind(FakeDataWithoutKindError),
        FixtureElementNotFound(FixtureElementNotFoundError),
        ProjectArchived(ProjectArchivedError),
        UserNotAllowedToWriteInProject(UserNotAllowedToWriteInProjectError),
        StepPartUsedInScenarios(StepPartUsedInScenariosError),
        TagNotFound(TagNotFoundError),
        StepNotFound(StepNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationUserGatewayError> for RewriteStepError {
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
impl From<ProjectGatewayError> for RewriteStepError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(_) => UnexpectedError.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectUserGatewayError> for RewriteStepError {
    fn from(error: ProjectUserGatewayError) -> Self {
        match error {
            ProjectUserGatewayError::UserAlreadyPartOfProject(_) => UnexpectedError.into(),
            ProjectUserGatewayError::Gateway(error) => error.into(),
            ProjectUserGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<FeatureGatewayError> for RewriteStepError {
    fn from(error: FeatureGatewayError) -> Self {
        match error {
            FeatureGatewayError::FeatureAlreadyExists(_) => UnexpectedError.into(),
            FeatureGatewayError::Gateway(error) => error.into(),
            FeatureGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<TagGatewayError> for RewriteStepError {
    fn from(error: TagGatewayError) -> Self {
        match error {
            TagGatewayError::Gateway(error) => error.into(),
            TagGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<DomainEntityGatewayError> for RewriteStepError {
    fn from(error: DomainEntityGatewayError) -> Self {
        match error {
            DomainEntityGatewayError::DomainEntityAlreadyExists(_) => UnexpectedError.into(),
            DomainEntityGatewayError::Gateway(error) => error.into(),
            DomainEntityGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<StepGatewayError> for RewriteStepError {
    fn from(error: StepGatewayError) -> Self {
        match error {
            StepGatewayError::Gateway(error) => error.into(),
            StepGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase(guards = [AuthenticatedUserGuard])]
impl RewriteStep {
    async fn execute(&self, input: RewriteStepInput) -> Result<StepOutput, RewriteStepError> {
        let user = self.authenticated_user()?;
        let mut step = self.retrieve_step(input.step_id).await?;
        let project = self.project_of_step(&step).await?;
        self.ensure_can_write(&project, &user).await?;
        project.ensure_is_not_archived()?;
        let tags = self.choose_tags(&project, &input.tag_ids).await?;
        let features_using_step = self.feature_gateway.find_using_step(&step).await?;
        let parts_used_in_scenarios = Feature::parts_of_step_used_in(&features_using_step, &step);
        step.rewrite(
            input
                .parts
                .into_iter()
                .map(StepPartInput::into_part)
                .collect(),
            tags,
            input.extra_param_template,
            &parts_used_in_scenarios,
        )?;
        step.ensure_fake_data_has_a_kind()?;
        self.ensure_fixture_elements_exist(&step, &project).await?;
        self.step_gateway.save(&step).await?;

        Ok((&step).into())
    }

    fn authenticated_user(&self) -> Result<User, RewriteStepError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_step(&self, step_id: Uuid) -> Result<Step, RewriteStepError> {
        self.step_gateway
            .find_one_by_id(step_id)
            .await?
            .ok_or_else(|| StepNotFoundError.into())
    }

    async fn project_of_step(&self, step: &Step) -> Result<Project, RewriteStepError> {
        Ok(self
            .project_gateway
            .find_one_by_step(step)
            .await?
            .ok_or(UnexpectedError)?)
    }

    async fn ensure_can_write(
        &self,
        project: &Project,
        user: &User,
    ) -> Result<(), RewriteStepError> {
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
    ) -> Result<(), RewriteStepError> {
        let entities = self.domain_entity_gateway.find_by_project(project).await?;
        step.ensure_fixture_elements_exist_among(&entities)?;

        Ok(())
    }

    async fn choose_tags(
        &self,
        project: &Project,
        tag_ids: &[Uuid],
    ) -> Result<Vec<Tag>, RewriteStepError> {
        let available = self.tag_gateway.find_by_project(project).await?;

        Ok(Tag::chosen_among(&available, tag_ids)?)
    }
}
