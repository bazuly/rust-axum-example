use sqlx::PgPool;

use crate::config::Config;
use crate::repository::user::PostgresUserRepository;
use crate::service::user::UserService;
// use axum::extract::FromRef;

use std::sync::Arc;

pub struct AppState {
    pub user_service: Arc<UserService>,
    pub config: Config,
}

impl AppState {
    pub fn new(config: Config, pool: PgPool) -> Self {
        let user_repo = Arc::new(PostgresUserRepository { pool });
        let user_service = Arc::new(UserService::new(user_repo));

        Self {
            user_service,
            config,
        }
    }
}

// impl FromRef<Arc<AppState>> for Arc<AppState> {
//     fn from_ref(state: &Arc<AppState>) -> Self {
//         state.clone()
//     }
// }
