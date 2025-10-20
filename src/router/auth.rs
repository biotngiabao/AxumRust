use crate::AppState;
use crate::dtos::request;
use crate::dtos::response;
use crate::dtos::response::ApiResponse;
use crate::models::user::User;
use axum::{
    Json, Router,
    extract::{Path, State},
    routing::{delete, get, patch, post},
};
use std::sync::Arc;
use validator::Validate;

pub fn users_router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
}

async fn register(
    State(state): State<Arc<AppState>>,
    Json(dto): Json<request::UserRegisterDto>,
) -> ApiResponse<User> {
    dto.validate()
        .map_err(|e| ApiResponse::error(&e.to_string(), 42));

    return ApiResponse::ok(
        "",
        User {
            id: "fasdf-asdf-asdf-asdf-asdfasdfasdf".parse().unwrap(),
            username: dto.username,
            email: dto.email,
            is_verified: false,
            verified_token: Some("verification_token".to_string()),
            password_hash: "hashed_password".to_string(),
            role: crate::models::user::UserRole::Admin,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        },
    );
}

async fn login() {}
