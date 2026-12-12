use super::OrganizationUser;
use crate::business::usecases::outputs::organization_user::{
    OrganizationMemberListOutput, OrganizationMemberOutput, OrganizationUserDetailedOutput,
};

impl From<&OrganizationUser> for OrganizationUserDetailedOutput {
    fn from(organization_user: &OrganizationUser) -> Self {
        Self {
            organization: (&organization_user.organization).into(),
            user: (&organization_user.user).into(),
            permissions: organization_user.permissions.clone(),
        }
    }
}

impl From<&OrganizationUser> for OrganizationMemberOutput {
    fn from(organization_user: &OrganizationUser) -> Self {
        Self {
            user: (&organization_user.user).into(),
            permissions: organization_user.effective_permissions(),
        }
    }
}

impl From<&[OrganizationUser]> for OrganizationMemberListOutput {
    fn from(organization_users: &[OrganizationUser]) -> Self {
        Self(
            organization_users
                .iter()
                .map(OrganizationMemberOutput::from)
                .collect(),
        )
    }
}

pub(crate) fn permissions_of(
    organization_user: Option<&OrganizationUser>,
) -> Vec<super::OrganizationPermission> {
    organization_user
        .map(OrganizationUser::effective_permissions)
        .unwrap_or_default()
}
