use crate::domain::user::AuthenticatedUser;
use crate::domain::{CreateTripDto, Trip, UpdateTripDto};
use crate::state::AppState;
use axum::Router;
use axum::extract::Path;
use axum::routing::{get, post};
use axum::{Json, extract::State, http::StatusCode};
use std::sync::Arc;
use uuid::Uuid;

pub fn router(state: Arc<AppState>) -> Router<Arc<AppState>> {
    Router::new()
        .route("/", post(create_trip_handler))
        .route(
            "/{id}",
            get(get_trip_by_id_handler)
                .patch(update_trip_handler)
                .delete(delete_trip_handler),
        )
        .layer(axum::middleware::from_extractor_with_state::<
            AuthenticatedUser,
            Arc<AppState>,
        >(state.clone()))
}

#[utoipa::path(
    post,
    path = "/trips",
    request_body = CreateTripDto,
    responses(
        (status = 201, description = "Trip created successfully", body = Trip),
        (status = 500, description = "Internal Server Error", body = String)
    )
)]
pub async fn create_trip_handler(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateTripDto>,
) -> Result<Json<Trip>, (StatusCode, String)> {
    match state.trip_service.create_trip(payload).await {
        Ok(user) => Ok(Json(user)),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e)),
    }
}

#[utoipa::path(
    patch,
    path = "/trips/{id}",
    request_body = UpdateTripDto,
    params(
            ("id" = Uuid, Path, description = "User id")
        ),
    responses(
        (status = 200, description = "Trip updated", body = Trip),
        (status = 404, description = "Trip not found"),
    )
)]
pub async fn update_trip_handler(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateTripDto>,
) -> Result<StatusCode, (StatusCode, String)> {
    state
        .trip_service
        .update_trip(id, payload)
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, e))?;

    Ok(StatusCode::OK)
}

#[utoipa::path(
    get,
    path = "/trips/{id}",
    params(
        ("id" = Uuid, Path, description = "Trips id")
    ),
    responses(
        (status = 200, description = "Trip found", body = Trip),
        (status = 404, description = "Trips not found")
    )
)]
pub async fn get_trip_by_id_handler(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> Result<Json<Trip>, (StatusCode, String)> {
    match state.trip_service.get_trip(id).await {
        Ok(Some(trip)) => Ok(Json(trip)),
        Ok(None) => Err((StatusCode::NOT_FOUND, "Trip not found".to_string())),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e)),
    }
}

#[utoipa::path(
    delete,
    path = "/trips/{id}",
    params(
        ("id" = Uuid, Path, description = "Trip id")
    ),
    responses(
        (status = 204, description = "Trip deleted successfully"),
        (status = 404, description = "Trip not found")
    )
)]
pub async fn delete_trip_handler(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, (StatusCode, String)> {
    state
        .trip_service
        .delete_trip(id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    Ok(StatusCode::NO_CONTENT)
}
