use crate::domain::CreateUserDto;
use crate::repository::user::{PostgresUserRepository, UserRepository};
use sqlx::postgres::PgPoolOptions;
use uuid::Uuid;

#[tokio::test]
async fn test_repo_create_and_find_user() {
    let db_url = "postgres://user:password@localhost:5432/rust_db";
    let pool = PgPoolOptions::new()
        .connect(db_url)
        .await
        .expect("Faile to connect to test DB");

    let repo = PostgresUserRepository { pool };

    let user_id = Uuid::new_v4();
    let dto = CreateUserDto {
        username: "test_user".into(),
        email: "test@example.com".into(),
        password: "test_password".into(),
    };

    let hash = "fake_hash".to_string();
    let created_user = repo
        .create(user_id, dto, hash)
        .await
        .expect("Faile to create user");

    assert_eq!(created_user.id, user_id);
    assert_eq!(created_user.email, "test@example.com");

    let found_user = repo
        .find_by_id(user_id)
        .await
        .expect("Failed to find user")
        .unwrap();
    assert_eq!(found_user.username, "test_user");
}
