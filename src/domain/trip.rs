use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, FromRow, Clone, ToSchema)]
pub struct Trip {
    #[schema(value_type=String)]
    pub id: Uuid,
    pub name: String,
    pub description: String,
}

#[derive(Deserialize, ToSchema)]
pub struct CreateTripDto {
    pub name: String,
    pub description: String,
}

#[derive(Deserialize, ToSchema)]
pub struct UpdateTripDto {
    pub name: Option<String>,
    pub description: Option<String>,
}
