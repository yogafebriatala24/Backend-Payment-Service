mod models;
mod repositories;
mod services;
mod handlers;
mod error;
mod middleware;

use std::sync::Arc;
use axum::{routing::{post, get}, Router};
use dotenvy::dotenv;
use axum::middleware::from_fn_with_state;

use repositories::user::UserRepository;
use repositories::payment::InMemoryPaymentRepository;
use services::auth::AuthService;
use services::payment::PaymentService;
use handlers::auth::{login, protected_route};
use handlers::user::create_user;
use handlers::payment::{create_payment_handler, get_user_payments_handler, get_all_payments_handler};
use error::AppError;

#[derive(Clone)]
pub struct AppState {
    pub user_repository: Arc<UserRepository>,
    pub auth_service: Arc<AuthService>,
    pub payment_service: Arc<PaymentService>,
}

#[tokio::main]
async fn main() -> Result<(), AppError> {
    dotenv().ok(); 

    let jwt_secret = std::env::var("JWT_SECRET")
        .expect("JWT_SECRET must be set in .env file");

    let user_repository: Arc<UserRepository> = Arc::new(UserRepository::new().await);
    let auth_service: Arc<AuthService> = Arc::new(AuthService::new(user_repository.clone(), jwt_secret));
    let payment_repository = Arc::new(InMemoryPaymentRepository::new());
    let payment_service: Arc<PaymentService> = Arc::new(PaymentService::new(payment_repository.clone()));

    let app_state = AppState {
        user_repository: user_repository.clone(),
        auth_service: auth_service.clone(),
        payment_service: payment_service.clone(),
    };

    let protected_routes = Router::new()
        .route("/protected", get(protected_route))
        .route("/users", post(create_user)) 
        .route("/payments", post(create_payment_handler))
        .route("/payments/user/{user_id}", get(get_user_payments_handler))
        .route("/payments/all", get(get_all_payments_handler))
        .route_layer(from_fn_with_state(app_state.auth_service.clone(), middleware::auth_middleware));

    let app = Router::new()
        .route("/login", post(login)) 
        .merge(protected_routes) 
        .with_state(app_state);

    let addr: std::net::SocketAddr = "0.0.0.0:3000".parse().unwrap();
    println!("Server berjalan di {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await
        .map_err(|_| AppError::InternalServerError)?;
    axum::serve(listener, app)
        .await
        .map_err(|_| AppError::InternalServerError)?;

    Ok(())
}