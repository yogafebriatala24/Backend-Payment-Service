use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

#[derive(Debug)]
pub enum AppError {
    InvalidCredentials,
    MissingToken,
    InvalidToken,
    InternalServerError,
    InternalServerErrorWithMsg(String),
    UserNotFound,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            AppError::InvalidCredentials => (StatusCode::UNAUTHORIZED, "Kredensial tidak valid".to_string()),
            AppError::MissingToken => (StatusCode::BAD_REQUEST, "Token otentikasi tidak ditemukan".to_string()),
            AppError::InvalidToken => (StatusCode::UNAUTHORIZED, "Token otentikasi tidak valid".to_string()),
            AppError::InternalServerError => (StatusCode::INTERNAL_SERVER_ERROR, "Kesalahan server internal".to_string()),
            AppError::InternalServerErrorWithMsg(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
            AppError::UserNotFound => (StatusCode::NOT_FOUND, "Pengguna tidak ditemukan".to_string()),
        };

        let body = Json(json!({
            "error": error_message,
        }));

        (status, body).into_response()
    }
}