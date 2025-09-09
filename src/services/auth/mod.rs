use std::sync::Arc;
use crate::models::auth::{Claims, LoginPayload};
use crate::repositories::user::UserRepository;
use crate::AppError;

pub struct AuthService {
    user_repository: Arc<UserRepository>,
    pub jwt_secret: Vec<u8>,
}

impl AuthService {
    pub fn new(user_repository: Arc<UserRepository>, jwt_secret: String) -> Self {
        AuthService {
            user_repository,
            jwt_secret: jwt_secret.into_bytes(),
        }
    }

    pub async fn authenticate(&self, payload: LoginPayload) -> Result<String, AppError> {
        let user = self.user_repository.find_by_username(&payload.username).await?;

        if !self.user_repository.verify_password(&user, &payload.password).await? {
            return Err(AppError::InvalidCredentials);
        }

        let token = Claims::new(user.username, user.role, &self.jwt_secret)
            .map_err(|_| AppError::InternalServerError)?;

        Ok(token)
    }
}