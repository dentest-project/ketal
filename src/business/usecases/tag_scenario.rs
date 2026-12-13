mod default_tag_scenario;
mod tag_scenario_input;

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
            tag::{
                Tag,
                tag_gateway::{TagGateway, TagGatewayError},
            },
            user::User,
        },
        error::{
            FeatureNotDraftError, FeatureNotFoundError, GatewayError, ProjectArchivedError,
            ScenarioAlreadyTaggedError, ScenarioNotFoundError, TagNotFoundError, UnexpectedError,
            UserNotAllowedToWriteInProjectError, use_case_error,
        },
        usecases::outputs::feature::FeatureDetailedOutput,
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use tag_scenario_input::TagScenarioInput;

pub struct TagScenario {
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    project_gateway: Arc<dyn ProjectGateway>,
    project_user_gateway: Arc<dyn ProjectUserGateway>,
    feature_gateway: Arc<dyn FeatureGateway>,
    tag_gateway: Arc<dyn TagGateway>,
}

use_case_error! {
    pub enum TagScenarioError {
        ProjectArchived(ProjectArchivedError),
        UserNotAllowedToWriteInProject(UserNotAllowedToWriteInProjectError),
        FeatureNotDraft(FeatureNotDraftError),
        ScenarioNotFound(ScenarioNotFoundError),
        TagNotFound(TagNotFoundError),
        ScenarioAlreadyTagged(ScenarioAlreadyTaggedError),
        FeatureNotFound(FeatureNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationUserGatewayError> for TagScenarioError {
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
impl From<ProjectGatewayError> for TagScenarioError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(_) => UnexpectedError.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectUserGatewayError> for TagScenarioError {
    fn from(error: ProjectUserGatewayError) -> Self {
        match error {
            ProjectUserGatewayError::UserAlreadyPartOfProject(_) => UnexpectedError.into(),
            ProjectUserGatewayError::Gateway(error) => error.into(),
            ProjectUserGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<TagGatewayError> for TagScenarioError {
    fn from(error: TagGatewayError) -> Self {
        match error {
            TagGatewayError::Gateway(error) => error.into(),
            TagGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<FeatureGatewayError> for TagScenarioError {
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
impl TagScenario {
    async fn execute(
        &self,
        input: TagScenarioInput,
    ) -> Result<FeatureDetailedOutput, TagScenarioError> {
        let user = self.authenticated_user()?;
        let feature = self.retrieve_feature(input.feature_id).await?;
        let project = self.project_of_feature(&feature).await?;
        self.ensure_can_write(&project, &user).await?;
        project.ensure_is_not_archived()?;
        feature.ensure_is_draft()?;
        let scenario = feature.scenario(input.scenario_id)?;
        let tag = self.retrieve_tag(&project, input.tag_id).await?;
        let event = feature.tag_scenario(&scenario, &tag, &user)?;
        let feature = self.record(&event, input.feature_id).await?;

        Ok((&feature).into())
    }

    fn authenticated_user(&self) -> Result<User, TagScenarioError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_feature(&self, feature_id: Uuid) -> Result<Feature, TagScenarioError> {
        self.feature_gateway
            .find_one_by_id(feature_id)
            .await?
            .ok_or_else(|| FeatureNotFoundError.into())
    }

    async fn project_of_feature(&self, feature: &Feature) -> Result<Project, TagScenarioError> {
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
    ) -> Result<(), TagScenarioError> {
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

    async fn retrieve_tag(&self, project: &Project, tag_id: Uuid) -> Result<Tag, TagScenarioError> {
        let tags = self.tag_gateway.find_by_project(project).await?;

        Ok(Tag::chosen_among(&tags, &[tag_id])?
            .pop()
            .ok_or(UnexpectedError)?)
    }

    async fn record(
        &self,
        event: &FeatureEvent,
        feature_id: Uuid,
    ) -> Result<Feature, TagScenarioError> {
        self.feature_gateway.record(event).await?;
        let feature = self.retrieve_feature(feature_id).await?;

        Ok(feature)
    }
}
