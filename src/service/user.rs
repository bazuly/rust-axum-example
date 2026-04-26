use crate::domain::{CreateUserDto, User};
use crate::repository::user::UserRepository;
use std::sync::Arc;

pub struct UserService {
    repo: Arc<dyn UserRepository>,
}

impl UserService {
    pub fn new(repo: Arc<dyn UserRepository>) -> Self {
        Self { repo }
    }

    pub async fn register_user(&self, data: CreateUserDto) -> Result<User, String> {
        self.repo.create(data).await.map_err(|e| e.to_string())
    }
}
