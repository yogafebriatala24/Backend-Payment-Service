use axum::{ 
    extract::{Request, State},
    middleware::Next,
    response::Response,
    http::header::AUTHORIZATION,
};
use std::sync::Arc;

use crate::{ 
    models::auth::Claims,
    services::auth::AuthService,
    AppError,
};

pub async fn auth_middleware(
    State(auth_service): State<Arc<AuthService>>,
    mut request: Request,
    next: Next,
) -> Result<Response, AppError> {
    let token = request
        .headers()
        .get(AUTHORIZATION)
        .and_then(|auth_header| auth_header.to_str().ok())
        .and_then(|auth_value| {
            if auth_value.starts_with("Bearer ") {
                Some(auth_value[7..].to_owned())
            } else {
                None
            }
        })
        .ok_or(AppError::MissingToken)?;

    let claims = Claims::verify(&token, &auth_service.jwt_secret)
        .map_err(|_| AppError::InvalidToken)?;
    request.extensions_mut().insert(claims);

    Ok(next.run(request).await)
}