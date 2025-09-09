use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use argon2::{Argon2, PasswordHasher, PasswordVerifier};
use argon2::password_hash::{rand_core::OsRng, PasswordHash, SaltString};

use crate::models::user::{User, UserRole};
use crate::AppError;

pub struct UserRepository {
    users: Arc<Mutex<HashMap<String, User>>>,
}

impl UserRepository {
    pub async fn new() -> Self {
        let mut users = HashMap::new();
        let argon2 = Argon2::default();
        let salt = SaltString::generate(&mut OsRng);
        let password_hash = argon2.hash_password("admin123".as_bytes(), &salt)
            .unwrap()
            .to_string();
        users.insert(
            "admin".to_string(),
            User {
                id: "1".to_string(),
                username: "admin".to_string(),
                password_hash,
                role: UserRole::Admin,
            },
        );
        let salt = SaltString::generate(&mut OsRng);
        let password_hash = argon2.hash_password("user123".as_bytes(), &salt)
            .unwrap()
            .to_string();
        users.insert(
            "user".to_string(),
            User {
                id: "2".to_string(),
                username: "user".to_string(),
                password_hash,
                role: UserRole::User,
            },
        );

        UserRepository {
            users: Arc::new(Mutex::new(users)),
        }
    }

    pub async fn find_by_username(&self, username: &str) -> Result<User, AppError> {
        let users = self.users.lock().await;
        users.get(username).cloned().ok_or(AppError::UserNotFound)
    }

    pub async fn verify_password(&self, user: &User, password: &str) -> Result<bool, AppError> {
        let parsed_hash = PasswordHash::new(&user.password_hash)
            .map_err(|_| AppError::InternalServerError)?;

        Ok(Argon2::default().verify_password(password.as_bytes(), &parsed_hash).is_ok())
    }

    pub async fn create_user(&self, username: String, password: String, role: UserRole) -> Result<User, AppError> {
        let mut users = self.users.lock().await;

        if users.contains_key(&username) {
            return Err(AppError::InternalServerError);
        }

        let argon2 = Argon2::default();
        let salt = SaltString::generate(&mut OsRng);
        let password_hash = argon2.hash_password(password.as_bytes(), &salt)
            .map_err(|_| AppError::InternalServerError)?
            .to_string();

        let new_user = User {
            id: (users.len() + 1).to_string(), 
            username: username.clone(),
            password_hash,
            role,
        };

        users.insert(username, new_user.clone());
        Ok(new_user)
    }
}