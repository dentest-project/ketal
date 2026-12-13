mod default_synchronize_issue;
mod synchronize_issue_input;

use crate::{
    business::{
        RequestContext,
        entities::{
            feature::{
                Feature, FeatureIssue,
                feature_gateway::{FeatureGateway, FeatureGatewayError},
            },
            organization_issue_tracker::{
                OrganizationIssueTracker,
                issue_tracker_client::IssueTrackerClient,
                organization_issue_tracker_gateway::{
                    OrganizationIssueTrackerGateway, OrganizationIssueTrackerGatewayError,
                },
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
            FeatureNotFoundError, GatewayError, IssueNotFoundError,
            IssueSynchronizationFailedError, IssueTrackerConfigurationNotFoundError,
            UnexpectedError, UserNotAllowedToWriteInProjectError, use_case_error,
        },
    },
    infrastructure::guards::AuthenticatedUserGuard,
};
use jsonrpc_usecase::{UseCase, current_context};
use macros::Transactional;
use std::sync::Arc;
use uuid::Uuid;

pub use synchronize_issue_input::SynchronizeIssueInput;

pub struct SynchronizeIssue {
    organization_user_gateway: Arc<dyn OrganizationUserGateway>,
    project_gateway: Arc<dyn ProjectGateway>,
    project_user_gateway: Arc<dyn ProjectUserGateway>,
    feature_gateway: Arc<dyn FeatureGateway>,
    organization_issue_tracker_gateway: Arc<dyn OrganizationIssueTrackerGateway>,
    issue_tracker_client: Arc<dyn IssueTrackerClient>,
}

use_case_error! {
    pub enum SynchronizeIssueError {
        UserNotAllowedToWriteInProject(UserNotAllowedToWriteInProjectError),
        FeatureNotFound(FeatureNotFoundError),
        IssueNotFound(IssueNotFoundError),
        IssueTrackerConfigurationNotFound(IssueTrackerConfigurationNotFoundError),
        IssueSynchronizationFailed(IssueSynchronizationFailedError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<OrganizationUserGatewayError> for SynchronizeIssueError {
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
impl From<ProjectGatewayError> for SynchronizeIssueError {
    fn from(error: ProjectGatewayError) -> Self {
        match error {
            ProjectGatewayError::ProjectAlreadyExists(_) => UnexpectedError.into(),
            ProjectGatewayError::Gateway(error) => error.into(),
            ProjectGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<ProjectUserGatewayError> for SynchronizeIssueError {
    fn from(error: ProjectUserGatewayError) -> Self {
        match error {
            ProjectUserGatewayError::UserAlreadyPartOfProject(_) => UnexpectedError.into(),
            ProjectUserGatewayError::Gateway(error) => error.into(),
            ProjectUserGatewayError::Unexpected(error) => error.into(),
        }
    }
}
impl From<FeatureGatewayError> for SynchronizeIssueError {
    fn from(error: FeatureGatewayError) -> Self {
        match error {
            FeatureGatewayError::FeatureAlreadyExists(_) => UnexpectedError.into(),
            FeatureGatewayError::Gateway(error) => error.into(),
            FeatureGatewayError::Unexpected(error) => error.into(),
        }
    }
}

impl From<OrganizationIssueTrackerGatewayError> for SynchronizeIssueError {
    fn from(error: OrganizationIssueTrackerGatewayError) -> Self {
        match error {
            OrganizationIssueTrackerGatewayError::Gateway(error) => error.into(),
            OrganizationIssueTrackerGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase(guards = [AuthenticatedUserGuard])]
impl SynchronizeIssue {
    async fn execute(&self, input: SynchronizeIssueInput) -> Result<(), SynchronizeIssueError> {
        let user = self.authenticated_user()?;
        let feature = self.retrieve_feature(input.feature_id).await?;
        let project = self.project_of_feature(&feature).await?;
        self.ensure_can_write(&project, &user).await?;
        let issue = feature.issue(input.issue_id)?;

        match self.tracker_of(&project, &issue).await? {
            Some(tracker) => Ok(self
                .issue_tracker_client
                .synchronize(&tracker, &issue, &feature)
                .await?),
            None => Ok(project.ensure_needs_no_issue_tracker()?),
        }
    }

    fn authenticated_user(&self) -> Result<User, SynchronizeIssueError> {
        let context = current_context::<RequestContext>().ok_or(UnexpectedError)?;

        Ok(context.user.clone().ok_or(UnexpectedError)?)
    }

    async fn retrieve_feature(&self, feature_id: Uuid) -> Result<Feature, SynchronizeIssueError> {
        self.feature_gateway
            .find_one_by_id(feature_id)
            .await?
            .ok_or_else(|| FeatureNotFoundError.into())
    }

    async fn project_of_feature(
        &self,
        feature: &Feature,
    ) -> Result<Project, SynchronizeIssueError> {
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
    ) -> Result<(), SynchronizeIssueError> {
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

    async fn tracker_of(
        &self,
        project: &Project,
        issue: &FeatureIssue,
    ) -> Result<Option<OrganizationIssueTracker>, SynchronizeIssueError> {
        Ok(self
            .organization_issue_tracker_gateway
            .find_one_for_issue_of(project, issue)
            .await?)
    }
}
