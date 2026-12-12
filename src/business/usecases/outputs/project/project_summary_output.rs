use crate::business::usecases::outputs::organization::OrganizationListItemOutput;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ProjectSummaryOutput {
    pub id: String,
    pub title: String,
    pub slug: String,
    pub organization: Option<OrganizationListItemOutput>,
    pub archived: bool,
}
