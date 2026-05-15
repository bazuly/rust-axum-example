mod config;
mod domain;
mod handlers;
mod middleware;
mod repository;
mod service;
mod state;
mod tests;
mod utils;

use crate::state::AppState;
use axum::Router;

use sqlx::PgPool;
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

#[derive(OpenApi)]
#[openapi(
    paths(
        crate::handlers::user::create_user_handler,
        crate::handlers::user::delete_user_handler,
        crate::handlers::user::update_user_handler,
        crate::handlers::user::login_handler,
        crate::handlers::user::get_user_by_id_handler,
        crate::handlers::user::get_user_by_email_handler
    ),
    components(schemas(
        crate::domain::User,
        crate::domain::CreateUserDto,
        crate::domain::UpdateUserDto,
        crate::domain::LoginDto,
        crate::domain::AuthResponse
    ))
)]
struct ApiDoc;

#[tokio::main]
async fn main() {
    // env to config
    dotenvy::dotenv().ok();
    let config = config::Config::from_env().expect("Failed to load config");

    // DB connection
    let pool = PgPool::connect(&config.database_url)
        .await
        .expect("Failed to connect to DB");

    // fetch DI-container
    let app_state = Arc::new(AppState::new(config.clone(), pool));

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
        .nest("/users", crate::handlers::user::router(app_state.clone()))
        .nest("/trips", crate::handlers::trip::router(app_state.clone()))
        .with_state(app_state)
        .layer(cors)
        .layer(TraceLayer::new_for_http());

    // Startup
    let addr = format!("0.0.0.0:{}", config.server_port);
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    tracing::info!("Listening on: {}", addr);
    axum::serve(listener, app).await.unwrap();
}
