use axum::{
    extract::{Query, State},
    response::{IntoResponse, Redirect},
    Json,
};

use crate::state::AppState;

use super::{
    dto::{
        RegisterRequest, RegisterResponse, ResendVerificationEmailRequest,
        ResendVerificationEmailResponse, VerifyEmailQuery,
    },
    service::{AuthError, AuthService},
};

pub async fn register(
    State(state): State<AppState>,
    Json(input): Json<RegisterRequest>,
) -> Result<Json<RegisterResponse>, AuthError> {
    let result = AuthService::register(&state, input).await?;
    Ok(Json(result))
}

pub async fn resend_verification_email(
    State(state): State<AppState>,
    Json(input): Json<ResendVerificationEmailRequest>,
) -> Result<Json<ResendVerificationEmailResponse>, AuthError> {
    let result = AuthService::resend_verification_email(&state, input).await?;
    Ok(Json(result))
}

pub async fn verify_email(
    State(state): State<AppState>,
    Query(query): Query<VerifyEmailQuery>,
) -> Result<impl IntoResponse, AuthError> {
    let redirect_to = AuthService::verify_email(&state, query).await?;
    Ok(Redirect::to(&redirect_to))
}
