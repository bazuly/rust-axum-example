use std::sync::Arc;

use crate::domain::user::AuthenticatedUser;
use crate::state::AppState;
use crate::utils::jwt;
// use async_trait::async_trait;
use axum::{extract::FromRef, extract::FromRequestParts, http::StatusCode, http::request::Parts};
use uuid::Uuid;

// #[async_trait]
impl<S> FromRequestParts<S> for AuthenticatedUser
where
    // Это ключевая строка: мы говорим, что из любого стейта S
    // можно "вытащить" ссылку на наш Arc<AppState>
    Arc<AppState>: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = (StatusCode, String);

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let app_state = Arc::<AppState>::from_ref(state);

        let auth_header = parts
            .headers
            .get("Authorization")
            .and_then(|v| v.to_str().ok())
            .ok_or((
                StatusCode::UNAUTHORIZED,
                "Missing Authorization header".to_string(),
            ))?;

        if !auth_header.starts_with("Bearer ") {
            return Err((StatusCode::UNAUTHORIZED, "Invalid token format".to_string()));
        }

        let token = &auth_header[7..];

        let secret = &app_state.config.jwt_secret;

        let claims = jwt::verify_jwt(token, secret).map_err(|_| {
            (
                StatusCode::UNAUTHORIZED,
                "Invalid or expired token".to_string(),
            )
        })?;

        let user_id = Uuid::parse_str(&claims.sub).map_err(|_| {
            (
                StatusCode::UNAUTHORIZED,
                "Invalid user ID in token".to_string(),
            )
        })?;

        Ok(AuthenticatedUser { user_id })
    }
}
