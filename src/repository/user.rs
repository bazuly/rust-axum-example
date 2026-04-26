use crate::domain::{CreateUserDto, User};
use async_trait::async_trait;
use sqlx::PgPool;

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn create(&self, user: CreateUserDto) -> Result<User, sqlx::Error>;
}

pub struct PostgresUserRepository {
    pub pool: PgPool,
}

#[async_trait]
impl UserRepository for PostgresUserRepository {
    async fn create(&self, user: CreateUserDto) -> Result<User, sqlx::Error> {
        sqlx::query_as!(
            User,
            "INSERT INTO users (username, email) VALUES ($1, $2) RETURNING id, username, email",
            user.username,
            user.email,
        )
        .fetch_one(&self.pool)
        .await
    }
}
