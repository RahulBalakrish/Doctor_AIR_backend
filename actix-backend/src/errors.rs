use actix_web::{http::StatusCode, HttpResponse, ResponseError};
use chrono::Utc;
use serde::Serialize;
use std::fmt;

#[derive(Debug)]
#[allow(dead_code)]
pub enum ApiError {
    InvalidEmail,
    InvalidPhone,
    InvalidCredentials,
    UserNotFound,
    UserExists,
    InvalidOtp,
    OtpExpired,
    TooManyOtpAttempts,
    InvalidVerificationCode,
    InvalidToken,
    Unauthorized,
    RateLimitExceeded,
    ValidationError(String),
    DatabaseError(String),
    InternalServerError,
}

#[derive(Debug, Serialize)]
struct ErrorPayload {
    error: String,
    code: String,
    timestamp: String,
}

impl ApiError {
    fn status_code(&self) -> StatusCode {
        match self {
            ApiError::InvalidEmail
            | ApiError::InvalidPhone
            | ApiError::InvalidOtp
            | ApiError::OtpExpired
            | ApiError::TooManyOtpAttempts
            | ApiError::InvalidVerificationCode
            | ApiError::ValidationError(_) => StatusCode::BAD_REQUEST,
            ApiError::InvalidCredentials | ApiError::InvalidToken | ApiError::Unauthorized => {
                StatusCode::UNAUTHORIZED
            }
            ApiError::UserNotFound => StatusCode::NOT_FOUND,
            ApiError::UserExists => StatusCode::CONFLICT,
            ApiError::RateLimitExceeded => StatusCode::TOO_MANY_REQUESTS,
            ApiError::DatabaseError(_) | ApiError::InternalServerError => {
                StatusCode::INTERNAL_SERVER_ERROR
            }
        }
    }

    fn code(&self) -> &'static str {
        match self {
            ApiError::InvalidEmail => "invalid_email",
            ApiError::InvalidPhone => "invalid_phone",
            ApiError::InvalidCredentials => "invalid_credentials",
            ApiError::UserNotFound => "user_not_found",
            ApiError::UserExists => "user_exists",
            ApiError::InvalidOtp => "invalid_otp",
            ApiError::OtpExpired => "otp_expired",
            ApiError::TooManyOtpAttempts => "too_many_otp_attempts",
            ApiError::InvalidVerificationCode => "invalid_verification_code",
            ApiError::InvalidToken => "invalid_token",
            ApiError::Unauthorized => "unauthorized",
            ApiError::RateLimitExceeded => "rate_limit_exceeded",
            ApiError::ValidationError(_) => "validation_error",
            ApiError::DatabaseError(_) => "database_error",
            ApiError::InternalServerError => "internal_server_error",
        }
    }

    fn message(&self) -> String {
        match self {
            ApiError::InvalidEmail => "invalid email".to_string(),
            ApiError::InvalidPhone => "invalid phone".to_string(),
            ApiError::InvalidCredentials => "invalid credentials".to_string(),
            ApiError::UserNotFound => "user not found".to_string(),
            ApiError::UserExists => "user already exists".to_string(),
            ApiError::InvalidOtp => "invalid otp".to_string(),
            ApiError::OtpExpired => "otp expired".to_string(),
            ApiError::TooManyOtpAttempts => "too many otp attempts".to_string(),
            ApiError::InvalidVerificationCode => "invalid verification code".to_string(),
            ApiError::InvalidToken => "invalid token".to_string(),
            ApiError::Unauthorized => "unauthorized".to_string(),
            ApiError::RateLimitExceeded => "rate limit exceeded".to_string(),
            ApiError::ValidationError(message) => message.clone(),
            ApiError::DatabaseError(message) => message.clone(),
            ApiError::InternalServerError => "internal server error".to_string(),
        }
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message())
    }
}

impl ResponseError for ApiError {
    fn status_code(&self) -> StatusCode {
        self.status_code()
    }

    fn error_response(&self) -> HttpResponse {
        let payload = ErrorPayload {
            error: self.message(),
            code: self.code().to_string(),
            timestamp: Utc::now().to_rfc3339(),
        };
        HttpResponse::build(self.status_code()).json(payload)
    }
}

pub type Result<T> = std::result::Result<T, ApiError>;
