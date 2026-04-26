#![allow(clippy::needless_for_each)]
mod config;
mod domain;
mod handlers;
mod repository;
mod service;

use crate::handlers::user::create_user_handler;
use crate::repository::user::PostgresUserRepository;
use crate::service::user::UserService;
use axum::Router;
use axum::routing::post;
use sqlx::PgPool;
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

#[derive(OpenApi)]
#[openapi(
    paths(crate::handlers::user::create_user_handler),
    components(schemas(crate::domain::User, crate::domain::CreateUserDto))
)]
struct ApiDoc;

#[tokio::main]
async fn main() {
    // env to config
    dotenvy::dotenv().ok();
    let cfg = config::Config::from_env().expect("Failed to load config");

    // DB connection
    let pool = PgPool::connect(&cfg.database_url)
        .await
        .expect("Failed to connect to DB");

    // Build DI-container
    let user_repo = Arc::new(PostgresUserRepository { pool });
    let user_service = Arc::new(UserService::new(user_repo));

    // loggs into terminal, INFO level
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    // connection to API with browser
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // setup routing
    let app = Router::new()
        .merge(SwaggerUi::new("/docs").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .route("/users", post(create_user_handler))
        .with_state(user_service)
        .layer(cors)
        .layer(TraceLayer::new_for_http());

    // Startup
    let addr = format!("0.0.0.0:{}", cfg.server_port);
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    tracing::info!("Listening on: {}", addr);
    axum::serve(listener, app).await.unwrap();
}
