use super::{
    answer::Answer,
    arguments::Arguments,
    background::{Background, Gateways},
    names::Names,
    persistence::Persistence,
    use_case_call::{ACTOR_HEADER, UseCaseCall},
};
use crate::{
    business::{
        RequestContext,
        entities::user::{User, user_gateway::UserGateway},
        error::GatewayError,
    },
    infrastructure::transaction::{TransactionError, run_in_transaction},
    wiring::{self, ScenarioStorage},
};
use cucumber::World;
use jsonrpc_usecase::JsonRpcService;
use serde_json::Value;
use std::{fmt, sync::Arc};
use uuid::Uuid;

#[derive(World)]
#[world(init = Self::new)]
pub(crate) struct AcceptanceWorld {
    persistence: Persistence,
    storage: ScenarioStorage,
    is_emptied: bool,
    gateways: Gateways,
    service: JsonRpcService,
    names: Names,
    actor: Option<String>,
    last_call: Option<UseCaseCall>,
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
        let (gateways, service) = wiring::while_wiring_scenario(storage.clone(), || {
            let gateways = Gateways::wired();
            let users = gateways.users.clone();
            let service = JsonRpcService::builder()
                .endpoint("/rpc")
                .async_context_builder(move |request| {
                    let users = users.clone();
                    let actor = request.headers().get(ACTOR_HEADER).map(str::to_owned);

                    async move {
                        RequestContext {
                            user: acting_user(users, actor).await,
                        }
                    }
                })
                .build();

            (gateways, service)
        });
        let service = service.map_err(|error| {
            std::io::Error::other(format!("The use cases cannot be registered: {error:?}"))
        })?;

        Ok(Self {
            persistence,
            storage,
            is_emptied: false,
            gateways,
            service,
            names: Names::default(),
            actor: None,
            last_call: None,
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
        let call = call
            .by(actor.or_else(|| self.actor.clone()))
            .call(&self.service)
            .await?;

        if let Ok(answer) = call.answer() {
            remember_names(&mut self.names, answer);
        }
        self.last_call = Some(call);

        Ok(())
    }

    pub(crate) fn last_call(&self) -> Result<&UseCaseCall, String> {
        self.last_call
            .as_ref()
            .ok_or_else(|| "Nothing was asked yet".to_owned())
    }

    pub(crate) fn answer(&self) -> Result<Answer<'_>, String> {
        Ok(Answer::new(self.last_call()?.answer()?, &self.names))
    }

    pub(crate) fn failure_details(&self) -> Result<Answer<'_>, String> {
        Ok(Answer::new(
            self.last_call()?.failure_details()?,
            &self.names,
        ))
    }

    pub(crate) async fn use_step_in_a_scenario(&mut self, sentence: &str) -> Result<(), String> {
        let step = self.background().await?.step(sentence).await?;

        self.persistence
            .use_step_in_a_scenario(&self.storage, step.id(), &step.param_part_ids())
            .await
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

fn remember_names(names: &mut Names, value: &Value) {
    match value {
        Value::Array(items) => items.iter().for_each(|item| remember_names(names, item)),
        Value::Object(object) => {
            let identifier = object
                .get("id")
                .and_then(Value::as_str)
                .and_then(|identifier| Uuid::parse_str(identifier).ok());
            let name = ["name", "title", "username"]
                .iter()
                .find_map(|field| object.get(*field).and_then(Value::as_str));
            if let (Some(identifier), Some(name)) = (identifier, name) {
                names.remember(name, identifier);
            }
            object
                .values()
                .for_each(|value| remember_names(names, value));
        }
        _ => {}
    }
}
