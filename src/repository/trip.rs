use async_trait::async_trait;
use sqlx::PgPool;

use crate::domain::{CreateTripDto, Trip};
use uuid::Uuid;

#[async_trait]
pub trait TripRepository: Send + Sync {
    async fn create_trip(&self, id: Uuid, trip_data: CreateTripDto) -> Result<Trip, sqlx::Error>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Trip>, sqlx::Error>;
    async fn delete_trip(&self, id: Uuid) -> Result<(), sqlx::Error>;
    async fn update_trip(
        &self,
        id: Uuid,
        name: Option<String>,
        description: Option<String>,
    ) -> Result<Trip, sqlx::Error>;
}

pub struct PostgresTripRepositoty {
    pub pool: PgPool,
}

#[async_trait]
impl TripRepository for PostgresTripRepositoty {
    async fn create_trip(&self, id: Uuid, trip: CreateTripDto) -> Result<Trip, sqlx::Error> {
        sqlx::query_as(
            "INSERT INTO trips (id, name, description) VALUES ($1, $2, $3) RETURNING id, name, description",
        ).bind(id).bind(trip.name).bind(trip.description).fetch_one(&self.pool).await
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Trip>, sqlx::Error> {
        sqlx::query_as("SELECT id, name, description FROM trips WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
    }

    async fn delete_trip(&self, id: Uuid) -> Result<(), sqlx::Error> {
        sqlx::query("DELETE FROM trips WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    async fn update_trip(
        &self,
        id: Uuid,
        name: Option<String>,
        description: Option<String>,
    ) -> Result<Trip, sqlx::Error> {
        sqlx::query_as::<_, Trip>(
            "UPDATE users
                 SET name = COALESCE($1, name),
                     description = COALESCE($2, description)
                 WHERE id = $3
                 RETURNING id, name, description",
        )
        .bind(name)
        .bind(description)
        .bind(id)
        .fetch_one(&self.pool)
        .await
    }
}
