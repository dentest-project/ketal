use axum::{
    http::{
        Method,
        header::{AUTHORIZATION, CONTENT_TYPE},
    },
    serve,
};
use ketal::{
    apply_database_migrations, assistant_router, build_assistant_service, build_service,
    guard_against_access_tokens,
    infrastructure::{
        config::{allowed_origin, cors_allowed_origin, mcp_allowed_hosts, server_bind_address},
        live, rpc,
    },
    relay_feature_changes,
};
use tokio::net::TcpListener;
use tower_http::cors::CorsLayer;

#[tokio::main]
async fn main() {
    if std::env::args().nth(1).as_deref() == Some("migrate") {
        migrate().await;
        return;
    }
    let service = build_service().expect("service registration should succeed");
    tokio::spawn(relay_feature_changes());
    let cors = CorsLayer::new()
        .allow_origin(cors_allowed_origin())
        .allow_methods([Method::GET, Method::POST])
        .allow_headers([CONTENT_TYPE, AUTHORIZATION]);
    let assistant_service = match build_assistant_service() {
        Ok(assistant_service) => assistant_service,
        Err(error) => {
            eprintln!("The use cases cannot be offered to assistants: {error:?}");
            std::process::exit(1);
        }
    };
    let assistants = match assistant_router(
        service.clone(),
        assistant_service,
        mcp_allowed_hosts(),
        allowed_origin(),
    ) {
        Ok(assistants) => assistants,
        Err(error) => {
            eprintln!("The MCP tools cannot be described: {error}");
            std::process::exit(1);
        }
    };
    let guarded_service = guard_against_access_tokens(service);
    let app = rpc::router(guarded_service.clone())
        .merge(live::router(guarded_service))
        .merge(assistants)
        .layer(cors);
    let bind_addr = server_bind_address();
    let listener = TcpListener::bind(&bind_addr)
        .await
        .unwrap_or_else(|error| panic!("failed to bind TCP listener on {bind_addr}: {error}"));
    let listen_addr = listener
        .local_addr()
        .expect("TCP listener should expose its local address");

    println!("JSON-RPC server listening on http://{listen_addr}/rpc");
    println!("MCP server listening on http://{listen_addr}/mcp");
    serve(listener, app).await.expect("HTTP server failed");
}

async fn migrate() {
    match apply_database_migrations().await {
        Ok(()) => println!("The database is up to date"),
        Err(error) => {
            eprintln!("The database migrations failed: {error}");
            std::process::exit(1);
        }
    }
}
