use crate::domain::{AuthResponse, CreateUserDto, LoginDto, UpdateUserDto, User};
use crate::repository::user::UserRepository;
use crate::utils::jwt;
use crate::utils::security;
use chrono::Utc;
use std::sync::Arc;
use uuid::Uuid;

pub struct UserService {
    repo: Arc<dyn UserRepository>,
}

impl UserService {
    // DI, takoy DI v rust
    // init user repository
    pub fn new(repo: Arc<dyn UserRepository>) -> Self {
        Self { repo }
    }

    pub async fn register_user(&self, data: CreateUserDto) -> Result<User, String> {
        let user_id = Uuid::new_v4();
        let hashed_password = security::hash_password(&data.password)?;

        self.repo
            .create(user_id, data, hashed_password)
            .await
            .map_err(|e| e.to_string())
    }

    pub async fn update_user(&self, id: Uuid, data: UpdateUserDto) -> Result<User, String> {
        if let Some(ref email) = data.email {
            if let Some(existing) = self
                .repo
                .find_by_email(email)
                .await
                .map_err(|e| e.to_string())?
            {
                if existing.id != id {
                    // TODO: rework ALL exceptions by layers
                    return Err("Email already taken".to_string());
                }
            }
        }

        self.repo
            .update(id, data.username, data.email)
            .await
            .map_err(|e| e.to_string())
    }

    pub async fn delete_user(&self, id: Uuid) -> Result<(), String> {
        self.repo.delete(id).await.map_err(|e| e.to_string())
    }

    pub async fn get_user_by_id(&self, id: Uuid) -> Result<Option<User>, String> {
        self.repo.find_by_id(id).await.map_err(|e| e.to_string())
    }
    pub async fn get_user_by_email(&self, email: &str) -> Result<Option<User>, String> {
        self.repo
            .find_by_email(email)
            .await
            .map_err(|e| e.to_string())
    }

    pub async fn login(&self, data: LoginDto, jwt_secret: &str) -> Result<AuthResponse, String> {
        let user_option = self
            .repo
            .find_by_email(&data.email)
            .await
            .map_err(|e| e.to_string())?;

        let user = user_option.ok_or_else(|| "user not found".to_string())?;

        if !security::verify_password(&data.password, &user.password_hash) {
            return Err("Invalid password".to_string());
        }

        let access_token = jwt::create_jwt(&user.id.to_string(), jwt_secret)?;
        let refresh_token = jwt::generate_refresh_token();
        let expires_at = Utc::now() + chrono::Duration::days(7);

        self.repo
            .save_refresh_token(user.id, &refresh_token, expires_at)
            .await
            .map_err(|e| e.to_string())?;

        Ok(AuthResponse {
            access_token,
            refresh_token,
            user: user.clone(),
        })
    }
}
