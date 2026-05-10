use sqlx::PgPool;

use crate::config::Config;
use crate::repository::trip::PostgresTripRepositoty;
use crate::repository::user::PostgresUserRepository;
use crate::service::trip::TripService;
use crate::service::user::UserService;

use std::sync::Arc;

pub struct AppState {
    pub user_service: Arc<UserService>,
    pub trip_service: Arc<TripService>,
    pub config: Config,
}

impl AppState {
    pub fn new(config: Config, pool: PgPool) -> Self {
        let user_repo = Arc::new(PostgresUserRepository { pool: pool.clone() });
        let trip_repo = Arc::new(PostgresTripRepositoty { pool: pool.clone() });
        let user_service = Arc::new(UserService::new(user_repo));
        let trip_service = Arc::new(TripService::new(trip_repo));

        Self {
            user_service,
            trip_service,
            config,
        }
    }
}
