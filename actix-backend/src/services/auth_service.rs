use bcrypt::{hash, verify, DEFAULT_COST};
use chrono::{Duration, Utc};
use jsonwebtoken::{EncodingKey, Header};
use log::{info, warn};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::{ApiError, Result};
use crate::middleware::auth::TokenClaims;
use crate::models::db::User;
use crate::models::UserRole;

#[derive(Clone)]
pub struct AuthService {
    db: PgPool,
    jwt_secret: String,
    jwt_ttl_secs: i64,
}

impl AuthService {
    pub fn new(db: PgPool, jwt_secret: String, jwt_ttl_secs: i64) -> Self {
        Self {
            db,
            jwt_secret,
            jwt_ttl_secs,
        }
    }

    pub async fn register_user(
        &self,
        email: &str,
        password: &str,
        name: &str,
        phone: &str,
        role: UserRole,
    ) -> Result<(User, String)> {
        let email = normalize_email(email);
        let phone = normalize_phone(phone);
        validate_email(&email)?;
        validate_phone(&phone)?;
        validate_password(password)?;
        if name.trim().is_empty() {
            return Err(ApiError::ValidationError("name is required".to_string()));
        }

        let exists = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(1) FROM users WHERE (email = $1 OR phone = $2) AND deleted_at IS NULL",
        )
        .bind(&email)
        .bind(&phone)
        .fetch_one(&self.db)
        .await
        .map_err(|err| ApiError::DatabaseError(err.to_string()))?;
        if exists > 0 {
            return Err(ApiError::UserExists);
        }

        let password_hash =
            hash(password, DEFAULT_COST).map_err(|_| ApiError::InternalServerError)?;

        let user = sqlx::query_as::<_, User>(
            "INSERT INTO users (name, email, phone, password_hash, role, email_verified, phone_verified)
             VALUES ($1, $2, $3, $4, $5, false, false)
             RETURNING id, name, email, phone, password_hash, role, email_verified, phone_verified, created_at, updated_at, deleted_at",
        )
        .bind(name.trim())
        .bind(&email)
        .bind(&phone)
        .bind(&password_hash)
        .bind(role.clone())
        .fetch_one(&self.db)
        .await
        .map_err(|err| ApiError::DatabaseError(err.to_string()))?;

        let token = self.generate_token(&user)?;
        info!("user registered: {} ({})", user.email, role.as_str());
        Ok((user, token))
    }

    pub async fn authenticate(
        &self,
        email: &str,
        password: &str,
        role: UserRole,
    ) -> Result<(User, String)> {
        let email = normalize_email(email);
        validate_email(&email)?;

        let user = sqlx::query_as::<_, User>(
            "SELECT id, name, email, phone, password_hash, role, email_verified, phone_verified, created_at, updated_at, deleted_at
             FROM users
             WHERE email = $1 AND role = $2 AND deleted_at IS NULL",
        )
        .bind(&email)
        .bind(role.clone())
        .fetch_optional(&self.db)
        .await
        .map_err(|err| ApiError::DatabaseError(err.to_string()))?
        .ok_or(ApiError::InvalidCredentials)?;

        let verified = verify(password, &user.password_hash)
            .map_err(|_| ApiError::InternalServerError)?;
        if !verified {
            warn!("invalid credentials for {}", email);
            return Err(ApiError::InvalidCredentials);
        }

        let token = self.generate_token(&user)?;
        Ok((user, token))
    }

    pub fn generate_token(&self, user: &User) -> Result<String> {
        let now = Utc::now().timestamp();
        let claims = TokenClaims {
            sub: user.id,
            email: user.email.clone(),
            role: user.role.clone(),
            iat: now,
            exp: now + self.jwt_ttl_secs,
        };
        jsonwebtoken::encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.jwt_secret.as_bytes()),
        )
        .map_err(|_| ApiError::InternalServerError)
    }

    pub async fn change_password(
        &self,
        user_id: Uuid,
        current_password: &str,
        new_password: &str,
    ) -> Result<()> {
        validate_password(new_password)?;
        let user = sqlx::query_as::<_, User>(
            "SELECT id, name, email, phone, password_hash, role, email_verified, phone_verified, created_at, updated_at, deleted_at
             FROM users WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(user_id)
        .fetch_optional(&self.db)
        .await
        .map_err(|err| ApiError::DatabaseError(err.to_string()))?
        .ok_or(ApiError::UserNotFound)?;

        let verified =
            verify(current_password, &user.password_hash).map_err(|_| ApiError::InternalServerError)?;
        if !verified {
            return Err(ApiError::InvalidCredentials);
        }

        let password_hash =
            hash(new_password, DEFAULT_COST).map_err(|_| ApiError::InternalServerError)?;
        sqlx::query("UPDATE users SET password_hash = $1, updated_at = NOW() WHERE id = $2")
            .bind(&password_hash)
            .bind(user.id)
            .execute(&self.db)
            .await
            .map_err(|err| ApiError::DatabaseError(err.to_string()))?;
        Ok(())
    }

    pub async fn request_password_reset(&self, email: &str) -> Result<String> {
        let email = normalize_email(email);
        validate_email(&email)?;

        let user = sqlx::query_as::<_, User>(
            "SELECT id, name, email, phone, password_hash, role, email_verified, phone_verified, created_at, updated_at, deleted_at
             FROM users WHERE email = $1 AND deleted_at IS NULL",
        )
        .bind(&email)
        .fetch_optional(&self.db)
        .await
        .map_err(|err| ApiError::DatabaseError(err.to_string()))?
        .ok_or(ApiError::UserNotFound)?;

        let token = Uuid::new_v4().to_string();
        let expires_at = Utc::now() + Duration::minutes(15);
        sqlx::query(
            "INSERT INTO password_reset_tokens (user_id, token, expires_at)
             VALUES ($1, $2, $3)",
        )
        .bind(user.id)
        .bind(&token)
        .bind(expires_at)
        .execute(&self.db)
        .await
        .map_err(|err| ApiError::DatabaseError(err.to_string()))?;

        info!("password reset requested for {}", email);
        Ok(token)
    }

    pub async fn reset_password(&self, token: &str, new_password: &str) -> Result<()> {
        validate_password(new_password)?;
        let row = sqlx::query_as::<_, (Uuid,)>(
            "SELECT user_id FROM password_reset_tokens
             WHERE token = $1 AND used_at IS NULL AND expires_at > NOW()",
        )
        .bind(token)
        .fetch_optional(&self.db)
        .await
        .map_err(|err| ApiError::DatabaseError(err.to_string()))?
        .ok_or(ApiError::InvalidToken)?;

        let password_hash =
            hash(new_password, DEFAULT_COST).map_err(|_| ApiError::InternalServerError)?;
        sqlx::query("UPDATE users SET password_hash = $1, updated_at = NOW() WHERE id = $2")
            .bind(&password_hash)
            .bind(row.0)
            .execute(&self.db)
            .await
            .map_err(|err| ApiError::DatabaseError(err.to_string()))?;
        sqlx::query(
            "UPDATE password_reset_tokens SET used_at = NOW() WHERE token = $1",
        )
        .bind(token)
        .execute(&self.db)
        .await
        .map_err(|err| ApiError::DatabaseError(err.to_string()))?;
        Ok(())
    }

    #[allow(dead_code)]
    pub async fn verify_email(&self, user_id: Uuid, code: &str) -> Result<()> {
        let row = sqlx::query_as::<_, (Uuid,)>(
            "SELECT user_id FROM email_verification_codes
             WHERE user_id = $1 AND code = $2 AND verified_at IS NULL AND expires_at > NOW()",
        )
        .bind(user_id)
        .bind(code)
        .fetch_optional(&self.db)
        .await
        .map_err(|err| ApiError::DatabaseError(err.to_string()))?
        .ok_or(ApiError::InvalidVerificationCode)?;

        sqlx::query("UPDATE users SET email_verified = true, updated_at = NOW() WHERE id = $1")
            .bind(row.0)
            .execute(&self.db)
            .await
            .map_err(|err| ApiError::DatabaseError(err.to_string()))?;
        sqlx::query(
            "UPDATE email_verification_codes SET verified_at = NOW() WHERE user_id = $1 AND code = $2",
        )
        .bind(user_id)
        .bind(code)
        .execute(&self.db)
        .await
        .map_err(|err| ApiError::DatabaseError(err.to_string()))?;
        Ok(())
    }
}

fn normalize_email(email: &str) -> String {
    email.trim().to_lowercase()
}

fn normalize_phone(phone: &str) -> String {
    let trimmed = phone.trim();
    let mut normalized = String::new();
    for (idx, ch) in trimmed.chars().enumerate() {
        if ch.is_ascii_digit() {
            normalized.push(ch);
        } else if ch == '+' && idx == 0 {
            normalized.push(ch);
        }
    }
    normalized
}

fn validate_email(email: &str) -> Result<()> {
    let parts: Vec<&str> = email.split('@').collect();
    if parts.len() != 2 || parts[0].is_empty() || parts[1].is_empty() || !parts[1].contains('.') {
        return Err(ApiError::InvalidEmail);
    }
    Ok(())
}

fn validate_phone(phone: &str) -> Result<()> {
    let digits = phone.trim_start_matches('+');
    if digits.len() < 10 || digits.len() > 15 || !digits.chars().all(|c| c.is_ascii_digit()) {
        return Err(ApiError::InvalidPhone);
    }
    Ok(())
}

fn validate_password(password: &str) -> Result<()> {
    let trimmed = password.trim();
    if trimmed.len() < 8 {
        return Err(ApiError::ValidationError(
            "password must be at least 8 characters".to_string(),
        ));
    }
    Ok(())
}
