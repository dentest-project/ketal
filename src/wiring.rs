use crate::business::{
    entities::{
        domain_entity::domain_entity_gateway::DomainEntityGateway,
        domain_fixture::domain_fixture_gateway::DomainFixtureGateway,
        feature::feature_gateway::FeatureGateway,
        organization::organization_gateway::OrganizationGateway,
        organization_issue_tracker::{
            issue_tracker_client::IssueTrackerClient,
            organization_issue_tracker_gateway::OrganizationIssueTrackerGateway,
        },
        organization_user::organization_user_gateway::OrganizationUserGateway,
        path::path_gateway::PathGateway,
        project::project_gateway::ProjectGateway,
        project_user::project_user_gateway::ProjectUserGateway,
        step::step_gateway::StepGateway,
        tag::tag_gateway::TagGateway,
        user::user_gateway::UserGateway,
    },
    services::{
        FakeDataGenerator, PasswordDecoder, PasswordEncoder, PullTokenGenerator,
        ResetPasswordCodeGenerator, TokenGenerator,
    },
};
use std::sync::Arc;

#[cfg(test)]
pub(crate) use implementations::{
    ScenarioStorage, fake_issue_tracker_client, while_wiring_scenario,
};

pub(crate) fn domain_entity_gateway() -> Arc<dyn DomainEntityGateway> {
    implementations::domain_entity_gateway()
}

pub(crate) fn domain_fixture_gateway() -> Arc<dyn DomainFixtureGateway> {
    implementations::domain_fixture_gateway()
}

pub(crate) fn feature_gateway() -> Arc<dyn FeatureGateway> {
    implementations::feature_gateway()
}

pub(crate) fn organization_gateway() -> Arc<dyn OrganizationGateway> {
    implementations::organization_gateway()
}

pub(crate) fn organization_issue_tracker_gateway() -> Arc<dyn OrganizationIssueTrackerGateway> {
    implementations::organization_issue_tracker_gateway()
}

pub(crate) fn organization_user_gateway() -> Arc<dyn OrganizationUserGateway> {
    implementations::organization_user_gateway()
}

pub(crate) fn path_gateway() -> Arc<dyn PathGateway> {
    implementations::path_gateway()
}

pub(crate) fn project_gateway() -> Arc<dyn ProjectGateway> {
    implementations::project_gateway()
}

pub(crate) fn project_user_gateway() -> Arc<dyn ProjectUserGateway> {
    implementations::project_user_gateway()
}

pub(crate) fn step_gateway() -> Arc<dyn StepGateway> {
    implementations::step_gateway()
}

pub(crate) fn tag_gateway() -> Arc<dyn TagGateway> {
    implementations::tag_gateway()
}

pub(crate) fn user_gateway() -> Arc<dyn UserGateway> {
    implementations::user_gateway()
}

pub(crate) fn issue_tracker_client() -> Arc<dyn IssueTrackerClient> {
    implementations::issue_tracker_client()
}

pub(crate) fn password_decoder() -> Arc<dyn PasswordDecoder> {
    implementations::password_decoder()
}

pub(crate) fn password_encoder() -> Arc<dyn PasswordEncoder> {
    implementations::password_encoder()
}

pub(crate) fn fake_data_generator() -> Arc<dyn FakeDataGenerator> {
    implementations::fake_data_generator()
}

pub(crate) fn pull_token_generator() -> Arc<dyn PullTokenGenerator> {
    implementations::pull_token_generator()
}

pub(crate) fn reset_password_code_generator() -> Arc<dyn ResetPasswordCodeGenerator> {
    implementations::reset_password_code_generator()
}

pub(crate) fn token_generator() -> Arc<dyn TokenGenerator> {
    implementations::token_generator()
}

#[cfg(not(test))]
mod implementations {
    use crate::{
        business::entities::{
            domain_entity::domain_entity_gateway::SqlxDomainEntityGateway,
            domain_fixture::domain_fixture_gateway::SqlxDomainFixtureGateway,
            feature::feature_gateway::SqlxFeatureGateway,
            organization::organization_gateway::SqlxOrganizationGateway,
            organization_issue_tracker::{
                issue_tracker_client::JiraIssueTrackerClient,
                organization_issue_tracker_gateway::SqlxOrganizationIssueTrackerGateway,
            },
            organization_user::organization_user_gateway::SqlxOrganizationUserGateway,
            path::path_gateway::SqlxPathGateway,
            project::project_gateway::SqlxProjectGateway,
            project_user::project_user_gateway::SqlxProjectUserGateway,
            step::step_gateway::SqlxStepGateway,
            tag::tag_gateway::SqlxTagGateway,
            user::user_gateway::SqlxUserGateway,
        },
        infrastructure::services::{
            fake_data_generator::RandomFakeDataGenerator,
            password_decoder::{
                Argon2PasswordDecoder, BcryptPasswordDecoder, MultiplePasswordDecoder,
            },
            password_encoder::Argon2PasswordEncoder,
            pull_token_generator::UuidPullTokenGenerator,
            reset_password_code_generator::UuidResetPasswordCodeGenerator,
            token_generator::JwtTokenGenerator,
        },
    };
    use std::sync::Arc;

    pub(super) fn domain_entity_gateway() -> Arc<SqlxDomainEntityGateway> {
        Arc::new(SqlxDomainEntityGateway::new())
    }

    pub(super) fn domain_fixture_gateway() -> Arc<SqlxDomainFixtureGateway> {
        Arc::new(SqlxDomainFixtureGateway::new())
    }

    pub(super) fn feature_gateway() -> Arc<SqlxFeatureGateway> {
        Arc::new(SqlxFeatureGateway::new())
    }

    pub(super) fn organization_gateway() -> Arc<SqlxOrganizationGateway> {
        Arc::new(SqlxOrganizationGateway::new())
    }

    pub(super) fn organization_issue_tracker_gateway() -> Arc<SqlxOrganizationIssueTrackerGateway> {
        Arc::new(SqlxOrganizationIssueTrackerGateway::new())
    }

    pub(super) fn organization_user_gateway() -> Arc<SqlxOrganizationUserGateway> {
        Arc::new(SqlxOrganizationUserGateway::new())
    }

    pub(super) fn path_gateway() -> Arc<SqlxPathGateway> {
        Arc::new(SqlxPathGateway::new())
    }

    pub(super) fn project_gateway() -> Arc<SqlxProjectGateway> {
        Arc::new(SqlxProjectGateway::new())
    }

    pub(super) fn project_user_gateway() -> Arc<SqlxProjectUserGateway> {
        Arc::new(SqlxProjectUserGateway::new())
    }

    pub(super) fn step_gateway() -> Arc<SqlxStepGateway> {
        Arc::new(SqlxStepGateway::new())
    }

    pub(super) fn tag_gateway() -> Arc<SqlxTagGateway> {
        Arc::new(SqlxTagGateway::new())
    }

    pub(super) fn user_gateway() -> Arc<SqlxUserGateway> {
        Arc::new(SqlxUserGateway::new())
    }

    pub(super) fn issue_tracker_client() -> Arc<JiraIssueTrackerClient> {
        Arc::new(JiraIssueTrackerClient::new())
    }

    pub(super) fn password_decoder() -> Arc<MultiplePasswordDecoder> {
        Arc::new(MultiplePasswordDecoder::new(vec![
            Arc::new(Argon2PasswordDecoder::new()),
            Arc::new(BcryptPasswordDecoder::new()),
        ]))
    }

    pub(super) fn password_encoder() -> Arc<Argon2PasswordEncoder> {
        Arc::new(Argon2PasswordEncoder::new())
    }

    pub(super) fn fake_data_generator() -> Arc<RandomFakeDataGenerator> {
        Arc::new(RandomFakeDataGenerator::new())
    }

    pub(super) fn pull_token_generator() -> Arc<UuidPullTokenGenerator> {
        Arc::new(UuidPullTokenGenerator::new())
    }

    pub(super) fn reset_password_code_generator() -> Arc<UuidResetPasswordCodeGenerator> {
        Arc::new(UuidResetPasswordCodeGenerator::new())
    }

    pub(super) fn token_generator() -> Arc<JwtTokenGenerator> {
        Arc::new(JwtTokenGenerator::new())
    }
}

#[cfg(test)]
mod implementations {
    #[cfg(feature = "sqlx-acceptance")]
    use crate::business::entities::{
        domain_entity::domain_entity_gateway::SqlxDomainEntityGateway,
        domain_fixture::domain_fixture_gateway::SqlxDomainFixtureGateway,
        feature::feature_gateway::SqlxFeatureGateway,
        organization::organization_gateway::SqlxOrganizationGateway,
        organization_issue_tracker::organization_issue_tracker_gateway::SqlxOrganizationIssueTrackerGateway,
        organization_user::organization_user_gateway::SqlxOrganizationUserGateway,
        path::path_gateway::SqlxPathGateway, project::project_gateway::SqlxProjectGateway,
        project_user::project_user_gateway::SqlxProjectUserGateway,
        step::step_gateway::SqlxStepGateway, tag::tag_gateway::SqlxTagGateway,
        user::user_gateway::SqlxUserGateway,
    };
    use crate::business::{
        entities::{
            domain_entity::domain_entity_gateway::{
                DomainEntityGateway, InMemoryDomainEntityGateway,
            },
            domain_fixture::domain_fixture_gateway::{
                DomainFixtureGateway, InMemoryDomainFixtureGateway,
            },
            feature::feature_gateway::{FeatureGateway, InMemoryFeatureGateway},
            organization::organization_gateway::{
                InMemoryOrganizationGateway, OrganizationGateway,
            },
            organization_issue_tracker::{
                issue_tracker_client::FakeIssueTrackerClient,
                organization_issue_tracker_gateway::{
                    InMemoryOrganizationIssueTrackerGateway, OrganizationIssueTrackerGateway,
                },
            },
            organization_user::organization_user_gateway::{
                InMemoryOrganizationUserGateway, OrganizationUserGateway,
            },
            path::path_gateway::{InMemoryPathGateway, PathGateway},
            project::project_gateway::{InMemoryProjectGateway, ProjectGateway},
            project_user::project_user_gateway::{InMemoryProjectUserGateway, ProjectUserGateway},
            step::step_gateway::{InMemoryStepGateway, StepGateway},
            tag::tag_gateway::{InMemoryTagGateway, TagGateway},
            user::user_gateway::{InMemoryUserGateway, UserGateway},
        },
        in_memory_database::InMemoryDatabase,
        services::{
            fake_data_generator::PredictableFakeDataGenerator,
            password_decoder::FakePasswordDecoder, password_encoder::FakePasswordEncoder,
            pull_token_generator::FakePullTokenGenerator,
            reset_password_code_generator::FakeResetPasswordCodeGenerator,
            token_generator::FakeTokenGenerator,
        },
    };
    use std::{cell::RefCell, sync::Arc};

    #[derive(Clone)]
    pub(crate) enum ScenarioStorage {
        InMemory(Arc<InMemoryDatabase>),
        #[cfg(feature = "sqlx-acceptance")]
        Sqlx,
    }

    #[derive(Clone)]
    struct Scenario {
        storage: ScenarioStorage,
        pull_tokens: Arc<FakePullTokenGenerator>,
        issue_trackers: Arc<FakeIssueTrackerClient>,
        reset_password_codes: Arc<FakeResetPasswordCodeGenerator>,
    }

    impl Scenario {
        fn stored_in(storage: ScenarioStorage) -> Self {
            Self {
                storage,
                pull_tokens: Arc::default(),
                issue_trackers: Arc::default(),
                reset_password_codes: Arc::default(),
            }
        }
    }

    thread_local! {
        static CURRENT_SCENARIO: RefCell<Scenario> = RefCell::new(Scenario::stored_in(
            ScenarioStorage::InMemory(Arc::default()),
        ));
    }

    pub(crate) fn while_wiring_scenario<T>(
        storage: ScenarioStorage,
        operation: impl FnOnce() -> T,
    ) -> T {
        let previous =
            CURRENT_SCENARIO.with(|current| current.replace(Scenario::stored_in(storage)));
        let result = operation();
        CURRENT_SCENARIO.with(|current| current.replace(previous));

        result
    }

    fn current_scenario() -> Scenario {
        CURRENT_SCENARIO.with(|current| current.borrow().clone())
    }

    macro_rules! gateway {
        ($name:ident, $trait:ident, $in_memory:ident, $sqlx:ident) => {
            pub(super) fn $name() -> Arc<dyn $trait> {
                match current_scenario().storage {
                    ScenarioStorage::InMemory(database) => Arc::new($in_memory::new(database)),
                    #[cfg(feature = "sqlx-acceptance")]
                    ScenarioStorage::Sqlx => Arc::new($sqlx::new()),
                }
            }
        };
    }

    gateway!(
        domain_entity_gateway,
        DomainEntityGateway,
        InMemoryDomainEntityGateway,
        SqlxDomainEntityGateway
    );
    gateway!(
        domain_fixture_gateway,
        DomainFixtureGateway,
        InMemoryDomainFixtureGateway,
        SqlxDomainFixtureGateway
    );
    gateway!(
        feature_gateway,
        FeatureGateway,
        InMemoryFeatureGateway,
        SqlxFeatureGateway
    );
    gateway!(
        organization_gateway,
        OrganizationGateway,
        InMemoryOrganizationGateway,
        SqlxOrganizationGateway
    );
    gateway!(
        organization_issue_tracker_gateway,
        OrganizationIssueTrackerGateway,
        InMemoryOrganizationIssueTrackerGateway,
        SqlxOrganizationIssueTrackerGateway
    );
    gateway!(
        organization_user_gateway,
        OrganizationUserGateway,
        InMemoryOrganizationUserGateway,
        SqlxOrganizationUserGateway
    );
    gateway!(
        path_gateway,
        PathGateway,
        InMemoryPathGateway,
        SqlxPathGateway
    );
    gateway!(
        project_gateway,
        ProjectGateway,
        InMemoryProjectGateway,
        SqlxProjectGateway
    );
    gateway!(
        project_user_gateway,
        ProjectUserGateway,
        InMemoryProjectUserGateway,
        SqlxProjectUserGateway
    );
    gateway!(
        step_gateway,
        StepGateway,
        InMemoryStepGateway,
        SqlxStepGateway
    );
    gateway!(tag_gateway, TagGateway, InMemoryTagGateway, SqlxTagGateway);
    gateway!(
        user_gateway,
        UserGateway,
        InMemoryUserGateway,
        SqlxUserGateway
    );

    pub(super) fn issue_tracker_client() -> Arc<FakeIssueTrackerClient> {
        current_scenario().issue_trackers
    }

    pub(crate) fn fake_issue_tracker_client() -> Arc<FakeIssueTrackerClient> {
        current_scenario().issue_trackers
    }

    pub(super) fn password_decoder() -> Arc<FakePasswordDecoder> {
        Arc::new(FakePasswordDecoder)
    }

    pub(super) fn password_encoder() -> Arc<FakePasswordEncoder> {
        Arc::new(FakePasswordEncoder)
    }

    pub(super) fn fake_data_generator() -> Arc<PredictableFakeDataGenerator> {
        Arc::new(PredictableFakeDataGenerator)
    }

    pub(super) fn pull_token_generator() -> Arc<FakePullTokenGenerator> {
        current_scenario().pull_tokens
    }

    pub(super) fn reset_password_code_generator() -> Arc<FakeResetPasswordCodeGenerator> {
        current_scenario().reset_password_codes
    }

    pub(super) fn token_generator() -> Arc<FakeTokenGenerator> {
        Arc::new(FakeTokenGenerator)
    }
}
