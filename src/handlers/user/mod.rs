use axum::{extract::{State, Extension}, Json};
use serde_json::{json, Value};

use crate::models::user::{CreateUserPayload, UserRole};
use crate::models::auth::Claims;
use crate::AppError;
use crate::AppState;

pub async fn create_user(
    State(app_state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(payload): Json<CreateUserPayload>,
) -> Result<Json<Value>, AppError> {
    if claims.role != UserRole::Admin {
        return Err(AppError::InvalidCredentials);
    }

    let new_user = app_state.user_repository.create_user(payload.username, payload.password, payload.role).await?;

    Ok(Json(json!({
        "message": format!("Pengguna '{}' dengan peran {:?} berhasil dibuat.", new_user.username, new_user.role),
        "user_id": new_user.id,
    })))
}
