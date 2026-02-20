use log::info;
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::{ApiError, Result};
use crate::models::db::User;
use crate::models::UserPublic;

#[derive(Clone)]
pub struct UserService {
    db: PgPool,
}

impl UserService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    pub async fn get_user(&self, user_id: Uuid) -> Result<UserPublic> {
        let user = sqlx::query_as::<_, User>(
            "SELECT id, name, email, phone, password_hash, role, email_verified, phone_verified, created_at, updated_at, deleted_at
             FROM users WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(user_id)
        .fetch_optional(&self.db)
        .await
        .map_err(|err| ApiError::DatabaseError(err.to_string()))?
        .ok_or(ApiError::UserNotFound)?;

        Ok(user.into())
    }

    #[allow(dead_code)]
    pub async fn get_user_by_email(&self, email: &str) -> Result<User> {
        let user = sqlx::query_as::<_, User>(
            "SELECT id, name, email, phone, password_hash, role, email_verified, phone_verified, created_at, updated_at, deleted_at
             FROM users WHERE email = $1 AND deleted_at IS NULL",
        )
        .bind(email)
        .fetch_optional(&self.db)
        .await
        .map_err(|err| ApiError::DatabaseError(err.to_string()))?
        .ok_or(ApiError::UserNotFound)?;
        Ok(user)
    }

    #[allow(dead_code)]
    pub async fn get_user_by_phone(&self, phone: &str) -> Result<User> {
        let user = sqlx::query_as::<_, User>(
            "SELECT id, name, email, phone, password_hash, role, email_verified, phone_verified, created_at, updated_at, deleted_at
             FROM users WHERE phone = $1 AND deleted_at IS NULL",
        )
        .bind(phone)
        .fetch_optional(&self.db)
        .await
        .map_err(|err| ApiError::DatabaseError(err.to_string()))?
        .ok_or(ApiError::UserNotFound)?;
        Ok(user)
    }

    pub async fn update_profile(
        &self,
        user_id: Uuid,
        name: Option<&str>,
        phone: Option<&str>,
    ) -> Result<UserPublic> {
        if name.is_none() && phone.is_none() {
            return Err(ApiError::ValidationError(
                "no fields to update".to_string(),
            ));
        }

        let user = sqlx::query_as::<_, User>(
            "SELECT id, name, email, phone, password_hash, role, email_verified, phone_verified, created_at, updated_at, deleted_at
             FROM users WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(user_id)
        .fetch_optional(&self.db)
        .await
        .map_err(|err| ApiError::DatabaseError(err.to_string()))?
        .ok_or(ApiError::UserNotFound)?;

        let mut next_name = user.name.clone();
        let mut next_phone = user.phone.clone();
        if let Some(value) = name {
            let trimmed = value.trim();
            if trimmed.is_empty() {
                return Err(ApiError::ValidationError(
                    "name cannot be empty".to_string(),
                ));
            }
            next_name = trimmed.to_string();
        }
        if let Some(value) = phone {
            let normalized = normalize_phone(value);
            validate_phone(&normalized)?;
            if normalized != user.phone {
                let exists = sqlx::query_scalar::<_, i64>(
                    "SELECT COUNT(1) FROM users WHERE phone = $1 AND id <> $2 AND deleted_at IS NULL",
                )
                .bind(&normalized)
                .bind(user_id)
                .fetch_one(&self.db)
                .await
                .map_err(|err| ApiError::DatabaseError(err.to_string()))?;
                if exists > 0 {
                    return Err(ApiError::UserExists);
                }
                next_phone = normalized;
            }
        }

        let updated = sqlx::query_as::<_, User>(
            "UPDATE users SET name = $1, phone = $2, updated_at = NOW() WHERE id = $3
             RETURNING id, name, email, phone, password_hash, role, email_verified, phone_verified, created_at, updated_at, deleted_at",
        )
        .bind(&next_name)
        .bind(&next_phone)
        .bind(user_id)
        .fetch_one(&self.db)
        .await
        .map_err(|err| ApiError::DatabaseError(err.to_string()))?;

        Ok(updated.into())
    }

    pub async fn delete_account(&self, user_id: Uuid) -> Result<()> {
        let result = sqlx::query("UPDATE users SET deleted_at = NOW(), updated_at = NOW() WHERE id = $1 AND deleted_at IS NULL")
            .bind(user_id)
            .execute(&self.db)
            .await
            .map_err(|err| ApiError::DatabaseError(err.to_string()))?;
        if result.rows_affected() == 0 {
            return Err(ApiError::UserNotFound);
        }
        info!("user deleted: {}", user_id);
        Ok(())
    }

    #[allow(dead_code)]
    pub async fn verify_phone(&self, user_id: Uuid) -> Result<()> {
        let result = sqlx::query(
            "UPDATE users SET phone_verified = true, updated_at = NOW() WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(user_id)
        .execute(&self.db)
        .await
        .map_err(|err| ApiError::DatabaseError(err.to_string()))?;
        if result.rows_affected() == 0 {
            return Err(ApiError::UserNotFound);
        }
        Ok(())
    }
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

fn validate_phone(phone: &str) -> Result<()> {
    let digits = phone.trim_start_matches('+');
    if digits.len() < 10 || digits.len() > 15 || !digits.chars().all(|c| c.is_ascii_digit()) {
        return Err(ApiError::InvalidPhone);
    }
    Ok(())
}
