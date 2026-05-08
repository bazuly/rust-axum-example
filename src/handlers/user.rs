use crate::domain::user::{AuthenticatedUser, EmailQuery};
use crate::domain::{AuthResponse, CreateUserDto, LoginDto, UpdateUserDto, User};
use crate::state::AppState;
use axum::Router;
use axum::extract::Path;
use axum::extract::Query;
use axum::routing::{get, post};
use axum::{Json, extract::State, http::StatusCode};
use std::sync::Arc;
use uuid::Uuid;

pub fn router(state: Arc<AppState>) -> Router<Arc<AppState>> {
    let protected_routes = Router::new()
        .route("/by-email", get(get_user_by_email_handler))
        .route(
            "/{id}",
            get(get_user_by_id_handler)
                .patch(update_user_handler)
                .delete(delete_user_handler),
        )
        .layer(axum::middleware::from_extractor_with_state::<
            AuthenticatedUser,
            Arc<AppState>,
        >(state.clone()));

    Router::new()
        .route("/", post(create_user_handler))
        .route("/login", post(login_handler))
        .merge(protected_routes)
}

#[utoipa::path(
    post,
    path = "/users",
    request_body = CreateUserDto,
    responses(
        (status = 201, description = "User created successfully", body = User),
        (status = 500, description = "Internal Server Error", body = String)
    )
)]
pub async fn create_user_handler(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateUserDto>,
) -> Result<Json<User>, (StatusCode, String)> {
    match state.user_service.register_user(payload).await {
        Ok(user) => Ok(Json(user)),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e)),
    }
}

#[utoipa::path(
    patch,
    path = "/users/{id}",
    request_body = UpdateUserDto,
    params(
            ("id" = Uuid, Path, description = "User id")
        ),
    responses(
        (status = 200, description = "User updated", body = User),
        (status = 404, description = "User not found"),
        (status = 409, description = "Email already taken")
    )
)]
pub async fn update_user_handler(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateUserDto>,
) -> Result<StatusCode, (StatusCode, String)> {
    state
        .user_service
        .update_user(id, payload)
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, e))?;

    Ok(StatusCode::OK)
}

#[utoipa::path(
    delete,
    path = "/users/{id}",
    params(
        ("id" = Uuid, Path, description = "User id")
    ),
    responses(
        (status = 204, description = "User deleted successfully"),
        (status = 404, description = "User not found")
    )
)]
pub async fn delete_user_handler(
    // Достает из "кармана" приложения (Shared State) ссылку на сервис.
    //  -> несколько потоков могут обращаться к одному и тому же сервису.
    State(state): State<Arc<AppState>>,
    // Смотрит на URL (например, /users/550e8400-e29b...).
    // Находит часть, помеченную в роутере как :id, пытается превратить эту строку в тип Uuid.
    Path(id): Path<Uuid>,
) -> Result<StatusCode, (StatusCode, String)> {
    state
        .user_service
        .delete_user(id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/users/{id}",
    params(
        ("id" = Uuid, Path, description = "User id")
    ),
    responses(
        (status = 200, description = "User found", body = User),
        (status = 404, description = "User not found")
    )
)]
pub async fn get_user_by_id_handler(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> Result<Json<User>, (StatusCode, String)> {
    match state.user_service.get_user_by_id(id).await {
        Ok(Some(user)) => Ok(Json(user)),
        Ok(None) => Err((StatusCode::NOT_FOUND, "User not found".to_string())),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e)),
    }
}

#[utoipa::path(
    get,
    path = "/users/{by-email}",
    params(
        ("email" = String, Query, description = "User email address")
    ),
    responses(
        (status = 200, description = "User found", body = User),
        (status = 404, description = "User not found")
    )
)]
pub async fn get_user_by_email_handler(
    State(state): State<Arc<AppState>>,
    Query(query): Query<EmailQuery>,
) -> Result<Json<User>, (StatusCode, String)> {
    match state.user_service.get_user_by_email(&query.email).await {
        Ok(Some(user)) => Ok(Json(user)),
        Ok(None) => Err((StatusCode::NOT_FOUND, "User not found".to_string())),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e)),
    }
}

#[utoipa::path(
    post,
    path = "/users/login",
    request_body = LoginDto,
    responses(
        (status = 200, description = "Login successful", body = AuthResponse),
        (status = 401, description = "Invalid credentials")
    )
)]
#[axum::debug_handler]
pub async fn login_handler(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<LoginDto>,
) -> Result<Json<AuthResponse>, (StatusCode, String)> {
    let secret = &state.config.jwt_secret;
    state
        .user_service
        .login(payload, secret)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::UNAUTHORIZED, e))
}
