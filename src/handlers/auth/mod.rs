use axum::{extract::{State, Extension}, Json};
use serde_json::{json, Value};

use crate::models::auth::{LoginPayload, Claims};
use crate::AppError;
use crate::AppState;

pub async fn login(
    State(app_state): State<AppState>,
    Json(payload): Json<LoginPayload>,
) -> Result<Json<Value>, AppError> {
    let token = app_state.auth_service.authenticate(payload).await?;

    Ok(Json(json!({
        "token": token,
    })))
}

pub async fn protected_route(
    Extension(claims): Extension<Claims>,
) -> Result<Json<Value>, AppError> {
    Ok(Json(json!({
        "message": format!("Selamat datang, {}! Anda adalah pengguna dengan peran {:?}.", claims.sub, claims.role),
        "claims": claims,
    })))
}
