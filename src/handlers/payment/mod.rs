use axum::{Json, response::IntoResponse};
use serde::{Deserialize, Serialize};
use axum::http::StatusCode;
use axum::extract::{State, Path, Extension};

use crate::models::payment::{NewPayment};
use crate::error::AppError;
use crate::AppState;
use crate::models::auth::Claims;
use crate::models::user::UserRole;

#[derive(Debug, Serialize, Deserialize)]
pub struct CreatePaymentRequest {
    pub amount: f64,
    pub currency: String,
}

pub async fn create_payment_handler(
    State(app_state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(request): Json<CreatePaymentRequest>,
) -> Result<impl IntoResponse, AppError> {
    let new_payment = NewPayment {
        user_id: claims.sub, // User ID from authenticated claims
        amount: request.amount,
        currency: request.currency,
    };

    let payment = app_state.payment_service.create_payment(new_payment)
        .map_err(|e| AppError::InternalServerErrorWithMsg(e))?;

    Ok((StatusCode::CREATED, Json(payment)))
}

pub async fn get_user_payments_handler(
    State(app_state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(user_id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    // Ensure the requested user_id matches the authenticated user's ID
    if claims.sub != user_id {
        return Err(AppError::InvalidCredentials);
    }

    let payments = app_state.payment_service.get_payments_by_user_id(&user_id)
        .map_err(|e| AppError::InternalServerErrorWithMsg(e))?;

    Ok((StatusCode::OK, Json(payments)))
}

pub async fn get_all_payments_handler(
    State(app_state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Result<impl IntoResponse, AppError> {
    // Ensure the authenticated user is an admin
    if claims.role != UserRole::Admin {
        return Err(AppError::InvalidCredentials);
    }

    let payments = app_state.payment_service.get_all_payments()
        .map_err(|e| AppError::InternalServerErrorWithMsg(e))?;

    Ok((StatusCode::OK, Json(payments)))
}