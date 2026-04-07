use argon2::{
    password_hash::{rand_core::OsRng, PasswordHasher, SaltString},
    Argon2,
};
use base64ct::{Base64UrlUnpadded, Encoding};
use deadpool_postgres::PoolError;
use rand::RngCore;
use sha2::{Digest, Sha256};
use thiserror::Error;
use tokio_postgres::Error as PgError;
use uuid::Uuid;

use crate::{mail::mailer::MailerError, state::AppState};

use super::dto::{
    RegisterRequest, RegisterResponse, ResendVerificationEmailRequest,
    ResendVerificationEmailResponse, VerifyEmailQuery,
};

pub struct AuthService;

impl AuthService {
    pub async fn register(
        state: &AppState,
        input: RegisterRequest,
    ) -> Result<RegisterResponse, AuthError> {
        let email_original = input.email.trim();
        let email_normalized = normalize_email(email_original)
            .ok_or_else(|| AuthError::InvalidInput("Введите корректный email.".to_string()))?;

        validate_password(&input.password, state.password_min_length)?;

        let password_hash = hash_password(&input.password)?;

        let mut client = state.db_pool.get().await?;
        let tx = client.transaction().await?;

        let existing = tx
            .query_opt(
                "SELECT id, status FROM users WHERE email_normalized = $1",
                &[&email_normalized],
            )
            .await?;

        let user_id: Uuid = if let Some(row) = existing {
            let id: Uuid = row.get("id");
            let status: String = row.get("status");

            match status.as_str() {
                "active" => {
                    return Err(AuthError::Conflict(
                        "Аккаунт с такой электронной почтой уже существует.".to_string(),
                    ))
                }
                "pending_email_verification" => {
                    tx.execute(
                        "UPDATE users
                         SET password_hash = $2, updated_at = NOW()
                         WHERE id = $1",
                        &[&id, &password_hash],
                    )
                    .await?;

                    tx.execute(
                        "DELETE FROM email_verification_tokens
                         WHERE user_id = $1 AND used_at IS NULL",
                        &[&id],
                    )
                    .await?;

                    id
                }
                _ => {
                    return Err(AuthError::Conflict(
                        "Регистрация для этого аккаунта сейчас недоступна.".to_string(),
                    ))
                }
            }
        } else {
            let row = tx
                .query_one(
                    "INSERT INTO users (
                        email_original,
                        email_normalized,
                        password_hash,
                        status
                     )
                     VALUES ($1, $2, $3, 'pending_email_verification')
                     RETURNING id",
                    &[&email_original, &email_normalized, &password_hash],
                )
                .await?;

            row.get("id")
        };

        let raw_token = generate_verification_token();
        let token_hash = hash_token(&raw_token);

        tx.execute(
            "INSERT INTO email_verification_tokens (
                user_id,
                token_hash,
                expires_at
             )
             VALUES (
                $1,
                $2,
                NOW() + ($3 || ' hours')::interval
             )",
            &[&user_id, &token_hash, &state.verification_ttl_hours],
        )
        .await?;

        tx.commit().await?;

        let verify_url = build_verification_url(state, &raw_token);

        state
            .mailer
            .send_verification_email(&email_normalized, &verify_url)
            .await?;

        Ok(RegisterResponse {
            status: "verification_required".to_string(),
            delivery: "email_link".to_string(),
            masked_email: mask_email(&email_normalized),
        })
    }

    pub async fn resend_verification_email(
        state: &AppState,
        input: ResendVerificationEmailRequest,
    ) -> Result<ResendVerificationEmailResponse, AuthError> {
        let Some(email_normalized) = normalize_email(input.email.trim()) else {
            return Ok(ResendVerificationEmailResponse {
                status: "ok".to_string(),
            });
        };

        let mut client = state.db_pool.get().await?;
        let tx = client.transaction().await?;

        let pending_user = tx
            .query_opt(
                "SELECT id
                 FROM users
                 WHERE email_normalized = $1
                   AND status = 'pending_email_verification'
                   AND email_verified_at IS NULL",
                &[&email_normalized],
            )
            .await?;

        let Some(row) = pending_user else {
            tx.rollback().await?;
            return Ok(ResendVerificationEmailResponse {
                status: "ok".to_string(),
            });
        };

        let user_id: Uuid = row.get("id");

        tx.execute(
            "DELETE FROM email_verification_tokens
             WHERE user_id = $1 AND used_at IS NULL",
            &[&user_id],
        )
        .await?;

        let raw_token = generate_verification_token();
        let token_hash = hash_token(&raw_token);

        tx.execute(
            "INSERT INTO email_verification_tokens (
                user_id,
                token_hash,
                expires_at
             )
             VALUES (
                $1,
                $2,
                NOW() + ($3 || ' hours')::interval
             )",
            &[&user_id, &token_hash, &state.verification_ttl_hours],
        )
        .await?;

        tx.commit().await?;

        let verify_url = build_verification_url(state, &raw_token);

        state
            .mailer
            .send_verification_email(&email_normalized, &verify_url)
            .await?;

        Ok(ResendVerificationEmailResponse {
            status: "ok".to_string(),
        })
    }

    pub async fn verify_email(
        state: &AppState,
        query: VerifyEmailQuery,
    ) -> Result<String, AuthError> {
        let token_hash = hash_token(&query.token);

        let mut client = state.db_pool.get().await?;
        let tx = client.transaction().await?;

        let row = tx
            .query_opt(
                "SELECT evt.user_id
                 FROM email_verification_tokens evt
                 JOIN users u ON u.id = evt.user_id
                 WHERE evt.token_hash = $1
                   AND evt.used_at IS NULL
                   AND evt.expires_at > NOW()
                   AND u.status = 'pending_email_verification'
                 FOR UPDATE",
                &[&token_hash],
            )
            .await?;

        let Some(row) = row else {
            tx.rollback().await?;
            return Ok(build_frontend_result_url(state, "invalid_or_expired"));
        };

        let user_id: Uuid = row.get("user_id");

        tx.execute(
            "UPDATE email_verification_tokens
             SET used_at = NOW()
             WHERE token_hash = $1",
            &[&token_hash],
        )
        .await?;

        tx.execute(
            "UPDATE users
             SET email_verified_at = NOW(),
                 status = 'active',
                 updated_at = NOW()
             WHERE id = $1",
            &[&user_id],
        )
        .await?;

        tx.commit().await?;

        Ok(build_frontend_result_url(state, "success"))
    }
}

#[derive(Debug, Error)]
pub enum AuthError {
    #[error("{0}")]
    InvalidInput(String),
    #[error("{0}")]
    Conflict(String),
    #[error("internal database pool error")]
    Pool(#[from] PoolError),
    #[error("internal database error")]
    Database(#[from] PgError),
    #[error("failed to send email")]
    Mailer(#[from] MailerError),
}

impl axum::response::IntoResponse for AuthError {
    fn into_response(self) -> axum::response::Response {
        use axum::{http::StatusCode, response::IntoResponse};

        match self {
            AuthError::InvalidInput(message) => (StatusCode::BAD_REQUEST, message).into_response(),
            AuthError::Conflict(message) => (StatusCode::CONFLICT, message).into_response(),
            AuthError::Pool(_) | AuthError::Database(_) | AuthError::Mailer(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Внутренняя ошибка сервера.".to_string(),
            )
                .into_response(),
        }
    }
}

fn normalize_email(raw: &str) -> Option<String> {
    let email = raw.trim().to_lowercase();

    if email.is_empty() || !email.contains('@') {
        return None;
    }

    Some(email)
}

fn validate_password(password: &str, min_length: usize) -> Result<(), AuthError> {
    if password.is_empty() {
        return Err(AuthError::InvalidInput("Введите пароль.".to_string()));
    }

    if password.chars().count() < min_length {
        return Err(AuthError::InvalidInput(format!(
            "Пароль должен содержать не менее {min_length} символов."
        )));
    }

    if password.chars().count() > 128 {
        return Err(AuthError::InvalidInput(
            "Пароль слишком длинный.".to_string(),
        ));
    }

    Ok(())
}

fn hash_password(password: &str) -> Result<String, AuthError> {
    let salt = SaltString::generate(&mut OsRng);

    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|_| AuthError::InvalidInput("Не удалось обработать пароль.".to_string()))
}

fn generate_verification_token() -> String {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    Base64UrlUnpadded::encode_string(&bytes)
}

fn hash_token(raw_token: &str) -> String {
    let digest = Sha256::digest(raw_token.as_bytes());
    hex::encode(digest)
}

fn build_verification_url(state: &AppState, raw_token: &str) -> String {
    let base = state.public_backend_base_url.trim_end_matches('/');
    let token = urlencoding::encode(raw_token);

    format!("{base}/api/auth/verify-email?token={token}")
}

fn build_frontend_result_url(state: &AppState, status: &str) -> String {
    let base = state.public_frontend_base_url.trim_end_matches('/');
    format!("{base}/auth/verified?status={status}")
}

fn mask_email(email: &str) -> String {
    let mut parts = email.split('@');
    let local = parts.next().unwrap_or_default();
    let domain = parts.next().unwrap_or_default();

    if local.len() <= 1 {
        return format!("*@{domain}");
    }

    let first = local.chars().next().unwrap_or('*');
    format!("{first}***@{domain}")
}
