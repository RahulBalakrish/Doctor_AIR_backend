use actix_web::{web, HttpResponse};

use crate::errors::{ApiError, Result};
use crate::middleware::auth::AuthExtractor;
use crate::models::{
    AuthResponse, ChangePasswordRequest, LoginRequest, MessageResponse, PasswordResetRequest,
    PasswordResetVerifyRequest, SignupRequest, UserPublic, UserRole,
};
use crate::state::AppState;

#[derive(serde::Deserialize)]
pub struct RoleQuery {
    pub role: String,
}

pub async fn health() -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().body("OK"))
}

pub async fn signup(
    data: web::Data<AppState>,
    query: web::Query<RoleQuery>,
    payload: web::Json<SignupRequest>,
) -> Result<HttpResponse> {
    let role = parse_role(&query.role)?;
    let (user, token) = data
        .auth_service
        .register_user(
            &payload.email,
            &payload.password,
            &payload.name,
            &payload.phone,
            role,
        )
        .await?;
    let response = AuthResponse::<UserPublic> {
        token,
        user: user.into(),
    };
    Ok(HttpResponse::Created().json(response))
}

pub async fn login(
    data: web::Data<AppState>,
    query: web::Query<RoleQuery>,
    payload: web::Json<LoginRequest>,
) -> Result<HttpResponse> {
    let role = parse_role(&query.role)?;
    let (user, token) = data
        .auth_service
        .authenticate(&payload.email, &payload.password, role)
        .await?;
    let response = AuthResponse::<UserPublic> {
        token,
        user: user.into(),
    };
    Ok(HttpResponse::Ok().json(response))
}

pub async fn password_change(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    payload: web::Json<ChangePasswordRequest>,
) -> Result<HttpResponse> {
    data.auth_service
        .change_password(
            claims.claims.sub,
            &payload.current_password,
            &payload.new_password,
        )
        .await?;
    Ok(HttpResponse::Ok().json(MessageResponse {
        message: "password updated".to_string(),
    }))
}

pub async fn password_reset_request(
    data: web::Data<AppState>,
    payload: web::Json<PasswordResetRequest>,
) -> Result<HttpResponse> {
    let _token = data
        .auth_service
        .request_password_reset(&payload.email)
        .await?;
    Ok(HttpResponse::Ok().json(MessageResponse {
        message: "reset requested".to_string(),
    }))
}

pub async fn password_reset_confirm(
    data: web::Data<AppState>,
    payload: web::Json<PasswordResetVerifyRequest>,
) -> Result<HttpResponse> {
    data.auth_service
        .reset_password(&payload.code, &payload.new_password)
        .await?;
    Ok(HttpResponse::Ok().json(MessageResponse {
        message: "password reset".to_string(),
    }))
}

fn parse_role(value: &str) -> Result<UserRole> {
    match value.trim().to_lowercase().as_str() {
        "patient" => Ok(UserRole::Patient),
        "doctor" => Ok(UserRole::Doctor),
        "physician" => Ok(UserRole::Physician),
        "phlebotomist" => Ok(UserRole::Phlebotomist),
        _ => Err(ApiError::ValidationError("invalid role".to_string())),
    }
}
