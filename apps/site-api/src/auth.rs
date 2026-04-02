use std::{collections::HashMap, sync::Arc};

use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use rand_core::OsRng;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use uuid::Uuid;

#[derive(Clone)]
pub struct AppState {
    users: Arc<RwLock<HashMap<String, UserRecord>>>,
}

#[derive(Clone)]
struct UserRecord {
    user_id: String,
    email: String,
    display_name: String,
    password_hash: String,
}

impl AppState {
    pub fn with_demo_user() -> Self {
        let mut users = HashMap::new();

        let email = "demo@example.com".to_string();
        let password = b"demo12345";

        let salt = SaltString::generate(&mut OsRng);
        let password_hash = Argon2::default()
            .hash_password(password, &salt)
            .expect("failed to hash seeded demo password")
            .to_string();

        users.insert(
            email.clone(),
            UserRecord {
                user_id: Uuid::new_v4().to_string(),
                email,
                display_name: "Demo User".to_string(),
                password_hash,
            },
        );

        Self {
            users: Arc::new(RwLock::new(users)),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct SessionInfo {
    pub user_id: String,
    pub email: String,
    pub display_name: String,
}

#[derive(Debug)]
pub enum AuthError {
    Unauthorized,
    BadRequest(String),
    Internal,
}

impl IntoResponse for AuthError {
    fn into_response(self) -> Response {
        match self {
            AuthError::Unauthorized => {
                (StatusCode::UNAUTHORIZED, "invalid credentials").into_response()
            }
            AuthError::BadRequest(message) => {
                (StatusCode::BAD_REQUEST, message).into_response()
            }
            AuthError::Internal => {
                (StatusCode::INTERNAL_SERVER_ERROR, "internal error").into_response()
            }
        }
    }
}

pub async fn health() -> &'static str {
    "ok"
}

pub async fn login(
    State(state): State<AppState>,
    Json(input): Json<LoginRequest>,
) -> Result<Json<SessionInfo>, AuthError> {
    let email = input.email.trim();
    let password = input.password.as_bytes();

    if email.is_empty() || password.is_empty() {
        return Err(AuthError::BadRequest(
            "email and password are required".to_string(),
        ));
    }

    let users = state.users.read().await;
    let user = users.get(email).ok_or(AuthError::Unauthorized)?;

    let parsed_hash =
        PasswordHash::new(&user.password_hash).map_err(|_| AuthError::Internal)?;

    Argon2::default()
        .verify_password(password, &parsed_hash)
        .map_err(|_| AuthError::Unauthorized)?;

    Ok(Json(SessionInfo {
        user_id: user.user_id.clone(),
        email: user.email.clone(),
        display_name: user.display_name.clone(),
    }))
}
