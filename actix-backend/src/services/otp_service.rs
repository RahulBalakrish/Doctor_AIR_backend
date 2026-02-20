use chrono::{Duration, Utc};
use log::{info, warn};
use rand::Rng;
use sqlx::PgPool;

use crate::errors::{ApiError, Result};
use crate::models::db::PhoneOtpCode;

#[derive(Clone)]
#[allow(dead_code)]
pub struct OtpService {
    db: PgPool,
    otp_ttl_secs: i64,
    max_attempts: i32,
}

#[allow(dead_code)]
impl OtpService {
    pub fn new(db: PgPool, otp_ttl_secs: i64, max_attempts: i32) -> Self {
        Self {
            db,
            otp_ttl_secs,
            max_attempts,
        }
    }

    pub async fn generate_phone_otp(&self, phone: &str) -> Result<String> {
        let phone = normalize_phone(phone);
        validate_phone(&phone)?;
        self.cleanup_expired().await?;

        let code = format!("{:06}", rand::rng().random_range(0..1_000_000));
        let expires_at = Utc::now() + Duration::seconds(self.otp_ttl_secs);

        sqlx::query(
            "INSERT INTO phone_otp_codes (phone, code, attempts, expires_at)
             VALUES ($1, $2, 0, $3)
             ON CONFLICT (phone) DO UPDATE SET code = EXCLUDED.code, attempts = 0, expires_at = EXCLUDED.expires_at",
        )
        .bind(&phone)
        .bind(&code)
        .bind(expires_at)
        .execute(&self.db)
        .await
        .map_err(|err| ApiError::DatabaseError(err.to_string()))?;

        info!("otp generated for phone {}", phone);
        Ok(code)
    }

    pub async fn verify_phone_otp(&self, phone: &str, code: &str) -> Result<()> {
        let phone = normalize_phone(phone);
        validate_phone(&phone)?;

        let entry = sqlx::query_as::<_, PhoneOtpCode>(
            "SELECT id, phone, code, attempts, expires_at, created_at
             FROM phone_otp_codes WHERE phone = $1",
        )
        .bind(&phone)
        .fetch_optional(&self.db)
        .await
        .map_err(|err| ApiError::DatabaseError(err.to_string()))?
        .ok_or(ApiError::InvalidOtp)?;

        if entry.expires_at < Utc::now() {
            self.delete_phone_otp(&phone).await?;
            return Err(ApiError::OtpExpired);
        }
        if entry.attempts >= self.max_attempts {
            return Err(ApiError::TooManyOtpAttempts);
        }
        if entry.code != code {
            self.increment_otp_attempts(&phone).await?;
            warn!("invalid otp for {}", phone);
            return Err(ApiError::InvalidOtp);
        }

        self.delete_phone_otp(&phone).await?;
        Ok(())
    }

    pub async fn increment_otp_attempts(&self, phone: &str) -> Result<()> {
        sqlx::query("UPDATE phone_otp_codes SET attempts = attempts + 1 WHERE phone = $1")
            .bind(phone)
            .execute(&self.db)
            .await
            .map_err(|err| ApiError::DatabaseError(err.to_string()))?;
        Ok(())
    }

    pub async fn generate_email_verification_code(&self, user_id: uuid::Uuid) -> Result<String> {
        let code = format!("{:06}", rand::rng().random_range(0..1_000_000));
        let expires_at = Utc::now() + Duration::minutes(15);
        sqlx::query(
            "INSERT INTO email_verification_codes (user_id, code, expires_at)
             VALUES ($1, $2, $3)",
        )
        .bind(user_id)
        .bind(&code)
        .bind(expires_at)
        .execute(&self.db)
        .await
        .map_err(|err| ApiError::DatabaseError(err.to_string()))?;
        Ok(code)
    }

    async fn delete_phone_otp(&self, phone: &str) -> Result<()> {
        sqlx::query("DELETE FROM phone_otp_codes WHERE phone = $1")
            .bind(phone)
            .execute(&self.db)
            .await
            .map_err(|err| ApiError::DatabaseError(err.to_string()))?;
        Ok(())
    }

    async fn cleanup_expired(&self) -> Result<()> {
        sqlx::query("DELETE FROM phone_otp_codes WHERE expires_at < NOW()")
            .execute(&self.db)
            .await
            .map_err(|err| ApiError::DatabaseError(err.to_string()))?;
        Ok(())
    }
}

#[allow(dead_code)]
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

#[allow(dead_code)]
fn validate_phone(phone: &str) -> Result<()> {
    let digits = phone.trim_start_matches('+');
    if digits.len() < 10 || digits.len() > 15 || !digits.chars().all(|c| c.is_ascii_digit()) {
        return Err(ApiError::InvalidPhone);
    }
    Ok(())
}
