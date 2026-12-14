use super::{assistant_guard::GrantedScopes, tool_catalogue::ToolCatalogue};
use axum::http::request::Parts;
use jsonrpc_usecase::{JsonRpcService, RequestHeaders};
use rmcp::{
    ErrorData, RoleServer, ServerHandler,
    model::{
        CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation,
        ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig, Tool,
    },
    service::RequestContext,
};
use serde_json::{Value, json};
use std::sync::Arc;

const INSTRUCTIONS: &str = "Each tool is a Dentest use case, run with the rights of the person whose credentials this connection carries. Projects contain folders, folders contain features written in Gherkin, and features are changed one editing action at a time.\n\nFinding your way. Start with ListMyProjects, then ShowProjectFolders and ShowFeature. Every action takes ids, so read them from these answers and never invent one.\n\nReuse steps. A project owns a library of steps, and scenarios are built by adding those steps. Before writing a scenario, call ListProjectSteps and reuse a step whose sentence fits, filling its parameters. Create a step only when none fits, and make it reusable by turning the varying words into parameters instead of writing them into the sentence.\n\nBuilding a scenario. Add the scenario, add its steps one by one, then fill each parameter: FillInlineParameter for a parameter in the sentence, FillTableParameter for a table and WriteMultilineParameter for a text. Each editing action returns the updated feature, so read it to get the new ids instead of calling ShowFeature again. Fake data parameters, and the fake data cells of the first table row, get generated values when the step is added, so leave them unless the person asks for a specific value.\n\nFixtures. A project's domain model has entities and fixtures, which are named examples of an entity. UseFixtureInFeature makes a feature use a fixture: the feature then opens with a given step listing its fixtures in a table, one step per entity. A parameter or table column whose strategy is fixture_element stands for a property or an association of an entity: fill it with fixtureId (or fixtureCells for a table) to show a fixture the feature uses, and it follows the fixture's value, or pass plain content instead. Prefer a fixture over typing the same value by hand.\n\nOutlines. To run a scenario over several cases, put a placeholder such as <name> in a parameter and fill the examples, one column per placeholder.\n\nWhat you cannot change. Only draft features can be edited, and archived projects cannot be changed. A feature goes from draft to ready to dev, then to live. A feature ready to dev cannot be edited, and only a live feature can return to draft: ask the person before returning it.\n\nAsk first. Confirm with the person before deleting or archiving anything, removing a member, changing permissions or visibility, or regenerating a pull token.\n\nWriting style. Write scenarios in the language and vocabulary the project already uses. One behaviour per scenario, given for context, when for the action, then for the outcome, described in business terms and not as clicks on a screen.";

#[derive(Clone)]
pub(super) struct UseCaseTools {
    service: JsonRpcService,
    catalogue: Arc<ToolCatalogue>,
}

impl UseCaseTools {
    pub(super) fn new(service: JsonRpcService, catalogue: Arc<ToolCatalogue>) -> Self {
        Self { service, catalogue }
    }
}

impl ServerHandler for UseCaseTools {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("dentest", env!("CARGO_PKG_VERSION")))
            .with_instructions(INSTRUCTIONS)
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        let scopes = context
            .extensions
            .get::<Parts>()
            .and_then(|parts| parts.extensions.get::<GrantedScopes>())
            .map(|GrantedScopes(scopes)| scopes.as_slice())
            .unwrap_or_default();

        Ok(ListToolsResult::with_all_items(
            self.catalogue.tools_granted_by(scopes),
        ))
    }

    fn get_tool(&self, name: &str) -> Option<Tool> {
        self.catalogue.tool(name).cloned()
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let tool = self.catalogue.tool(&request.name).ok_or_else(|| {
            ErrorData::invalid_params(format!("There is no tool named {}", request.name), None)
        })?;
        let mut call = json!({ "jsonrpc": "2.0", "id": 1, "method": tool.name });
        if let (true, Some(call)) = (takes_arguments(tool), call.as_object_mut()) {
            let arguments = request.arguments.unwrap_or_default();
            call.insert("params".to_owned(), Value::Object(arguments));
        }
        let headers = headers_of(context.extensions.get::<Parts>());
        let response = self
            .service
            .handle_value_with_headers(call, headers)
            .await
            .ok_or_else(|| ErrorData::internal_error("The use case did not answer", None))?;

        Ok(result_of(response).into())
    }
}

fn takes_arguments(tool: &Tool) -> bool {
    tool.input_schema
        .get("properties")
        .and_then(Value::as_object)
        .is_some_and(|properties| !properties.is_empty())
}

fn headers_of(parts: Option<&Parts>) -> RequestHeaders {
    RequestHeaders::new(parts.into_iter().flat_map(|parts| {
        parts.headers.iter().filter_map(|(name, value)| {
            value
                .to_str()
                .ok()
                .map(|value| (name.as_str(), value.to_owned()))
        })
    }))
}

fn result_of(response: Value) -> CallToolResult {
    match (response.get("result"), response.get("error")) {
        (Some(answer), None) => answered(answer.clone()),
        (None, Some(error)) => CallToolResult::structured_error(error.clone()),
        _ => CallToolResult::error(vec![ContentBlock::text(response.to_string())]),
    }
}

fn answered(answer: Value) -> CallToolResult {
    match answer {
        Value::Object(_) => CallToolResult::structured(answer),
        answer => CallToolResult::success(vec![ContentBlock::text(answer.to_string())]),
    }
}
