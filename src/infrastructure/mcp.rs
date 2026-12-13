mod assistant_guard;
mod tool_catalogue;
mod use_case_tools;

use crate::{business::services::AuthorizationServer, infrastructure::auth::AssistantAccess};
use assistant_guard::{AssistantGuard, guard};
use axum::{Router, middleware::from_fn_with_state};
use jsonrpc_usecase::JsonRpcService;
use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::never::NeverSessionManager,
};
use std::sync::Arc;
use tool_catalogue::ToolCatalogue;
use use_case_tools::UseCaseTools;

pub use tool_catalogue::ToolCatalogueError;

pub fn router(
    service: JsonRpcService,
    access: AssistantAccess,
    authorization_server: Arc<dyn AuthorizationServer>,
    allowed_hosts: Vec<String>,
) -> Result<Router, ToolCatalogueError> {
    let catalogue = Arc::new(ToolCatalogue::from_specification()?);
    let tools = UseCaseTools::new(service, catalogue.clone());
    let config = StreamableHttpServerConfig::default()
        .with_allowed_hosts(allowed_hosts)
        .with_legacy_session_mode(false)
        .with_json_response(true);
    let mcp = StreamableHttpService::new(
        move || Ok(tools.clone()),
        Arc::new(NeverSessionManager::default()),
        config,
    );
    let guard_state = AssistantGuard::new(access, authorization_server, catalogue);

    Ok(Router::new()
        .route_service("/mcp", mcp)
        .route_layer(from_fn_with_state(guard_state, guard)))
}
