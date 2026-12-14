use super::use_case_call::UseCaseCall;
use crate::infrastructure::auth::AccessTokenGate;
use axum::Router;
use reqwest::{Client, StatusCode, header::WWW_AUTHENTICATE, redirect::Policy};
use rmcp::{
    RoleClient, ServiceExt,
    model::{CallToolRequestParams, CallToolResult, Tool},
    service::RunningService,
    transport::{
        StreamableHttpClientTransport, streamable_http_client::StreamableHttpClientTransportConfig,
    },
};
use serde_json::{Map, Value, json};
use std::{collections::HashMap, net::SocketAddr};
use tokio::net::TcpListener;
use url::Url;

pub(crate) const LOOPBACK: &str = "127.0.0.1";
pub(crate) const CLIENT_URL: &str = "https://client.dentest.test";

const NAME: &str = "Claude";
const REDIRECT_URI: &str = "http://127.0.0.1/callback";
const STATE: &str = "assistant state";
const CODE_VERIFIER: &str = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
const CODE_CHALLENGE: &str = "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM";
const RESOURCE_METADATA_PATH: &str = "/.well-known/oauth-protected-resource/mcp";
const AUTHORIZATION_SERVER_METADATA_PATH: &str = "/.well-known/oauth-authorization-server";

pub(crate) struct Assistant {
    address: SocketAddr,
    http: Client,
    service: AccessTokenGate,
    client_id: Option<String>,
    tokens: HashMap<String, Tokens>,
    refusal: Option<Refusal>,
}

#[derive(Clone, Debug)]
struct Tokens {
    access_token: String,
    refresh_token: String,
    previous_refresh_token: Option<String>,
}

#[derive(Debug)]
struct Refusal {
    status: StatusCode,
    challenge: Option<String>,
    error: Option<String>,
}

struct Discovery {
    resource: String,
    issuer: String,
}

impl Assistant {
    pub(crate) async fn serving(router: Router, service: AccessTokenGate) -> Result<Self, String> {
        let listener = TcpListener::bind((LOOPBACK, 0))
            .await
            .map_err(|error| format!("Dentest cannot listen: {error}"))?;
        let address = listener
            .local_addr()
            .map_err(|error| format!("Dentest has no address: {error}"))?;
        tokio::spawn(async move { axum::serve(listener, router).await });
        let http = Client::builder()
            .redirect(Policy::none())
            .build()
            .map_err(|error| format!("The assistant cannot browse: {error}"))?;

        Ok(Self {
            address,
            http,
            service,
            client_id: None,
            tokens: HashMap::new(),
            refusal: None,
        })
    }

    pub(crate) async fn connect(&mut self, actor: &str, scope: &str) -> Result<(), String> {
        let discovery = self.discover().await?;
        let client_id = self.registered().await?;
        let request_id = self
            .request_authorization(&discovery, &client_id, scope)
            .await?
            .ok_or_else(|| format!("Dentest refused to authorize {NAME}: {:?}", self.refusal))?;
        let code = self.approved_by(actor, &request_id, &discovery).await?;
        let tokens = self
            .exchanged(&[
                ("grant_type", "authorization_code"),
                ("code", &code),
                ("code_verifier", CODE_VERIFIER),
                ("redirect_uri", REDIRECT_URI),
                ("client_id", &client_id),
                ("resource", &discovery.resource),
            ])
            .await?
            .ok_or_else(|| format!("Dentest refused the code: {:?}", self.refusal))?;
        self.tokens.insert(actor.to_owned(), tokens);

        Ok(())
    }

    pub(crate) async fn ask_for_scope(&mut self, scope: &str) -> Result<(), String> {
        let discovery = self.discover().await?;
        let client_id = self.registered().await?;
        if self
            .request_authorization(&discovery, &client_id, scope)
            .await?
            .is_some()
        {
            return Err(format!("Dentest accepted the scope {scope}"));
        }

        Ok(())
    }

    pub(crate) async fn renew_tokens(&mut self, actor: &str, previous: bool) -> Result<(), String> {
        let current = self.connection_of(actor)?.clone();
        let refresh_token = match (previous, &current.previous_refresh_token) {
            (false, _) => current.refresh_token.clone(),
            (true, Some(previous)) => previous.clone(),
            (true, None) => return Err("The assistant never renewed its tokens".to_owned()),
        };
        let discovery = self.discover().await?;
        let client_id = self.registered().await?;
        let renewed = self
            .exchanged(&[
                ("grant_type", "refresh_token"),
                ("refresh_token", &refresh_token),
                ("client_id", &client_id),
                ("resource", &discovery.resource),
            ])
            .await?;
        if let Some(mut renewed) = renewed {
            renewed.previous_refresh_token = Some(current.refresh_token);
            self.tokens.insert(actor.to_owned(), renewed);
        }

        Ok(())
    }

    pub(crate) async fn disconnect(&self, actor: &str) -> Result<(), String> {
        let listing = UseCaseCall::of("list my assistants")?
            .by(Some(actor.to_owned()))
            .call(&self.service)
            .await?;
        let connection_id = listing
            .answer()?
            .as_array()
            .into_iter()
            .flatten()
            .find(|connection| connection.get("assistantName") == Some(&json!(NAME)))
            .and_then(|connection| connection.get("id"))
            .cloned()
            .ok_or_else(|| format!("{actor} is not connected to {NAME}"))?;
        let mut arguments = Map::new();
        arguments.insert("connectionId".to_owned(), connection_id);
        UseCaseCall::of("disconnect the assistant")?
            .with_arguments(arguments)
            .by(Some(actor.to_owned()))
            .call(&self.service)
            .await?
            .answer()
            .map(|_| ())
    }

    pub(crate) async fn tools(&mut self, actor: Option<&str>) -> Result<Vec<Tool>, String> {
        let client = self.client(actor).await?;
        let tools = client
            .list_all_tools()
            .await
            .map_err(|error| format!("The tools cannot be listed: {error}"));
        let _ = client.cancel().await;

        tools
    }

    pub(crate) async fn use_tool(
        &mut self,
        actor: Option<&str>,
        tool: &str,
        arguments: Map<String, Value>,
    ) -> Result<CallToolResult, String> {
        let client = self.client(actor).await?;
        let result = client
            .call_tool(CallToolRequestParams::new(tool.to_owned()).with_arguments(arguments))
            .await
            .map_err(|error| format!("{tool} cannot be used: {error}"));
        let _ = client.cancel().await;

        result
    }

    pub(crate) async fn try_tool(
        &mut self,
        actor: Option<&str>,
        tool: &str,
        arguments: Map<String, Value>,
    ) -> Result<(), String> {
        let mut request = self
            .http
            .post(self.local("/mcp"))
            .header("accept", "application/json, text/event-stream")
            .json(&json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "tools/call",
                "params": { "name": tool, "arguments": arguments },
            }));
        if let Some(tokens) = actor.and_then(|actor| self.tokens.get(actor)) {
            request = request.bearer_auth(&tokens.access_token);
        }
        let response = request
            .send()
            .await
            .map_err(|error| format!("{tool} cannot be tried: {error}"))?;
        let challenge = response
            .headers()
            .get(WWW_AUTHENTICATE)
            .and_then(|challenge| challenge.to_str().ok())
            .map(str::to_owned);
        self.refusal = Some(Refusal {
            status: response.status(),
            error: challenge.as_deref().and_then(challenged_error),
            challenge,
        });

        Ok(())
    }

    pub(crate) fn ensure_asked_to_authenticate(&self) -> Result<(), String> {
        let refusal = self.refusal_with(StatusCode::UNAUTHORIZED)?;
        let challenge = refusal.challenge.as_deref().unwrap_or_default();
        let resource_metadata =
            format!("resource_metadata=\"https://dentest.test{RESOURCE_METADATA_PATH}\"");

        if challenge.starts_with("Bearer ") && challenge.contains(&resource_metadata) {
            Ok(())
        } else {
            Err(format!(
                "The assistant cannot find out how to connect: {challenge}"
            ))
        }
    }

    pub(crate) fn ensure_asked_for_more_rights(&self) -> Result<(), String> {
        match self.refusal_with(StatusCode::FORBIDDEN)?.error.as_deref() {
            Some("insufficient_scope") => Ok(()),
            error => Err(format!("The assistant was refused with {error:?}")),
        }
    }

    pub(crate) fn ensure_told_invalid(&self, what: &str) -> Result<(), String> {
        let expected = format!("invalid_{}", what.replace(' ', "_"));
        let refusal = self
            .refusal
            .as_ref()
            .ok_or_else(|| "The assistant was not refused".to_owned())?;

        if refusal.error.as_deref() == Some(expected.as_str()) {
            Ok(())
        } else {
            Err(format!("The assistant was refused with {refusal:?}"))
        }
    }

    pub(crate) async fn ensure_learns_how_to_connect(&self) -> Result<(), String> {
        let discovery = self.discover().await?;
        let metadata = self.fetched(AUTHORIZATION_SERVER_METADATA_PATH).await?;
        let expected = [
            ("/issuer", json!(discovery.issuer)),
            ("/code_challenge_methods_supported", json!(["S256"])),
            ("/client_id_metadata_document_supported", json!(true)),
            (
                "/authorization_response_iss_parameter_supported",
                json!(true),
            ),
            (
                "/registration_endpoint",
                json!(format!("{}/oauth/register", discovery.issuer)),
            ),
        ];

        match expected
            .iter()
            .find(|(pointer, value)| metadata.pointer(pointer) != Some(value))
        {
            Some((pointer, value)) => Err(format!("{pointer} should be {value}: {metadata}")),
            None => Ok(()),
        }
    }

    async fn client(
        &mut self,
        actor: Option<&str>,
    ) -> Result<RunningService<RoleClient, ()>, String> {
        let mut config = StreamableHttpClientTransportConfig::with_uri(self.local("/mcp"));
        if let Some(actor) = actor {
            if !self.tokens.contains_key(actor) {
                self.connect(actor, "read write").await?;
            }
            config = config.auth_header(self.connection_of(actor)?.access_token.clone());
        }

        ().serve(StreamableHttpClientTransport::from_config(config))
            .await
            .map_err(|error| format!("The assistant cannot connect: {error}"))
    }

    async fn discover(&self) -> Result<Discovery, String> {
        let metadata = self.fetched(RESOURCE_METADATA_PATH).await?;
        let resource = text_at(&metadata, "/resource")?;
        let issuer = text_at(&metadata, "/authorization_servers/0")?;

        Ok(Discovery { resource, issuer })
    }

    async fn registered(&mut self) -> Result<String, String> {
        if let Some(client_id) = &self.client_id {
            return Ok(client_id.clone());
        }
        let response = self
            .http
            .post(self.local("/oauth/register"))
            .json(&json!({
                "client_name": NAME,
                "redirect_uris": [REDIRECT_URI],
                "token_endpoint_auth_method": "none",
            }))
            .send()
            .await
            .map_err(|error| format!("{NAME} cannot register: {error}"))?;
        if response.status() != StatusCode::CREATED {
            return Err(format!("{NAME} was not registered: {}", response.status()));
        }
        let registration: Value = response
            .json()
            .await
            .map_err(|error| format!("{NAME} cannot read its registration: {error}"))?;
        let client_id = text_at(&registration, "/client_id")?;
        self.client_id = Some(client_id.clone());

        Ok(client_id)
    }

    async fn request_authorization(
        &mut self,
        discovery: &Discovery,
        client_id: &str,
        scope: &str,
    ) -> Result<Option<String>, String> {
        let response = self
            .http
            .get(self.local("/oauth/authorize"))
            .query(&[
                ("response_type", "code"),
                ("client_id", client_id),
                ("redirect_uri", REDIRECT_URI),
                ("code_challenge", CODE_CHALLENGE),
                ("code_challenge_method", "S256"),
                ("scope", scope),
                ("state", STATE),
                ("resource", &discovery.resource),
            ])
            .send()
            .await
            .map_err(|error| format!("{NAME} cannot ask to be authorized: {error}"))?;
        let status = response.status();
        let location = response
            .headers()
            .get("location")
            .and_then(|location| location.to_str().ok())
            .ok_or_else(|| format!("Dentest sent {NAME} nowhere: {status}"))?;
        let consent_page = format!("{CLIENT_URL}/assistants/authorize/");
        if let Some(request_id) = location.strip_prefix(&consent_page) {
            return Ok(Some(request_id.to_owned()));
        }
        let redirection = sent_back(location, discovery)?;
        self.refusal = Some(Refusal {
            status,
            challenge: None,
            error: redirection.get("error").cloned(),
        });

        Ok(None)
    }

    async fn approved_by(
        &self,
        actor: &str,
        request_id: &str,
        discovery: &Discovery,
    ) -> Result<String, String> {
        let mut arguments = Map::new();
        arguments.insert("requestId".to_owned(), json!(request_id));
        let approval = UseCaseCall::of("approve the assistant authorization request")?
            .with_arguments(arguments)
            .by(Some(actor.to_owned()))
            .call(&self.service)
            .await?;
        let redirect_uri = text_at(approval.answer()?, "/redirectUri")?;
        let redirection = sent_back(&redirect_uri, discovery)?;

        redirection
            .get("code")
            .cloned()
            .ok_or_else(|| format!("{NAME} received no code: {redirect_uri}"))
    }

    async fn exchanged(&mut self, form: &[(&str, &str)]) -> Result<Option<Tokens>, String> {
        let response = self
            .http
            .post(self.local("/oauth/token"))
            .form(form)
            .send()
            .await
            .map_err(|error| format!("{NAME} cannot reach the token endpoint: {error}"))?;
        let status = response.status();
        let cache_control = response
            .headers()
            .get("cache-control")
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        let body: Value = response
            .json()
            .await
            .map_err(|error| format!("{NAME} cannot read the token response: {error}"))?;
        if cache_control.as_deref() != Some("no-store") {
            return Err(format!("Tokens must not be cached: {cache_control:?}"));
        }
        if status != StatusCode::OK {
            self.refusal = Some(Refusal {
                status,
                challenge: None,
                error: body.get("error").and_then(Value::as_str).map(str::to_owned),
            });
            return Ok(None);
        }
        if body.get("token_type").and_then(Value::as_str) != Some("Bearer") {
            return Err(format!("{NAME} received unusable tokens: {body}"));
        }

        Ok(Some(Tokens {
            access_token: text_at(&body, "/access_token")?,
            refresh_token: text_at(&body, "/refresh_token")?,
            previous_refresh_token: None,
        }))
    }

    async fn fetched(&self, path: &str) -> Result<Value, String> {
        self.http
            .get(self.local(path))
            .send()
            .await
            .map_err(|error| format!("{path} cannot be fetched: {error}"))?
            .json()
            .await
            .map_err(|error| format!("{path} cannot be read: {error}"))
    }

    fn connection_of(&self, actor: &str) -> Result<&Tokens, String> {
        self.tokens
            .get(actor)
            .ok_or_else(|| format!("The assistant of {actor} is not connected"))
    }

    fn refusal_with(&self, status: StatusCode) -> Result<&Refusal, String> {
        match &self.refusal {
            Some(refusal) if refusal.status == status => Ok(refusal),
            refusal => Err(format!("Expected a {status} refusal, got {refusal:?}")),
        }
    }

    fn local(&self, path: &str) -> String {
        format!("http://{}{path}", self.address)
    }
}

fn sent_back(location: &str, discovery: &Discovery) -> Result<HashMap<String, String>, String> {
    let redirection =
        Url::parse(location).map_err(|error| format!("{location} is not an address: {error}"))?;
    let parameters: HashMap<String, String> = redirection.query_pairs().into_owned().collect();
    if !location.starts_with(REDIRECT_URI) {
        return Err(format!("{NAME} was sent elsewhere: {location}"));
    }
    if parameters.get("state").map(String::as_str) != Some(STATE) {
        return Err(format!("{NAME} lost its state: {location}"));
    }
    if parameters.get("iss") != Some(&discovery.issuer) {
        return Err(format!("{NAME} cannot tell who answered: {location}"));
    }

    Ok(parameters)
}

fn challenged_error(challenge: &str) -> Option<String> {
    challenge
        .split("error=\"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .map(str::to_owned)
}

fn text_at(value: &Value, pointer: &str) -> Result<String, String> {
    value
        .pointer(pointer)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| format!("{pointer} is missing from {value}"))
}
