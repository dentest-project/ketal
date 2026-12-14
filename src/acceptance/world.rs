use super::{
    answer::Answer,
    arguments::Arguments,
    assistant::{Assistant, CLIENT_URL, LOOPBACK},
    background::{Background, Gateways},
    follower::Follower,
    names::Names,
    persistence::Persistence,
    reactions::Reactions,
    use_case_call::{ACTOR_HEADER, UseCaseCall, call_together, carried},
};
use crate::{
    assistant_router, build_assistant_service,
    business::{
        RequestContext,
        entities::organization_issue_tracker::issue_tracker_client::FakeIssueTrackerClient,
        entities::user::{User, user_gateway::UserGateway},
        error::GatewayError,
    },
    feature_changes::relay_postgres_notifications,
    infrastructure::{
        auth::{AccessTokenAccess, AccessTokenGate},
        transaction::{TransactionError, run_in_transaction},
    },
    wiring,
};
use axum::Router;
use cucumber::World;
use jsonrpc_usecase::{JsonRpcService, RequestHeaders};
use rmcp::model::Tool;
use serde_json::Value;
use std::{collections::HashMap, fmt, sync::Arc};
use uuid::Uuid;

#[derive(World)]
#[world(init = Self::new)]
pub(crate) struct AcceptanceWorld {
    persistence: Persistence,
    is_emptied: bool,
    gateways: Gateways,
    reactions: Reactions,
    issue_trackers: Arc<FakeIssueTrackerClient>,
    guarded_service: AccessTokenGate,
    assistant_router: Router,
    names: Names,
    actor: Option<String>,
    last_call: Option<UseCaseCall>,
    followers: HashMap<String, Follower>,
    assistant: Option<Assistant>,
    offered_tools: Vec<Tool>,
    endings: Vec<(String, String)>,
}

impl fmt::Debug for AcceptanceWorld {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AcceptanceWorld")
            .field("actor", &self.actor)
            .field("last_call", &self.last_call)
            .finish_non_exhaustive()
    }
}

impl AcceptanceWorld {
    fn new() -> Result<Self, std::io::Error> {
        let persistence = Persistence::selected();
        let storage = persistence.new_scenario_storage();
        let wired = wiring::while_wiring_scenario(storage.clone(), || {
            let gateways = Gateways::wired();
            let reactions = Reactions::wired();
            let issue_trackers = wiring::fake_issue_tracker_client();
            let users = gateways.users.clone();
            let access_token_access = AccessTokenAccess::new(wiring::access_token_gateway());
            let access_tokens = access_token_access.clone();
            let service = JsonRpcService::builder()
                .endpoint("/rpc")
                .async_context_builder(move |request| {
                    let users = users.clone();
                    let access_tokens = access_tokens.clone();

                    async move {
                        match access_tokens.context_carried_by(request.headers()).await {
                            Some(context) => context,
                            None => {
                                let actor = request.headers().get(ACTOR_HEADER).map(str::to_owned);

                                RequestContext::of_signed_in(acting_user(users, actor).await)
                            }
                        }
                    }
                })
                .build()
                .map_err(|error| format!("The use cases cannot be registered: {error:?}"))?;
            let assistant_service = build_assistant_service().map_err(|error| {
                format!("The use cases cannot be offered to assistants: {error:?}")
            })?;
            let assistant_router = assistant_router(
                service.clone(),
                assistant_service,
                vec![LOOPBACK.to_owned()],
                CLIENT_URL.to_owned(),
            )
            .map_err(|error| format!("The assistants cannot be served: {error}"))?;

            let guarded_service = AccessTokenGate::new(service.clone(), access_token_access);

            Ok::<_, String>((
                gateways,
                reactions,
                issue_trackers,
                guarded_service,
                assistant_router,
            ))
        });
        let (gateways, reactions, issue_trackers, guarded_service, assistant_router) =
            wired.map_err(std::io::Error::other)?;

        Ok(Self {
            persistence,
            is_emptied: false,
            gateways,
            reactions,
            issue_trackers,
            guarded_service,
            assistant_router,
            names: Names::default(),
            actor: None,
            last_call: None,
            followers: HashMap::new(),
            assistant: None,
            offered_tools: Vec::new(),
            endings: Vec::new(),
        })
    }

    async fn ensure_storage_is_emptied(&mut self) -> Result<(), String> {
        if !self.is_emptied {
            self.persistence.empty().await?;
            self.is_emptied = true;
        }

        Ok(())
    }

    pub(crate) fn act_as(&mut self, actor: Option<String>) {
        self.actor = actor;
    }

    pub(crate) async fn call(
        &mut self,
        actor: Option<String>,
        action: &str,
        rows: Option<&[Vec<String>]>,
    ) -> Result<(), String> {
        let call = self
            .prepared_call(actor, action, rows)
            .await?
            .call(&self.guarded_service)
            .await?;

        self.remember(call).await
    }

    pub(crate) async fn call_with_access_token(
        &mut self,
        access_token: &str,
        action: &str,
        rows: Option<&[Vec<String>]>,
    ) -> Result<(), String> {
        let call = self
            .prepared_call(None, action, rows)
            .await?
            .by(None)
            .carrying(access_token)
            .call(&self.guarded_service)
            .await?;

        self.remember(call).await
    }

    pub(crate) async fn call_together_with_access_token(
        &mut self,
        access_token: &str,
        actions: &[String],
    ) -> Result<(), String> {
        self.ensure_storage_is_emptied().await?;
        self.endings = call_together(&self.guarded_service, access_token, actions).await?;

        Ok(())
    }

    pub(crate) fn endings(&self) -> &[(String, String)] {
        &self.endings
    }

    pub(crate) async fn ask_assistant(
        &mut self,
        actor: Option<String>,
        action: &str,
        rows: Option<&[Vec<String>]>,
    ) -> Result<(), String> {
        let call = self.prepared_call(actor, action, rows).await?;
        let call = call.ask(self.assistant().await?).await?;

        self.remember(call).await
    }

    pub(crate) async fn attempt_with_assistant(
        &mut self,
        action: &str,
        rows: Option<&[Vec<String>]>,
    ) -> Result<(), String> {
        let call = self.prepared_call(None, action, rows).await?;
        call.attempt(self.assistant().await?).await?;

        Ok(())
    }

    pub(crate) async fn connect_assistant(&mut self, scope: &str) -> Result<(), String> {
        self.ensure_storage_is_emptied().await?;
        let actor = self.signed_in_actor()?;

        self.assistant().await?.connect(&actor, scope).await
    }

    pub(crate) async fn renew_assistant_tokens(&mut self, previous: bool) -> Result<(), String> {
        let actor = self.signed_in_actor()?;

        self.assistant().await?.renew_tokens(&actor, previous).await
    }

    pub(crate) async fn ask_scope_for_assistant(&mut self, scope: &str) -> Result<(), String> {
        self.ensure_storage_is_emptied().await?;

        self.assistant().await?.ask_for_scope(scope).await
    }

    pub(crate) async fn disconnect_assistant(&mut self) -> Result<(), String> {
        let actor = self.signed_in_actor()?;

        self.assistant().await?.disconnect(&actor).await
    }

    pub(crate) async fn connected_assistant(&mut self) -> Result<&Assistant, String> {
        self.ensure_storage_is_emptied().await?;

        Ok(self.assistant().await?)
    }

    fn signed_in_actor(&self) -> Result<String, String> {
        self.actor
            .clone()
            .ok_or_else(|| "Nobody is signed in".to_owned())
    }

    pub(crate) async fn look_at_assistant_tools(
        &mut self,
        actor: Option<String>,
    ) -> Result<(), String> {
        self.ensure_storage_is_emptied().await?;
        let actor = actor.or_else(|| self.actor.clone());
        self.offered_tools = self.assistant().await?.tools(actor.as_deref()).await?;

        Ok(())
    }

    pub(crate) fn offered_tool(&self, name: &str) -> Option<&Tool> {
        self.offered_tools.iter().find(|tool| tool.name == name)
    }

    async fn prepared_call(
        &mut self,
        actor: Option<String>,
        action: &str,
        rows: Option<&[Vec<String>]>,
    ) -> Result<UseCaseCall, String> {
        self.ensure_storage_is_emptied().await?;
        if let Some(previous_call) = &self.last_call {
            previous_call.answer()?;
        }
        let call = UseCaseCall::of(action)?;
        let call = match rows {
            Some(rows) => {
                let arguments = Arguments::of(call.use_case(), &self.names)?.read(rows)?;
                call.with_arguments(arguments)
            }
            None => call,
        };

        Ok(call.by(actor.or_else(|| self.actor.clone())))
    }

    async fn remember(&mut self, call: UseCaseCall) -> Result<(), String> {
        if let Ok(answer) = call.answer() {
            self.reactions.react_to(call.use_case(), answer).await?;
            remember_names(&mut self.names, answer);
        }
        self.last_call = Some(call);

        Ok(())
    }

    async fn assistant(&mut self) -> Result<&mut Assistant, String> {
        if self.assistant.is_none() {
            self.assistant = Some(
                Assistant::serving(self.assistant_router.clone(), self.guarded_service.clone())
                    .await?,
            );
        }

        self.assistant
            .as_mut()
            .ok_or_else(|| "The assistant is not connected".to_owned())
    }

    pub(crate) async fn follow(&mut self, actor: String, feature: &str) -> Result<(), String> {
        self.ensure_storage_is_emptied().await?;
        if self.persistence.notifies_through_postgres() {
            relay_postgres_notifications().await;
        }
        let headers = RequestHeaders::new([(ACTOR_HEADER.to_owned(), actor.clone())]);

        self.start_following(actor, feature, headers).await
    }

    pub(crate) async fn follow_with_access_token(
        &mut self,
        agent: String,
        feature: &str,
        access_token: &str,
    ) -> Result<(), String> {
        self.ensure_storage_is_emptied().await?;
        let headers = RequestHeaders::new([carried(access_token)]);

        self.start_following(agent, feature, headers).await
    }

    async fn start_following(
        &mut self,
        follower: String,
        feature: &str,
        headers: RequestHeaders,
    ) -> Result<(), String> {
        let feature_id = self.names.identifier_of(feature)?;
        let following = Follower::start(self.guarded_service.clone(), headers, feature_id).await;
        self.followers.insert(follower, following);

        Ok(())
    }

    pub(crate) fn follower(&mut self, actor: &str) -> Result<(&mut Follower, &Names), String> {
        let follower = self
            .followers
            .get_mut(actor)
            .ok_or_else(|| format!("{actor} follows no feature"))?;

        Ok((follower, &self.names))
    }

    pub(crate) fn last_call(&self) -> Result<&UseCaseCall, String> {
        self.last_call
            .as_ref()
            .ok_or_else(|| "Nothing was asked yet".to_owned())
    }

    pub(crate) fn answer(&self) -> Result<Answer<'_>, String> {
        Ok(Answer::new(self.last_call()?.answer()?, &self.names))
    }

    pub(crate) fn description_sent_to_issue(&self, link: &str) -> Result<String, String> {
        self.issue_trackers
            .description_of(link)
            .ok_or_else(|| format!("Nothing was sent to the issue {link}"))
    }

    pub(crate) fn failure_details(&self) -> Result<Answer<'_>, String> {
        Ok(Answer::new(
            self.last_call()?.failure_details()?,
            &self.names,
        ))
    }

    pub(crate) async fn background(&mut self) -> Result<Background<'_>, String> {
        self.ensure_storage_is_emptied().await?;

        Ok(Background::new(&self.gateways, &mut self.names))
    }
}

async fn acting_user(users: Arc<dyn UserGateway>, actor: Option<String>) -> Option<User> {
    let actor = actor?;
    run_in_transaction(async {
        users.find_one_by_username(&actor).await.map_err(|_| {
            TransactionError::from(GatewayError::new(format!("{actor} cannot be found")))
        })
    })
    .await
    .ok()
    .flatten()
}

pub(crate) fn remember_names(names: &mut Names, value: &Value) {
    match value {
        Value::Array(items) => items.iter().for_each(|item| remember_names(names, item)),
        Value::Object(object) => {
            let identifier = object
                .get("id")
                .and_then(Value::as_str)
                .and_then(|identifier| Uuid::parse_str(identifier).ok());
            let name = ["name", "title", "username", "link"]
                .iter()
                .find_map(|field| object.get(*field).and_then(Value::as_str))
                .map(str::to_owned)
                .or_else(|| scenario_step_name(object));
            if let (Some(identifier), Some(name)) = (identifier, name) {
                names.remember(&name, identifier);
            }
            object
                .values()
                .for_each(|value| remember_names(names, value));
        }
        _ => {}
    }
}

fn scenario_step_name(object: &serde_json::Map<String, Value>) -> Option<String> {
    let adverb = object.get("adverb")?.as_str()?;
    let sentence = object
        .get("step")?
        .get("parts")?
        .as_array()?
        .iter()
        .map(|part| {
            let content = part
                .get("content")
                .and_then(Value::as_str)
                .unwrap_or_default();
            match part.get("type").and_then(Value::as_str) {
                Some("param") => format!("{{{content}}}"),
                _ => content.to_owned(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    let mut characters = adverb.chars();
    let adverb: String = characters
        .next()
        .map(|first| first.to_uppercase().chain(characters).collect())
        .unwrap_or_default();

    Some(format!("{adverb} {sentence}"))
}
