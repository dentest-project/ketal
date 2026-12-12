mod domain_entity_already_exists_error;
mod domain_entity_not_found_error;
mod domain_fixture_already_exists_error;
mod domain_fixture_not_found_error;
mod domain_fixture_used_by_another_fixture_error;
mod domain_violation;
mod feature_already_exists_error;
mod feature_not_found_error;
mod folder_already_exists_error;
mod folder_cannot_be_moved_into_itself_error;
mod folder_cannot_be_moved_to_another_project_error;
mod folder_not_found_error;
mod gateway_error;
mod incompatible_domain_schema_error;
mod invalid_credentials_error;
mod invalid_domain_entity_error;
mod invalid_domain_fixture_error;
mod issue_tracker_configuration_not_found_error;
mod organization_already_exists_error;
mod organization_archived_error;
mod organization_needs_an_administrator_error;
mod organization_not_archived_error;
mod organization_not_found_error;
mod password_decoder_error;
mod password_encoder_error;
mod project_already_exists_error;
mod project_archived_error;
mod project_needs_an_administrator_error;
mod project_not_archived_error;
mod project_not_found_error;
mod reset_password_request_too_early_error;
mod root_folder_cannot_be_changed_error;
mod step_not_found_error;
mod step_part_used_in_scenarios_error;
mod tag_not_found_error;
mod token_generator_error;
mod unexpected_error;
mod user_already_exists_error;
mod user_already_part_of_organization_error;
mod user_already_part_of_project_error;
mod user_not_allowed_to_administrate_organization_error;
mod user_not_allowed_to_administrate_project_error;
mod user_not_allowed_to_create_project_in_organization_error;
mod user_not_allowed_to_pull_project_error;
mod user_not_allowed_to_read_project_error;
mod user_not_allowed_to_write_in_project_error;
mod user_not_found_error;
mod user_not_part_of_organization_error;
mod user_not_part_of_project_error;

pub(crate) use domain_entity_already_exists_error::DomainEntityAlreadyExistsError;
pub(crate) use domain_entity_not_found_error::DomainEntityNotFoundError;
pub(crate) use domain_fixture_already_exists_error::DomainFixtureAlreadyExistsError;
pub(crate) use domain_fixture_not_found_error::DomainFixtureNotFoundError;
pub(crate) use domain_fixture_used_by_another_fixture_error::DomainFixtureUsedByAnotherFixtureError;
pub(crate) use domain_violation::DomainViolation;
pub(crate) use feature_already_exists_error::FeatureAlreadyExistsError;
pub(crate) use feature_not_found_error::FeatureNotFoundError;
pub(crate) use folder_already_exists_error::FolderAlreadyExistsError;
pub(crate) use folder_cannot_be_moved_into_itself_error::FolderCannotBeMovedIntoItselfError;
pub(crate) use folder_cannot_be_moved_to_another_project_error::FolderCannotBeMovedToAnotherProjectError;
pub(crate) use folder_not_found_error::FolderNotFoundError;
pub(crate) use gateway_error::GatewayError;
pub(crate) use incompatible_domain_schema_error::IncompatibleDomainSchemaError;
pub(crate) use invalid_credentials_error::InvalidCredentialsError;
pub(crate) use invalid_domain_entity_error::InvalidDomainEntityError;
pub(crate) use invalid_domain_fixture_error::InvalidDomainFixtureError;
pub(crate) use issue_tracker_configuration_not_found_error::IssueTrackerConfigurationNotFoundError;
pub(crate) use organization_already_exists_error::OrganizationAlreadyExistsError;
pub(crate) use organization_archived_error::OrganizationArchivedError;
pub(crate) use organization_needs_an_administrator_error::OrganizationNeedsAnAdministratorError;
pub(crate) use organization_not_archived_error::OrganizationNotArchivedError;
pub(crate) use organization_not_found_error::OrganizationNotFoundError;
pub(crate) use password_decoder_error::PasswordDecoderError;
pub(crate) use password_encoder_error::PasswordEncoderError;
pub(crate) use project_already_exists_error::ProjectAlreadyExistsError;
pub(crate) use project_archived_error::ProjectArchivedError;
pub(crate) use project_needs_an_administrator_error::ProjectNeedsAnAdministratorError;
pub(crate) use project_not_archived_error::ProjectNotArchivedError;
pub(crate) use project_not_found_error::ProjectNotFoundError;
pub(crate) use reset_password_request_too_early_error::ResetPasswordRequestTooEarlyError;
pub(crate) use root_folder_cannot_be_changed_error::RootFolderCannotBeChangedError;
pub(crate) use step_not_found_error::StepNotFoundError;
pub(crate) use step_part_used_in_scenarios_error::StepPartUsedInScenariosError;
pub(crate) use tag_not_found_error::TagNotFoundError;
pub(crate) use token_generator_error::TokenGeneratorError;
pub(crate) use unexpected_error::UnexpectedError;
pub(crate) use user_already_exists_error::UserAlreadyExistsError;
pub(crate) use user_already_part_of_organization_error::UserAlreadyPartOfOrganizationError;
pub(crate) use user_already_part_of_project_error::UserAlreadyPartOfProjectError;
pub(crate) use user_not_allowed_to_administrate_organization_error::UserNotAllowedToAdministrateOrganizationError;
pub(crate) use user_not_allowed_to_administrate_project_error::UserNotAllowedToAdministrateProjectError;
pub(crate) use user_not_allowed_to_create_project_in_organization_error::UserNotAllowedToCreateProjectInOrganizationError;
pub(crate) use user_not_allowed_to_pull_project_error::UserNotAllowedToPullProjectError;
pub(crate) use user_not_allowed_to_read_project_error::UserNotAllowedToReadProjectError;
pub(crate) use user_not_allowed_to_write_in_project_error::UserNotAllowedToWriteInProjectError;
pub(crate) use user_not_found_error::UserNotFoundError;
pub(crate) use user_not_part_of_organization_error::UserNotPartOfOrganizationError;
pub(crate) use user_not_part_of_project_error::UserNotPartOfProjectError;

macro_rules! use_case_error {
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident {
            $(
                $variant:ident($inner:ty)
            ),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, thiserror::Error, serde::Serialize)]
        #[serde(untagged)]
        $vis enum $name {
            $(
                #[error(transparent)]
                $variant(#[from] $inner),
            )+
        }

        impl jsonrpc_usecase::Error for $name {
            fn code(&self) -> i64 {
                match self {
                    $(Self::$variant(error) => <$inner as jsonrpc_usecase::Error>::code(error),)+
                }
            }

            fn message(&self) -> std::borrow::Cow<'static, str> {
                match self {
                    $(Self::$variant(error) => <$inner as jsonrpc_usecase::Error>::message(error),)+
                }
            }

            fn data(&self) -> serde_json::Value {
                match self {
                    $(Self::$variant(error) => <$inner as jsonrpc_usecase::Error>::data(error),)+
                }
            }
        }
    };
}

pub(crate) use use_case_error;
