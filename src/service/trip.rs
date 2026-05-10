use std::sync::Arc;

use uuid::Uuid;

use crate::{
    domain::{CreateTripDto, Trip, UpdateTripDto},
    repository::trip::TripRepository,
};

pub struct TripService {
    repo: Arc<dyn TripRepository>,
}

impl TripService {
    pub fn new(repo: Arc<dyn TripRepository>) -> Self {
        Self { repo }
    }

    pub async fn create_trip(&self, data: CreateTripDto) -> Result<Trip, String> {
        let trip_id = Uuid::new_v4();
        self.repo
            .create_trip(trip_id, data)
            .await
            .map_err(|e| e.to_string())
    }

    pub async fn get_trip(&self, id: Uuid) -> Result<Option<Trip>, String> {
        self.repo.find_by_id(id).await.map_err(|e| e.to_string())
    }

    pub async fn update_trip(&self, id: Uuid, data: UpdateTripDto) -> Result<Trip, String> {
        self.repo
            .update_trip(id, data.name, data.description)
            .await
            .map_err(|e| e.to_string())
    }

    pub async fn delete_trip(&self, id: Uuid) -> Result<(), String> {
        self.repo.delete_trip(id).await.map_err(|e| e.to_string())
    }
}
