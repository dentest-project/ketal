use jsonrpc_usecase::UseCaseInput;
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, UseCaseInput, PartialEq, Eq)]
pub struct MoveFolderInput {
    pub folder_id: Uuid,
    pub parent_folder_id: Uuid,
}
