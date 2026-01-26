pub mod doctor;
pub mod patient;
pub mod phlebotomist;
pub mod physician;
pub mod user;

use actix_web::{http::StatusCode, HttpRequest, HttpResponse, web};
use std::time::{Duration, SystemTime};
use uuid::Uuid;

use crate::models::{ErrorResponse, RateLimitEntry, Session, UserRole};
use crate::state::AppState;
use crate::vars;

pub fn error_response(status: StatusCode, message: &str) -> HttpResponse {
    HttpResponse::build(status).json(ErrorResponse {
        error: message.to_string(),
    })
}

pub fn extract_bearer_token(req: &HttpRequest) -> Result<String, HttpResponse> {
    let header = req
        .headers()
        .get("Authorization")
        .and_then(|value| value.to_str().ok())
        .ok_or_else(|| error_response(StatusCode::UNAUTHORIZED, "missing authorization token"))?;

    let token = header
        .strip_prefix("Bearer ")
        .ok_or_else(|| error_response(StatusCode::UNAUTHORIZED, "invalid authorization scheme"))?;

    if token.trim().is_empty() {
        return Err(error_response(
            StatusCode::UNAUTHORIZED,
            "authorization token is empty",
        ));
    }

    Ok(token.to_string())
}

pub fn require_session(
    req: &HttpRequest,
    data: &web::Data<AppState>,
    expected_role: UserRole,
) -> Result<Session, HttpResponse> {
    let token = extract_bearer_token(req)?;
    let mut sessions = data
        .sessions
        .lock()
        .map_err(|_| error_response(StatusCode::INTERNAL_SERVER_ERROR, "session store unavailable"))?;
    let session = sessions
        .get(&token)
        .ok_or_else(|| error_response(StatusCode::UNAUTHORIZED, "invalid or expired token"))?
        .clone();
    if session.expires_at <= SystemTime::now() {
        sessions.remove(&token);
        return Err(error_response(StatusCode::UNAUTHORIZED, "session expired"));
    }
    if session.role != expected_role {
        return Err(error_response(
            StatusCode::FORBIDDEN,
            "token not valid for this account type",
        ));
    }
    Ok(session)
}

pub fn normalize_email(email: &str) -> String {
    email.trim().to_lowercase()
}

pub fn normalize_phone(phone: &str) -> String {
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

pub fn validate_email(email: &str) -> Result<(), HttpResponse> {
    let parts: Vec<&str> = email.split('@').collect();
    if parts.len() != 2 || parts[0].is_empty() || parts[1].is_empty() || !parts[1].contains('.') {
        return Err(error_response(StatusCode::BAD_REQUEST, "invalid email address"));
    }
    Ok(())
}

pub fn validate_phone(phone: &str) -> Result<(), HttpResponse> {
    let digits = phone.trim_start_matches('+');
    if digits.len() < 10 || digits.len() > 15 || !digits.chars().all(|c| c.is_ascii_digit()) {
        return Err(error_response(StatusCode::BAD_REQUEST, "invalid phone number"));
    }
    Ok(())
}

pub fn validate_password(password: &str) -> Result<(), HttpResponse> {
    let trimmed = password.trim();
    if trimmed.len() < 8 {
        return Err(error_response(
            StatusCode::BAD_REQUEST,
            "password must be at least 8 characters",
        ));
    }
    Ok(())
}

pub fn issue_session(
    data: &web::Data<AppState>,
    email: String,
    role: UserRole,
) -> Result<String, HttpResponse> {
    let token = Uuid::new_v4().to_string();
    let now = SystemTime::now();
    let expires_at = now + Duration::from_secs(vars::session_ttl_secs());
    let mut sessions = data
        .sessions
        .lock()
        .map_err(|_| error_response(StatusCode::INTERNAL_SERVER_ERROR, "session store unavailable"))?;
    sessions.insert(
        token.clone(),
        Session {
            email,
            role,
            created_at: now,
            expires_at,
        },
    );
    Ok(token)
}

pub fn remove_session(data: &web::Data<AppState>, token: &str) -> Result<(), HttpResponse> {
    let mut sessions = data
        .sessions
        .lock()
        .map_err(|_| error_response(StatusCode::INTERNAL_SERVER_ERROR, "session store unavailable"))?;
    sessions.remove(token);
    Ok(())
}

pub fn remove_all_sessions(
    data: &web::Data<AppState>,
    email: &str,
    role: UserRole,
) -> Result<(), HttpResponse> {
    let mut sessions = data
        .sessions
        .lock()
        .map_err(|_| error_response(StatusCode::INTERNAL_SERVER_ERROR, "session store unavailable"))?;
    let tokens: Vec<String> = sessions
        .iter()
        .filter_map(|(token, stored)| {
            if stored.role == role && stored.email == email {
                Some(token.clone())
            } else {
                None
            }
        })
        .collect();
    for token in tokens {
        sessions.remove(&token);
    }
    Ok(())
}

pub fn check_rate_limit(
    data: &web::Data<AppState>,
    key: &str,
    max: u32,
    window_secs: u64,
) -> Result<(), HttpResponse> {
    let mut limits = data
        .rate_limits
        .lock()
        .map_err(|_| error_response(StatusCode::INTERNAL_SERVER_ERROR, "rate limit store unavailable"))?;
    let now = SystemTime::now();
    let entry = limits.entry(key.to_string()).or_insert(RateLimitEntry {
        count: 0,
        window_start: now,
    });
    if now
        .duration_since(entry.window_start)
        .unwrap_or(Duration::from_secs(0))
        .as_secs()
        >= window_secs
    {
        entry.count = 0;
        entry.window_start = now;
    }
    if entry.count >= max {
        return Err(error_response(StatusCode::TOO_MANY_REQUESTS, "rate limit exceeded"));
    }
    entry.count += 1;
    Ok(())
}
