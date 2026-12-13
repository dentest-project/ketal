mod default_pull_folders;
mod pull_folders_input;

use crate::business::{
    entities::{
        path::{
            Path,
            path_gateway::{PathGateway, PathGatewayError},
        },
        project_user::{
            ProjectUser,
            project_user_gateway::{ProjectUserGateway, ProjectUserGatewayError},
        },
    },
    error::{
        GatewayError, InvalidPullTokenError, UnexpectedError, UserNotAllowedToPullProjectError,
        use_case_error,
    },
    usecases::outputs::path::PulledFolderOutput,
};
use jsonrpc_usecase::UseCase;
use macros::Transactional;
use std::sync::Arc;

pub use pull_folders_input::PullFoldersInput;

pub struct PullFolders {
    project_user_gateway: Arc<dyn ProjectUserGateway>,
    path_gateway: Arc<dyn PathGateway>,
}

use_case_error! {
    pub enum PullFoldersError {
        InvalidPullToken(InvalidPullTokenError),
        UserNotAllowedToPullProject(UserNotAllowedToPullProjectError),
        Gateway(GatewayError),
        Unexpected(UnexpectedError),
    }
}

impl From<ProjectUserGatewayError> for PullFoldersError {
    fn from(error: ProjectUserGatewayError) -> Self {
        match error {
            ProjectUserGatewayError::UserAlreadyPartOfProject(_) => UnexpectedError.into(),
            ProjectUserGatewayError::Gateway(error) => error.into(),
            ProjectUserGatewayError::Unexpected(error) => error.into(),
        }
    }
}

impl From<PathGatewayError> for PullFoldersError {
    fn from(error: PathGatewayError) -> Self {
        match error {
            PathGatewayError::FolderAlreadyExists(_) => UnexpectedError.into(),
            PathGatewayError::Gateway(error) => error.into(),
            PathGatewayError::Unexpected(error) => error.into(),
        }
    }
}

#[Transactional]
#[UseCase]
impl PullFolders {
    async fn execute(
        &self,
        input: PullFoldersInput,
    ) -> Result<Vec<PulledFolderOutput>, PullFoldersError> {
        let member = self.member_holding(&input.pull_token).await?;
        member.ensure_can_pull()?;
        let folders = self.path_gateway.find_all_of_project_of(&member).await?;

        Ok(Path::pullable_among(&folders)
            .into_iter()
            .map(PulledFolderOutput::from)
            .collect())
    }

    async fn member_holding(&self, pull_token: &str) -> Result<ProjectUser, PullFoldersError> {
        self.project_user_gateway
            .find_one_by_pull_token(pull_token)
            .await?
            .ok_or_else(|| InvalidPullTokenError.into())
    }
}
