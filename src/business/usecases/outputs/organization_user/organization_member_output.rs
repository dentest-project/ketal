use crate::business::{
    entities::organization_user::OrganizationPermission,
    usecases::outputs::user::UserListItemOutput,
};
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct OrganizationMemberOutput {
    pub user: UserListItemOutput,
    pub permissions: Vec<OrganizationPermission>,
}
