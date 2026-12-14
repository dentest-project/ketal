use crate::business::entities::assistant_scope::AssistantScope;
use rmcp::model::{JsonObject, Tool, ToolAnnotations};
use serde_json::{Map, Value, json};
use std::{
    collections::BTreeMap,
    fmt::{self, Display, Formatter},
    sync::Arc,
};

const SPECIFICATION: &str = include_str!("../../../openrpc.json");
const COMPONENT_REFERENCE: &str = "#/components/schemas/";
const DEFINITION_REFERENCE: &str = "#/$defs/";
const USE_CASES_KEPT_FROM_ASSISTANTS: [&str; 15] = [
    "Register",
    "Login",
    "RequestPasswordReset",
    "ResetPassword",
    "CloseMyAccount",
    "UpdateMyPersonalInformation",
    "RegisterAssistant",
    "RequestAssistantAuthorization",
    "ShowAssistantAuthorizationRequest",
    "ApproveAssistantAuthorizationRequest",
    "DenyAssistantAuthorizationRequest",
    "ExchangeAssistantAuthorizationCode",
    "RefreshAssistantTokens",
    "ListMyAssistants",
    "DisconnectAssistant",
];
const READING_PREFIXES: [&str; 6] = ["Show", "List", "Search", "Pull", "Reveal", "WhoAmI"];

pub(super) struct ToolCatalogue {
    tools: BTreeMap<String, Tool>,
}

impl ToolCatalogue {
    pub(super) fn from_specification() -> Result<Self, ToolCatalogueError> {
        let specification: Value = serde_json::from_str(SPECIFICATION)
            .map_err(|error| ToolCatalogueError(format!("openrpc.json is unreadable: {error}")))?;
        let components = specification
            .pointer("/components/schemas")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        let methods = specification
            .get("methods")
            .and_then(Value::as_array)
            .ok_or_else(|| ToolCatalogueError("openrpc.json lists no methods".to_owned()))?;
        let mut tools = BTreeMap::new();

        for method in methods {
            let tool = tool_of(method, &components)?;
            if !USE_CASES_KEPT_FROM_ASSISTANTS.contains(&tool.name.as_ref()) {
                tools.insert(tool.name.to_string(), tool);
            }
        }

        Ok(Self { tools })
    }

    pub(super) fn tools_granted_by(&self, scopes: &[AssistantScope]) -> Vec<Tool> {
        self.tools
            .values()
            .filter(|tool| is_granted_by(tool, scopes))
            .cloned()
            .collect()
    }

    pub(super) fn is_granted_by(&self, name: &str, scopes: &[AssistantScope]) -> bool {
        self.tool(name)
            .is_none_or(|tool| is_granted_by(tool, scopes))
    }

    pub(super) fn tool(&self, name: &str) -> Option<&Tool> {
        self.tools.get(name)
    }
}

#[derive(Debug)]
pub struct ToolCatalogueError(String);

impl Display for ToolCatalogueError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for ToolCatalogueError {}

fn is_granted_by(tool: &Tool, scopes: &[AssistantScope]) -> bool {
    let only_reads = tool
        .annotations
        .as_ref()
        .and_then(|annotations| annotations.read_only_hint)
        == Some(true);

    scopes.contains(&AssistantScope::Write)
        || (only_reads && scopes.contains(&AssistantScope::Read))
}

fn tool_of(method: &Value, components: &Map<String, Value>) -> Result<Tool, ToolCatalogueError> {
    let name = text_of(method, "name")
        .ok_or_else(|| ToolCatalogueError(format!("A method has no name: {method}")))?;
    let summary = text_of(method, "summary").unwrap_or_default();
    let description = match text_of(method, "description") {
        Some(description) => format!("{summary} {description}"),
        None => summary.to_owned(),
    };
    let input_schema = input_schema_of(name, method, components)?;
    let annotations = ToolAnnotations::with_title(summary.trim_end_matches('.')).read_only(
        READING_PREFIXES
            .iter()
            .any(|prefix| name.starts_with(prefix)),
    );

    Ok(
        Tool::new(name.to_owned(), description, Arc::new(input_schema))
            .with_annotations(annotations),
    )
}

fn input_schema_of(
    name: &str,
    method: &Value,
    components: &Map<String, Value>,
) -> Result<JsonObject, ToolCatalogueError> {
    let parameters = method
        .get("params")
        .and_then(Value::as_array)
        .ok_or_else(|| ToolCatalogueError(format!("{name} declares no params")))?;
    let mut properties = Map::new();
    let mut required = Vec::new();

    for parameter in parameters {
        let parameter_name = text_of(parameter, "name")
            .ok_or_else(|| ToolCatalogueError(format!("A parameter of {name} has no name")))?;
        let mut schema = parameter.get("schema").cloned().unwrap_or(json!({}));
        if let (Some(description), Some(schema)) =
            (text_of(parameter, "description"), schema.as_object_mut())
        {
            schema.insert("description".to_owned(), json!(description));
        }
        properties.insert(parameter_name.to_owned(), schema);
        if parameter.get("required").and_then(Value::as_bool) == Some(true) {
            required.push(json!(parameter_name));
        }
    }

    let mut schema = Map::new();
    schema.insert("type".to_owned(), json!("object"));
    schema.insert("properties".to_owned(), Value::Object(properties));
    schema.insert("required".to_owned(), Value::Array(required));
    schema.insert("additionalProperties".to_owned(), json!(false));
    let definitions = definitions_used_by(&Value::Object(schema.clone()), components, name)?;
    if !definitions.is_empty() {
        schema.insert("$defs".to_owned(), Value::Object(definitions));
    }

    match referring_to_definitions(Value::Object(schema)) {
        Value::Object(schema) => Ok(schema),
        _ => Err(ToolCatalogueError(format!(
            "The input schema of {name} is not an object"
        ))),
    }
}

fn definitions_used_by(
    schema: &Value,
    components: &Map<String, Value>,
    name: &str,
) -> Result<Map<String, Value>, ToolCatalogueError> {
    let mut definitions = Map::new();
    let mut pending = references_in(schema);

    while let Some(reference) = pending.pop() {
        if definitions.contains_key(&reference) {
            continue;
        }
        let definition = components.get(&reference).ok_or_else(|| {
            ToolCatalogueError(format!("{name} refers to the unknown schema {reference}"))
        })?;
        pending.extend(references_in(definition));
        definitions.insert(reference, definition.clone());
    }

    Ok(definitions)
}

fn references_in(schema: &Value) -> Vec<String> {
    match schema {
        Value::Object(object) => object
            .iter()
            .flat_map(|(key, value)| match (key.as_str(), value) {
                ("$ref", Value::String(reference)) => reference
                    .strip_prefix(COMPONENT_REFERENCE)
                    .map(str::to_owned)
                    .into_iter()
                    .collect(),
                _ => references_in(value),
            })
            .collect(),
        Value::Array(items) => items.iter().flat_map(references_in).collect(),
        _ => Vec::new(),
    }
}

fn referring_to_definitions(schema: Value) -> Value {
    match schema {
        Value::Object(object) => Value::Object(
            object
                .into_iter()
                .map(|(key, value)| match (key.as_str(), value) {
                    ("$ref", Value::String(reference)) => (
                        key,
                        Value::String(reference.replacen(
                            COMPONENT_REFERENCE,
                            DEFINITION_REFERENCE,
                            1,
                        )),
                    ),
                    (_, value) => (key, referring_to_definitions(value)),
                })
                .collect(),
        ),
        Value::Array(items) => {
            Value::Array(items.into_iter().map(referring_to_definitions).collect())
        }
        other => other,
    }
}

fn text_of<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}
