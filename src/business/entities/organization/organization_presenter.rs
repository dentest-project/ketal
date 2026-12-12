use super::Organization;
use crate::business::{
    entities::{
        organization_issue_tracker::OrganizationIssueTracker,
        organization_user::{OrganizationUser, organization_user_presenter},
    },
    usecases::outputs::{
        organization::{
            OrganizationDetailedOutput, OrganizationListItemOutput, OrganizationListOutput,
            OrganizationOverviewOutput,
        },
        organization_issue_tracker::OrganizationIssueTrackerSummaryOutput,
    },
};

impl From<&Organization> for OrganizationDetailedOutput {
    fn from(organization: &Organization) -> Self {
        Self {
            id: organization.id.to_string(),
            name: organization.name.clone(),
            slug: organization.slug.clone(),
        }
    }
}

impl From<&Organization> for OrganizationListItemOutput {
    fn from(organization: &Organization) -> Self {
        Self {
            id: organization.id.to_string(),
            name: organization.name.clone(),
            slug: organization.slug.clone(),
        }
    }
}

impl From<&[Organization]> for OrganizationListOutput {
    fn from(organizations: &[Organization]) -> Self {
        Self(
            organizations
                .iter()
                .map(OrganizationListItemOutput::from)
                .collect(),
        )
    }
}

pub struct OrganizationSeenBy<'a> {
    pub organization: &'a Organization,
    pub membership: Option<&'a OrganizationUser>,
    pub issue_trackers: &'a [OrganizationIssueTracker],
}

impl From<OrganizationSeenBy<'_>> for OrganizationOverviewOutput {
    fn from(seen: OrganizationSeenBy<'_>) -> Self {
        Self {
            id: seen.organization.id.to_string(),
            name: seen.organization.name.clone(),
            slug: seen.organization.slug.clone(),
            permissions: organization_user_presenter::permissions_of(seen.membership),
            issue_trackers: seen
                .issue_trackers
                .iter()
                .map(OrganizationIssueTrackerSummaryOutput::from)
                .collect(),
            archived: seen.organization.is_archived(),
        }
    }
}
