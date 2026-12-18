mod copy_background_from_feature_input;
mod default_copy_background_from_feature;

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
            user::User,
        },
        error::{
            BackgroundNotEmptyError, FeatureCannotCopyItsOwnBackgroundError,
            FeatureHasNoBackgroundError, FeatureNotDraftError, FeatureNotFoundError, GatewayError,
            ProjectArchivedError, ScenarioNotABackgroundError, ScenarioNotFoundError,
            UnexpectedError, UserNotAllowedToWriteInProjectError, use_case_error,
        },
        usecases::outputs::feature::FeatureDetailedOutput,
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use copy_background_from_feature_input::CopyBackgroundFromFeatureInput;

pub struct CopyBackgroundFromFeature {
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    project_gateway: Arc<dyn ProjectGateway>,
    project_user_gateway: Arc<dyn ProjectUserGateway>,
    feature_gateway: Arc<dyn FeatureGateway>,
}

use_case_error! {
    pub enum CopyBackgroundFromFeatureError {
        ProjectArchived(ProjectArchivedError),
        UserNotAllowedToWriteInProject(UserNotAllowedToWriteInProjectError),
        FeatureNotDraft(FeatureNotDraftError),
        ScenarioNotFound(ScenarioNotFoundError),
        ScenarioNotABackground(ScenarioNotABackgroundError),
        BackgroundNotEmpty(BackgroundNotEmptyError),
        FeatureCannotCopyItsOwnBackground(FeatureCannotCopyItsOwnBackgroundError),
        FeatureHasNoBackground(FeatureHasNoBackgroundError),
        FeatureNotFound(FeatureNotFoundError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationUserGatewayError> for CopyBackgroundFromFeatureError {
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
impl From<ProjectGatewayError> for CopyBackgroundFromFeatureError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(_) => UnexpectedError.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectUserGatewayError> for CopyBackgroundFromFeatureError {
    fn from(error: ProjectUserGatewayError) -> Self {
        match error {
            ProjectUserGatewayError::UserAlreadyPartOfProject(_) => UnexpectedError.into(),
            ProjectUserGatewayError::Gateway(error) => error.into(),
            ProjectUserGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<FeatureGatewayError> for CopyBackgroundFromFeatureError {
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
impl CopyBackgroundFromFeature {
    async fn execute(
        &self,
        input: CopyBackgroundFromFeatureInput,
    ) -> Result<FeatureDetailedOutput, CopyBackgroundFromFeatureError> {
        let user = self.authenticated_user()?;
        let feature = self.retrieve_feature(input.feature_id).await?;
        let project = self.project_of_feature(&feature).await?;
        self.ensure_can_write(&project, &user).await?;
        project.ensure_is_not_archived()?;
        feature.ensure_is_draft()?;
        let background = feature.scenario(input.background_id)?;
        background.ensure_is_background()?;
        background.ensure_is_empty()?;
        let source = self
            .retrieve_source_feature(&project, input.source_feature_id)
            .await?;
        feature.ensure_is_not(&source)?;
        let source_background = source.background()?;
        let event = feature.copy_background(&background, &source_background, &user);
        let feature = self.record(&event, input.feature_id).await?;

        Ok((&feature).into())
    }

    fn authenticated_user(&self) -> Result<User, CopyBackgroundFromFeatureError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_feature(
        &self,
        feature_id: Uuid,
    ) -> Result<Feature, CopyBackgroundFromFeatureError> {
        self.feature_gateway
            .find_one_by_id(feature_id)
            .await?
            .ok_or_else(|| FeatureNotFoundError.into())
    }

    async fn project_of_feature(
        &self,
        feature: &Feature,
    ) -> Result<Project, CopyBackgroundFromFeatureError> {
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
    ) -> Result<(), CopyBackgroundFromFeatureError> {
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

    async fn retrieve_source_feature(
        &self,
        project: &Project,
        feature_id: Uuid,
    ) -> Result<Feature, CopyBackgroundFromFeatureError> {
        let source = self.retrieve_feature(feature_id).await?;
        if self.project_of_feature(&source).await? != *project {
            return Err(FeatureNotFoundError.into());
        }

        Ok(source)
    }

    async fn record(
        &self,
        event: &FeatureEvent,
        feature_id: Uuid,
    ) -> Result<Feature, CopyBackgroundFromFeatureError> {
        self.feature_gateway.record(event).await?;
        let feature = self.retrieve_feature(feature_id).await?;

        Ok(feature)
    }
}
