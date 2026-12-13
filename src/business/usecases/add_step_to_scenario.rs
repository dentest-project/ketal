mod add_step_to_scenario_input;
mod default_add_step_to_scenario;

use crate::{
    business::{
        RequestContext,
        entities::{
            feature::{
                Feature, FeatureEvent,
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
            user::User,
        },
        error::{
            FeatureNotDraftError, FeatureNotFoundError, GatewayError, ProjectArchivedError,
            ScenarioNotFoundError, StepNotFoundError, UnexpectedError,
            UserNotAllowedToWriteInProjectError, use_case_error,
        },
        services::FakeDataGenerator,
        usecases::outputs::feature::FeatureDetailedOutput,
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use add_step_to_scenario_input::AddStepToScenarioInput;

pub struct AddStepToScenario {
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    project_gateway: Arc<dyn ProjectGateway>,
    project_user_gateway: Arc<dyn ProjectUserGateway>,
    feature_gateway: Arc<dyn FeatureGateway>,
    step_gateway: Arc<dyn StepGateway>,
    fake_data_generator: Arc<dyn FakeDataGenerator>,
}

use_case_error! {
    pub enum AddStepToScenarioError {
        ProjectArchived(ProjectArchivedError),
        UserNotAllowedToWriteInProject(UserNotAllowedToWriteInProjectError),
        FeatureNotDraft(FeatureNotDraftError),
        ScenarioNotFound(ScenarioNotFoundError),
        StepNotFound(StepNotFoundError),
        FeatureNotFound(FeatureNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationUserGatewayError> for AddStepToScenarioError {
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
impl From<ProjectGatewayError> for AddStepToScenarioError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(_) => UnexpectedError.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectUserGatewayError> for AddStepToScenarioError {
    fn from(error: ProjectUserGatewayError) -> Self {
        match error {
            ProjectUserGatewayError::UserAlreadyPartOfProject(_) => UnexpectedError.into(),
            ProjectUserGatewayError::Gateway(error) => error.into(),
            ProjectUserGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<StepGatewayError> for AddStepToScenarioError {
    fn from(error: StepGatewayError) -> Self {
        match error {
            StepGatewayError::Gateway(error) => error.into(),
            StepGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<FeatureGatewayError> for AddStepToScenarioError {
    fn from(error: FeatureGatewayError) -> Self {
        match error {
            FeatureGatewayError::FeatureAlreadyExists(_) => UnexpectedError.into(),
            FeatureGatewayError::Gateway(error) => error.into(),
            FeatureGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase(guards = [AuthenticatedUserGuard])]
impl AddStepToScenario {
    async fn execute(
        &self,
        input: AddStepToScenarioInput,
    ) -> Result<FeatureDetailedOutput, AddStepToScenarioError> {
        let user = self.authenticated_user()?;
        let feature = self.retrieve_feature(input.feature_id).await?;
        let project = self.project_of_feature(&feature).await?;
        self.ensure_can_write(&project, &user).await?;
        project.ensure_is_not_archived()?;
        feature.ensure_is_draft()?;
        let scenario = feature.scenario(input.scenario_id)?;
        let step = self.retrieve_step(&project, input.step_id).await?;
        let event = feature.add_step_to_scenario(
            &scenario,
            &step,
            &user,
            self.fake_data_generator.as_ref(),
        );
        let feature = self.record(&event, input.feature_id).await?;

        Ok((&feature).into())
    }

    fn authenticated_user(&self) -> Result<User, AddStepToScenarioError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_feature(&self, feature_id: Uuid) -> Result<Feature, AddStepToScenarioError> {
        self.feature_gateway
            .find_one_by_id(feature_id)
            .await?
            .ok_or_else(|| FeatureNotFoundError.into())
    }

    async fn project_of_feature(
        &self,
        feature: &Feature,
    ) -> Result<Project, AddStepToScenarioError> {
        Ok(self
            .project_gateway
            .find_one_by_feature(feature)
            .await?
            .ok_or(UnexpectedError)?)
    }

    async fn ensure_can_write(
        &self,
        project: &Project,
        user: &User,
    ) -> Result<(), AddStepToScenarioError> {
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

    async fn retrieve_step(
        &self,
        project: &Project,
        step_id: Uuid,
    ) -> Result<Step, AddStepToScenarioError> {
        let steps = self.step_gateway.find_by_project(project).await?;

        Ok(Step::chosen_among(&steps, step_id)?)
    }

    async fn record(
        &self,
        event: &FeatureEvent,
        feature_id: Uuid,
    ) -> Result<Feature, AddStepToScenarioError> {
        self.feature_gateway.record(event).await?;
        let feature = self.retrieve_feature(feature_id).await?;

        Ok(feature)
    }
}
