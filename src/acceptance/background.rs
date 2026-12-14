use super::{
    domain_model::{DomainModel, snake_cased},
    names::Names,
    sentence::{parts_of, template_of},
    world::remember_names,
};
use crate::{
    business::{
        EntityBuilder, OwnedEntityBuilder, RelationshipBuilder,
        entities::{
            access_token::{
                AccessTokenBuilder, AccessTokenLifetime, access_token_gateway::AccessTokenGateway,
            },
            assistant::{Assistant, AssistantBuilder, assistant_gateway::AssistantGateway},
            assistant_authorization_code::{
                AssistantAuthorizationCodeBuilder,
                assistant_authorization_code_gateway::AssistantAuthorizationCodeGateway,
            },
            assistant_authorization_request::{
                AssistantAuthorizationRequestBuilder,
                assistant_authorization_request_gateway::AssistantAuthorizationRequestGateway,
            },
            assistant_connection::{
                AssistantConnectionBuilder,
                assistant_connection_gateway::AssistantConnectionGateway,
            },
            assistant_scope::AssistantScope,
            domain_entity::{
                DomainEntity, DomainEntityBuilder, domain_entity_gateway::DomainEntityGateway,
            },
            domain_fixture::{DomainFixtureBuilder, domain_fixture_gateway::DomainFixtureGateway},
            feature::{Feature, FeatureBuilder, FeatureEvent, feature_gateway::FeatureGateway},
            organization::{
                Organization, OrganizationBuilder, organization_gateway::OrganizationGateway,
            },
            organization_issue_tracker::{
                IssueTracker, OrganizationIssueTrackerBuilder,
                organization_issue_tracker_gateway::OrganizationIssueTrackerGateway,
            },
            organization_user::{
                OrganizationUserBuilder, organization_user_gateway::OrganizationUserGateway,
            },
            path::{Path, PathBuilder, path_gateway::PathGateway},
            project::{
                Project, ProjectBuilder, ProjectVisibility, project_gateway::ProjectGateway,
            },
            project_user::{ProjectUserBuilder, project_user_gateway::ProjectUserGateway},
            step::{Step, StepBuilder, StepPartBuilder, step_gateway::StepGateway},
            tag::{TagBuilder, tag_gateway::TagGateway},
            user::{User, UserBuilder, user_gateway::UserGateway},
        },
        error::{GatewayError, UnexpectedError},
        services::{
            assistant_metadata_documents::FakeAssistantMetadataDocuments,
            password_encoder::FakePasswordEncoder,
        },
        usecases::{
            inputs::{
                AssociationValueInput, DomainAssociationInput, DomainPropertyInput,
                PropertyValueInput,
            },
            outputs::feature::FeatureDetailedOutput,
        },
    },
    infrastructure::transaction::run_in_transaction,
    wiring,
};
use serde::de::DeserializeOwned;
use std::{fmt::Debug, future::Future, sync::Arc};
use uuid::Uuid;

#[derive(Clone)]
pub(crate) struct Gateways {
    pub(crate) users: Arc<dyn UserGateway>,
    organizations: Arc<dyn OrganizationGateway>,
    organization_users: Arc<dyn OrganizationUserGateway>,
    issue_trackers: Arc<dyn OrganizationIssueTrackerGateway>,
    projects: Arc<dyn ProjectGateway>,
    project_users: Arc<dyn ProjectUserGateway>,
    folders: Arc<dyn PathGateway>,
    features: Arc<dyn FeatureGateway>,
    tags: Arc<dyn TagGateway>,
    steps: Arc<dyn StepGateway>,
    domain_entities: Arc<dyn DomainEntityGateway>,
    domain_fixtures: Arc<dyn DomainFixtureGateway>,
    access_tokens: Arc<dyn AccessTokenGateway>,
    assistants: Arc<dyn AssistantGateway>,
    assistant_authorization_requests: Arc<dyn AssistantAuthorizationRequestGateway>,
    assistant_authorization_codes: Arc<dyn AssistantAuthorizationCodeGateway>,
    assistant_connections: Arc<dyn AssistantConnectionGateway>,
    assistant_metadata_documents: Arc<FakeAssistantMetadataDocuments>,
}

impl Gateways {
    pub(crate) fn wired() -> Self {
        Self {
            users: wiring::user_gateway(),
            organizations: wiring::organization_gateway(),
            organization_users: wiring::organization_user_gateway(),
            issue_trackers: wiring::organization_issue_tracker_gateway(),
            projects: wiring::project_gateway(),
            project_users: wiring::project_user_gateway(),
            folders: wiring::path_gateway(),
            features: wiring::feature_gateway(),
            tags: wiring::tag_gateway(),
            steps: wiring::step_gateway(),
            domain_entities: wiring::domain_entity_gateway(),
            domain_fixtures: wiring::domain_fixture_gateway(),
            access_tokens: wiring::access_token_gateway(),
            assistants: wiring::assistant_gateway(),
            assistant_authorization_requests: wiring::assistant_authorization_request_gateway(),
            assistant_authorization_codes: wiring::assistant_authorization_code_gateway(),
            assistant_connections: wiring::assistant_connection_gateway(),
            assistant_metadata_documents: wiring::fake_assistant_metadata_documents(),
        }
    }
}

pub(crate) struct Background<'a> {
    gateways: &'a Gateways,
    names: &'a mut Names,
}

impl<'a> Background<'a> {
    pub(crate) fn new(gateways: &'a Gateways, names: &'a mut Names) -> Self {
        Self { gateways, names }
    }

    pub(crate) async fn register(
        &mut self,
        username: &str,
        email: Option<&str>,
        password: Option<&str>,
    ) -> Result<(), String> {
        let email = email
            .map(str::to_owned)
            .unwrap_or_else(|| format!("{}@example.com", username.to_lowercase()));
        let password = FakePasswordEncoder::encoded(password.unwrap_or("secret"));
        let user = UserBuilder::init()
            .with_username(username.to_owned())
            .with_email(email)
            .with_password(password)
            .build();
        stored(self.gateways.users.save(&user)).await?;
        self.names.remember(username, user.id());

        Ok(())
    }

    pub(crate) async fn request_password_reset(
        &mut self,
        username: &str,
        code: &str,
        minutes_ago: u64,
    ) -> Result<(), String> {
        let mut user = self.user(username).await?;
        user.requested_password_reset_minutes_ago(code.to_owned(), minutes_ago);

        stored(self.gateways.users.save(&user)).await
    }

    pub(crate) async fn create_organization(
        &mut self,
        creator: &str,
        name: &str,
    ) -> Result<(), String> {
        let creator = self.user(creator).await?;
        let organization = OrganizationBuilder::init()
            .with_name(name.to_owned())
            .build();
        stored(self.gateways.organizations.save(&organization)).await?;
        self.names.remember(name, organization.id());

        let mut membership = OrganizationUserBuilder::between(&organization, &creator).build();
        membership.make_admin();
        stored(self.gateways.organization_users.save(&membership)).await
    }

    pub(crate) async fn join_organization(
        &mut self,
        username: &str,
        organization: &str,
        permissions: &str,
    ) -> Result<(), String> {
        let user = self.user(username).await?;
        let organization = self.organization(organization).await?;
        let mut membership = OrganizationUserBuilder::between(&organization, &user).build();
        membership
            .change_permissions(choices(permissions)?, &[])
            .map_err(failed)?;

        stored(self.gateways.organization_users.save(&membership)).await
    }

    pub(crate) async fn connect_issue_tracker(
        &mut self,
        organization: &str,
        issue_tracker: &str,
        api_url: &str,
        user_identifier: &str,
        access_token: &str,
    ) -> Result<(), String> {
        let organization = self.organization(organization).await?;
        let issue_tracker: IssueTracker = choice(issue_tracker)?;
        let configuration = OrganizationIssueTrackerBuilder::between(&organization, &issue_tracker)
            .reachable_at(api_url.to_owned())
            .authenticated_as(user_identifier.to_owned(), access_token.to_owned())
            .build();

        stored(self.gateways.issue_trackers.save(&configuration)).await
    }

    pub(crate) async fn create_project(
        &mut self,
        creator: &str,
        visibility: &str,
        title: &str,
        organization: Option<&str>,
    ) -> Result<(), String> {
        let creator = self.user(creator).await?;
        let builder = ProjectBuilder::init()
            .with_title(title.to_owned())
            .with_visibility(choice::<ProjectVisibility>(visibility)?);
        let project = match organization {
            Some(organization) => builder.within(&self.organization(organization).await?),
            None => builder,
        }
        .build();
        stored(self.gateways.projects.save(&project)).await?;
        self.names.remember(title, project.id());
        if let Some(root_folder) = project.root_folder() {
            self.names
                .remember(&format!("root of {title}"), root_folder.id());
        }

        let mut membership = ProjectUserBuilder::between(&project, &creator).build();
        membership.make_admin();
        stored(self.gateways.project_users.save(&membership)).await
    }

    pub(crate) async fn join_project(
        &mut self,
        username: &str,
        project: &str,
        permissions: &str,
    ) -> Result<(), String> {
        let user = self.user(username).await?;
        let project = self.project(project).await?;
        let mut membership = ProjectUserBuilder::between(&project, &user).build();
        membership
            .change_permissions(choices(permissions)?, &[], &[])
            .map_err(failed)?;

        stored(self.gateways.project_users.save(&membership)).await
    }

    pub(crate) async fn create_folder(&mut self, parent: &str, name: &str) -> Result<(), String> {
        let parent = self.folder(parent).await?;
        let folder = PathBuilder::init()
            .with_name(name.to_owned())
            .inside(&parent)
            .build();
        stored(self.gateways.folders.save(&folder)).await?;
        self.names.remember(name, folder.id());

        Ok(())
    }

    pub(crate) async fn create_feature(&mut self, folder: &str, title: &str) -> Result<(), String> {
        let folder = self.folder(folder).await?;
        let author = self.member_of_project_of(&folder).await?;
        let feature = FeatureBuilder::within(&folder)
            .with_title(title.to_owned())
            .build();
        stored(self.gateways.features.save(&feature)).await?;
        stored(self.gateways.features.record(&feature.creation_by(&author))).await?;
        self.names.remember(title, feature.id());

        Ok(())
    }

    pub(crate) async fn change_feature_status(
        &mut self,
        title: &str,
        status: &str,
    ) -> Result<(), String> {
        match status {
            "ready to dev" => {
                self.record_on_feature(title, |feature, author| {
                    feature.mark_ready_to_dev(author).map_err(failed)
                })
                .await
            }
            "live" => {
                self.record_on_feature(title, |feature, author| {
                    feature.mark_ready_to_dev(author).map_err(failed)
                })
                .await?;
                self.record_on_feature(title, |feature, author| {
                    feature.mark_live(author).map_err(failed)
                })
                .await
            }
            _ => Err(format!("{status} is not a feature status")),
        }
    }

    pub(crate) async fn add_scenario(&mut self, feature: &str, title: &str) -> Result<(), String> {
        self.record_on_feature(feature, |feature, author| {
            Ok(feature.add_scenario(title.to_owned(), author))
        })
        .await
    }

    pub(crate) async fn use_step(
        &mut self,
        feature: &str,
        scenario: &str,
        sentence: &str,
    ) -> Result<(), String> {
        let scenario_id = self.names.identifier_of(scenario)?;
        let step = self.step(sentence).await?;
        self.record_on_feature(feature, |feature, author| {
            let scenario = feature.scenario(scenario_id).map_err(failed)?;
            Ok(feature.add_step_to_scenario(
                &scenario,
                &step,
                author,
                wiring::fake_data_generator().as_ref(),
            ))
        })
        .await
    }

    pub(crate) async fn use_fixture(&mut self, feature: &str, fixture: &str) -> Result<(), String> {
        let fixture = stored(
            self.gateways
                .domain_fixtures
                .find_one_by_id(self.names.identifier_of(fixture)?),
        )
        .await?
        .ok_or_else(|| format!("The fixture {fixture} does not exist"))?;
        self.record_on_feature(feature, |feature, author| {
            feature.use_fixture(&fixture, author).map_err(failed)
        })
        .await
    }

    pub(crate) async fn turn_into_background(
        &mut self,
        feature: &str,
        scenario: &str,
    ) -> Result<(), String> {
        let scenario_id = self.names.identifier_of(scenario)?;
        self.record_on_feature(feature, |feature, author| {
            let scenario = feature.scenario(scenario_id).map_err(failed)?;
            feature
                .turn_scenario_into_background(&scenario, author)
                .map_err(failed)
        })
        .await
    }

    async fn record_on_feature(
        &mut self,
        title: &str,
        event_of: impl FnOnce(&Feature, &User) -> Result<FeatureEvent, String>,
    ) -> Result<(), String> {
        let feature = self.feature(title).await?;
        let project = stored(self.gateways.projects.find_one_by_feature(&feature))
            .await?
            .ok_or("The feature belongs to no project")?;
        let author = self.member_of(&project).await?;
        stored(self.gateways.features.record(&event_of(&feature, &author)?)).await?;
        let feature = self.feature(title).await?;
        stored(self.gateways.features.save(&feature)).await?;
        let output = serde_json::to_value(FeatureDetailedOutput::from(&feature))
            .map_err(|error| error.to_string())?;
        remember_names(self.names, &output);

        Ok(())
    }

    async fn feature(&self, title: &str) -> Result<Feature, String> {
        stored(
            self.gateways
                .features
                .find_one_by_id(self.names.identifier_of(title)?),
        )
        .await?
        .ok_or_else(|| format!("The feature {title} does not exist"))
    }

    pub(crate) async fn create_tag(
        &mut self,
        project: &str,
        name: &str,
        color: &str,
    ) -> Result<(), String> {
        let project = self.project(project).await?;
        let tag = TagBuilder::within(&project)
            .with_name(name.to_owned())
            .with_color(color.to_owned())
            .build();
        stored(self.gateways.tags.save(&tag)).await?;
        self.names.remember(name, tag.id());

        Ok(())
    }

    pub(crate) async fn create_step(
        &mut self,
        project: &str,
        kind: &str,
        sentence: &str,
        extra_parameter: &str,
        template: Option<&str>,
    ) -> Result<(), String> {
        let project = self.project(project).await?;
        let template = template
            .map(|template| template_of(template, self.names))
            .transpose()?
            .map(serde_json::from_value)
            .transpose()
            .map_err(|error| format!("The table template is unreadable: {error}"))?;
        let parts = parts_of(sentence)?
            .into_iter()
            .map(|part| {
                let fixture_element = part
                    .fixture_element_in(self.names)?
                    .map(serde_json::from_value)
                    .transpose()
                    .map_err(|error| format!("The fixture element is unreadable: {error}"))?;
                Ok(StepPartBuilder::init()
                    .of_type(choice(part.kind)?)
                    .with_content(part.content)
                    .with_strategy(part.strategy.map(choice).transpose()?)
                    .with_choices(part.choices)
                    .with_fake_data_type(part.fake_data_type.as_deref().map(choice).transpose()?)
                    .with_fixture_element(fixture_element)
                    .build())
            })
            .collect::<Result<Vec<_>, String>>()?;
        let step = StepBuilder::within(&project)
            .of_type(choice(kind)?)
            .with_parts(parts)
            .with_extra_param_type(choice(extra_parameter)?)
            .with_extra_param_template(template)
            .build();
        stored(self.gateways.steps.save(&step)).await?;
        self.names.remember(sentence, step.id());
        for (id, content) in step.param_parts() {
            self.names.remember(&content, id);
        }

        Ok(())
    }

    pub(crate) async fn create_domain_entity(
        &mut self,
        project: &str,
        name: &str,
        properties: &str,
        associations: &str,
    ) -> Result<(), String> {
        let project = self.project(project).await?;
        let model = DomainModel::of(self.names, Some(name));
        let properties: Vec<DomainPropertyInput> = inputs_of(model.properties(properties)?)?;
        let associations: Vec<DomainAssociationInput> =
            inputs_of(model.associations(associations)?)?;
        let entity = DomainEntityBuilder::within(&project)
            .with_name(name.to_owned())
            .with_properties(
                properties
                    .into_iter()
                    .map(DomainPropertyInput::into_property)
                    .collect(),
            )
            .with_associations(
                associations
                    .into_iter()
                    .map(DomainAssociationInput::into_association)
                    .collect(),
            )
            .build();
        stored(self.gateways.domain_entities.save(&entity)).await?;
        self.names.remember(name, entity.id());
        for (member, id) in entity.members() {
            self.names.remember(&format!("{name}'s {member}"), id);
        }

        Ok(())
    }

    pub(crate) async fn create_fixture(
        &mut self,
        entity: &str,
        name: &str,
        values: &str,
        links: &str,
    ) -> Result<(), String> {
        let entity_name = entity;
        let entity = self.domain_entity(entity).await?;
        let project = stored(self.gateways.projects.find_one_by_domain_entity(&entity))
            .await?
            .ok_or("The domain entity has no project")?;
        let model = DomainModel::of(self.names, Some(entity_name));
        let values: Vec<PropertyValueInput> = inputs_of(model.property_values(values)?)?;
        let links: Vec<AssociationValueInput> = inputs_of(model.association_values(links)?)?;
        let fixture = DomainFixtureBuilder::within(&project)
            .instantiating(&entity)
            .with_name(name.to_owned())
            .with_property_values(
                values
                    .into_iter()
                    .map(PropertyValueInput::into_value)
                    .collect(),
            )
            .with_association_values(
                links
                    .into_iter()
                    .map(AssociationValueInput::into_value)
                    .collect(),
            )
            .build();
        stored(self.gateways.domain_fixtures.save(&fixture)).await?;
        self.names.remember(name, fixture.id());

        Ok(())
    }

    async fn domain_entity(&self, name: &str) -> Result<DomainEntity, String> {
        stored(
            self.gateways
                .domain_entities
                .find_one_by_id(self.names.identifier_of(name)?),
        )
        .await?
        .ok_or_else(|| format!("The domain entity {name} does not exist"))
    }

    pub(crate) async fn step(&self, sentence: &str) -> Result<Step, String> {
        stored(
            self.gateways
                .steps
                .find_one_by_id(self.names.identifier_of(sentence)?),
        )
        .await?
        .ok_or_else(|| format!("The step {sentence} does not exist"))
    }

    pub(crate) async fn archive_organization(&mut self, name: &str) -> Result<(), String> {
        let mut organization = self.organization(name).await?;
        organization.archive().map_err(failed)?;

        stored(self.gateways.organizations.save(&organization)).await
    }

    pub(crate) async fn archive_project(&mut self, title: &str) -> Result<(), String> {
        let mut project = self.project(title).await?;
        project.archive().map_err(failed)?;

        stored(self.gateways.projects.save(&project)).await
    }

    async fn user(&self, username: &str) -> Result<User, String> {
        stored(self.gateways.users.find_one_by_username(username))
            .await?
            .ok_or_else(|| format!("{username} is not registered"))
    }

    async fn organization(&self, name: &str) -> Result<Organization, String> {
        stored(self.gateways.organizations.find_one_by_name(name))
            .await?
            .ok_or_else(|| format!("The organization {name} does not exist"))
    }

    async fn project(&self, title: &str) -> Result<Project, String> {
        stored(
            self.gateways
                .projects
                .find_one_by_id(self.names.identifier_of(title)?),
        )
        .await?
        .ok_or_else(|| format!("The project {title} does not exist"))
    }

    async fn member_of_project_of(&self, folder: &Path) -> Result<User, String> {
        let project = stored(self.gateways.projects.find_one_by_folder(folder))
            .await?
            .ok_or("The folder belongs to no project")?;
        self.member_of(&project).await
    }

    pub(crate) async fn register_assistant(
        &mut self,
        name: &str,
        redirect_uri: &str,
    ) -> Result<(), String> {
        let assistant = AssistantBuilder::init()
            .with_name(name.to_owned())
            .with_redirect_uris(vec![redirect_uri.to_owned()])
            .build();
        stored(self.gateways.assistants.save(&assistant)).await?;
        let identifier = Uuid::parse_str(assistant.id()).map_err(failed)?;
        self.names.remember(name, identifier);

        Ok(())
    }

    pub(crate) fn publish_assistant_metadata(
        &mut self,
        name: &str,
        address: &str,
        redirect_uri: &str,
    ) {
        let assistant = AssistantBuilder::init()
            .identified_by(address.to_owned())
            .with_name(name.to_owned())
            .with_redirect_uris(vec![redirect_uri.to_owned()])
            .build();

        self.gateways
            .assistant_metadata_documents
            .publish(address, assistant);
    }

    pub(crate) async fn request_assistant_authorization(
        &mut self,
        assistant: &str,
        minutes_ago: u64,
        scopes: &str,
        request: &str,
        state: &str,
        code_challenge: &str,
    ) -> Result<(), String> {
        let mut authorization_request = self
            .authorization_request_of(assistant, scopes)
            .await?
            .with_state(Some(state.to_owned()))
            .with_code_challenge(code_challenge.to_owned())
            .build();
        authorization_request.requested_minutes_ago(minutes_ago);
        stored(
            self.gateways
                .assistant_authorization_requests
                .save(&authorization_request),
        )
        .await?;
        self.names.remember(request, authorization_request.id());

        Ok(())
    }

    pub(crate) async fn approve_assistant_authorization(
        &mut self,
        username: &str,
        request: &str,
        minutes_ago: u64,
        code: &str,
    ) -> Result<(), String> {
        let user = self.user(username).await?;
        let request = stored(
            self.gateways
                .assistant_authorization_requests
                .find_one_by_id(self.names.identifier_of(request)?),
        )
        .await?
        .ok_or_else(|| format!("The request {request} does not exist"))?;
        let mut authorization_code = AssistantAuthorizationCodeBuilder::between(&request, &user)
            .with_code(code)
            .build();
        authorization_code.issued_minutes_ago(minutes_ago);
        stored(
            self.gateways
                .assistant_authorization_codes
                .save(&authorization_code),
        )
        .await?;

        stored(
            self.gateways
                .assistant_authorization_requests
                .delete(&request),
        )
        .await
    }

    pub(crate) async fn connect_assistant(
        &mut self,
        username: &str,
        assistant: &str,
        scopes: &str,
        refresh_token: &str,
        expired_minutes_ago: Option<u64>,
    ) -> Result<(), String> {
        let user = self.user(username).await?;
        let request = self
            .authorization_request_of(assistant, scopes)
            .await?
            .build();
        let authorization_code =
            AssistantAuthorizationCodeBuilder::between(&request, &user).build();
        let mut connection = AssistantConnectionBuilder::within(&authorization_code).build();
        connection.renew_refresh_token(refresh_token);
        if let Some(minutes) = expired_minutes_ago {
            connection.refreshable_until_minutes_ago(minutes);
        }
        stored(self.gateways.assistant_connections.save(&connection)).await?;
        self.names
            .remember(&format!("{username}'s {assistant}"), connection.id());

        Ok(())
    }

    pub(crate) async fn create_access_token(
        &mut self,
        username: &str,
        secret: &str,
        name: &str,
        scopes: &str,
        lifetime: Option<AccessTokenLifetime>,
        expired_minutes_ago: Option<u64>,
    ) -> Result<(), String> {
        let user = self.user(username).await?;
        let mut access_token = AccessTokenBuilder::within(&user)
            .with_name(name.to_owned())
            .with_scopes(choices(scopes)?)
            .with_lifetime(lifetime.unwrap_or_default())
            .with_secret(secret)
            .build();
        if let Some(minutes) = expired_minutes_ago {
            access_token.expired_minutes_ago(minutes);
        }
        stored(self.gateways.access_tokens.save(&access_token)).await?;
        self.names.remember(name, access_token.id());

        Ok(())
    }

    async fn authorization_request_of(
        &self,
        assistant: &str,
        scopes: &str,
    ) -> Result<AssistantAuthorizationRequestBuilder, String> {
        let assistant = self.assistant(assistant).await?;
        let scopes =
            AssistantScope::requested_in(Some(&scopes.replace(" and ", " "))).map_err(failed)?;

        Ok(AssistantAuthorizationRequestBuilder::within(&assistant)
            .redirecting_to(
                assistant
                    .redirect_uris()
                    .first()
                    .cloned()
                    .unwrap_or_default(),
            )
            .with_scopes(scopes))
    }

    async fn assistant(&self, name: &str) -> Result<Assistant, String> {
        let identifier = self.names.identifier_of(name)?.to_string();

        stored(self.gateways.assistants.find_one_by_id(&identifier))
            .await?
            .ok_or_else(|| format!("The assistant {name} does not exist"))
    }

    async fn member_of(&self, project: &Project) -> Result<User, String> {
        stored(self.gateways.project_users.find_by_project(project))
            .await?
            .first()
            .map(|member| member.user().clone())
            .ok_or_else(|| "The project has no member".to_owned())
    }

    async fn folder(&self, name: &str) -> Result<Path, String> {
        stored(
            self.gateways
                .folders
                .find_one_by_id(self.names.identifier_of(name)?),
        )
        .await?
        .ok_or_else(|| format!("The folder {name} does not exist"))
    }
}

fn choice<T: DeserializeOwned>(text: &str) -> Result<T, String> {
    serde_json::from_value(serde_json::Value::String(
        text.trim().to_lowercase().replace(' ', "_"),
    ))
    .map_err(|error| format!("\"{text}\" is not a known choice: {error}"))
}

fn choices<T: DeserializeOwned>(text: &str) -> Result<Vec<T>, String> {
    text.replace(" and ", ", ")
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty() && *item != "nothing")
        .map(choice)
        .collect()
}

fn failed(error: impl Debug) -> String {
    format!("The background could not be built: {error:?}")
}

fn inputs_of<T: DeserializeOwned>(value: serde_json::Value) -> Result<T, String> {
    serde_json::from_value(snake_cased(value)).map_err(|error| error.to_string())
}

async fn stored<T, E: Debug>(operation: impl Future<Output = Result<T, E>>) -> Result<T, String> {
    run_in_transaction(async {
        operation
            .await
            .map_err(|error| BackgroundError(failed(error)))
    })
    .await
    .map_err(|error| error.0)
}

struct BackgroundError(String);

impl From<GatewayError> for BackgroundError {
    fn from(error: GatewayError) -> Self {
        Self(failed(error))
    }
}

impl From<UnexpectedError> for BackgroundError {
    fn from(error: UnexpectedError) -> Self {
        Self(failed(error))
    }
}
