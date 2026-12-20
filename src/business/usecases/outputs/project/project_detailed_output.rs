use crate::business::{
    entities::{project::ProjectVisibility, project_user::ProjectPermission},
    usecases::outputs::{organization::OrganizationListItemOutput, path::PathListItemOutput},
};
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ProjectDetailedOutput {
    pub id: String,
    pub title: String,
    pub slug: String,
    pub description: String,
    pub visibility: ProjectVisibility,
    pub root_folder: Option<PathListItemOutput>,
    pub organization: Option<OrganizationListItemOutput>,
    pub permissions: Vec<ProjectPermission>,
    pub archived: bool,
    pub member: bool,
}
