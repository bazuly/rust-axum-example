use crate::domain::{CreateUserDto, User};
use crate::service::user::UserService;
use axum::{Json, extract::State, http::StatusCode};
use std::sync::Arc;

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
    State(service): State<Arc<UserService>>,
    Json(payload): Json<CreateUserDto>,
) -> Result<Json<User>, (StatusCode, String)> {
    match service.register_user(payload).await {
        Ok(user) => Ok(Json(user)),
        Err(err) => Err((StatusCode::INTERNAL_SERVER_ERROR, err)),
    }
}
