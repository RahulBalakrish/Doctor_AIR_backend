use actix_web::{web, HttpRequest, HttpResponse};

use crate::handlers::user;
use crate::models::{ChangePasswordRequest, EmailVerificationVerifyRequest, GoogleAuthRequest, LoginRequest, PasswordResetRequest, PasswordResetVerifyRequest, PhoneLoginRequest, PhoneLoginVerifyRequest, SignupRequest, UpdateProfileRequest, UserRole};
use crate::state::AppState;

pub async fn signup(data: web::Data<AppState>, payload: web::Json<SignupRequest>) -> HttpResponse {
    user::signup(UserRole::Phlebotomist, data, payload).await
}

pub async fn login(data: web::Data<AppState>, payload: web::Json<LoginRequest>) -> HttpResponse {
    user::login(UserRole::Phlebotomist, data, payload).await
}

pub async fn google_signup(
    data: web::Data<AppState>,
    payload: web::Json<GoogleAuthRequest>,
) -> HttpResponse {
    user::google_signup(UserRole::Phlebotomist, data, payload).await
}

pub async fn google_login(
    data: web::Data<AppState>,
    payload: web::Json<GoogleAuthRequest>,
) -> HttpResponse {
    user::google_login(UserRole::Phlebotomist, data, payload).await
}

pub async fn phone_login_request(
    data: web::Data<AppState>,
    payload: web::Json<PhoneLoginRequest>,
) -> HttpResponse {
    user::phone_login_request(UserRole::Phlebotomist, data, payload).await
}

pub async fn phone_login_verify(
    data: web::Data<AppState>,
    payload: web::Json<PhoneLoginVerifyRequest>,
) -> HttpResponse {
    user::phone_login_verify(UserRole::Phlebotomist, data, payload).await
}

pub async fn change_password(
    req: HttpRequest,
    data: web::Data<AppState>,
    payload: web::Json<ChangePasswordRequest>,
) -> HttpResponse {
    user::change_password(UserRole::Phlebotomist, req, data, payload).await
}

pub async fn update_profile(
    req: HttpRequest,
    data: web::Data<AppState>,
    payload: web::Json<UpdateProfileRequest>,
) -> HttpResponse {
    user::update_profile(UserRole::Phlebotomist, req, data, payload).await
}

pub async fn delete_account(req: HttpRequest, data: web::Data<AppState>) -> HttpResponse {
    user::delete_account(UserRole::Phlebotomist, req, data).await
}

pub async fn logout(req: HttpRequest, data: web::Data<AppState>) -> HttpResponse {
    user::logout(UserRole::Phlebotomist, req, data).await
}

pub async fn email_verification_request(req: HttpRequest, data: web::Data<AppState>) -> HttpResponse {
    user::email_verification_request(UserRole::Phlebotomist, req, data).await
}

pub async fn email_verification_confirm(
    req: HttpRequest,
    data: web::Data<AppState>,
    payload: web::Json<EmailVerificationVerifyRequest>,
) -> HttpResponse {
    user::email_verification_confirm(UserRole::Phlebotomist, req, data, payload).await
}

pub async fn password_reset_request(
    data: web::Data<AppState>,
    payload: web::Json<PasswordResetRequest>,
) -> HttpResponse {
    user::password_reset_request(UserRole::Phlebotomist, data, payload).await
}

pub async fn password_reset_confirm(
    data: web::Data<AppState>,
    payload: web::Json<PasswordResetVerifyRequest>,
) -> HttpResponse {
    user::password_reset_confirm(UserRole::Phlebotomist, data, payload).await
}
