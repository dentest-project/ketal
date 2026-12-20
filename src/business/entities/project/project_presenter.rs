use super::Project;
use crate::business::{
    entities::{
        organization_user::OrganizationUser,
        project_user::{ProjectPermission, ProjectUser, project_user_presenter},
    },
    usecases::outputs::{
        organization::OrganizationListItemOutput,
        path::PathListItemOutput,
        project::{
            ProjectDetailedOutput, ProjectListItemOutput, ProjectListOutput, ProjectSummaryOutput,
        },
    },
};

impl From<&Project> for ProjectListItemOutput {
    fn from(project: &Project) -> Self {
        Self {
            id: project.id.to_string(),
            title: project.title.clone(),
            slug: project.slug.clone(),
            visibility: project.visibility,
            root_folder: project.root_path.as_ref().map(PathListItemOutput::from),
            organization: project
                .organization
                .as_ref()
                .map(OrganizationListItemOutput::from),
            archived: project.is_archived(),
        }
    }
}

impl From<&[Project]> for ProjectListOutput {
    fn from(projects: &[Project]) -> Self {
        Self(projects.iter().map(ProjectListItemOutput::from).collect())
    }
}

impl From<&Project> for ProjectSummaryOutput {
    fn from(project: &Project) -> Self {
        Self {
            id: project.id.to_string(),
            title: project.title.clone(),
            slug: project.slug.clone(),
            organization: project
                .organization
                .as_ref()
                .map(OrganizationListItemOutput::from),
            archived: project.is_archived(),
        }
    }
}

pub struct ProjectSeenBy<'a> {
    pub project: &'a Project,
    pub membership: Option<&'a ProjectUser>,
    pub organization_membership: Option<&'a OrganizationUser>,
}

impl From<ProjectSeenBy<'_>> for ProjectDetailedOutput {
    fn from(seen: ProjectSeenBy<'_>) -> Self {
        let mut permissions: Vec<ProjectPermission> =
            project_user_presenter::permissions_of(seen.membership);
        if seen
            .project
            .is_administrated_through(seen.organization_membership)
            && !permissions.contains(&ProjectPermission::Admin)
        {
            permissions.insert(0, ProjectPermission::Admin);
        }

        Self {
            id: seen.project.id.to_string(),
            title: seen.project.title.clone(),
            slug: seen.project.slug.clone(),
            description: seen.project.description.clone(),
            visibility: seen.project.visibility,
            root_folder: seen
                .project
                .root_path
                .as_ref()
                .map(PathListItemOutput::from),
            organization: seen
                .project
                .organization
                .as_ref()
                .map(OrganizationListItemOutput::from),
            permissions,
            archived: seen.project.is_archived(),
            member: seen.membership.is_some(),
        }
    }
}
