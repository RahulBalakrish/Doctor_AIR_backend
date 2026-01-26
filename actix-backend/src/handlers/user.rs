use actix_web::{http::StatusCode, web, HttpRequest, HttpResponse};
use bcrypt::{hash, verify, DEFAULT_COST};
use std::time::{Duration, SystemTime};
use uuid::Uuid;

use crate::google::verify_google_id_token;
use crate::db::UserRow;
use crate::handlers::{
    check_rate_limit, error_response, issue_session, normalize_email, normalize_phone,
    remove_all_sessions, remove_session, require_session, validate_email, validate_password,
    validate_phone,
};
use crate::models::{
    AuthResponse, ChangePasswordRequest, EmailVerificationVerifyRequest, GoogleAuthRequest,
    LoginRequest, MessageResponse, OtpEntry, OtpResponse, PasswordResetRequest,
    PasswordResetVerifyRequest, PhoneLoginRequest, PhoneLoginVerifyRequest, SignupRequest,
    UpdateProfileRequest, UserRole,
};
use crate::state::AppState;
use crate::vars;
use sqlx::Error as SqlxError;

fn role_key(role: UserRole, suffix: &str) -> String {
    format!("{}:{}", role.as_str(), suffix)
}

fn is_unique_violation(error: &SqlxError) -> bool {
    match error {
        SqlxError::Database(db_error) => db_error
            .code()
            .map(|code| code == "23505")
            .unwrap_or(false),
        _ => false,
    }
}

fn db_error_response(error: SqlxError) -> HttpResponse {
    if is_unique_violation(&error) {
        return error_response(StatusCode::CONFLICT, "email or phone already exists");
    }
    error_response(StatusCode::INTERNAL_SERVER_ERROR, "database error")
}

pub async fn signup(
    role: UserRole,
    data: web::Data<AppState>,
    payload: web::Json<SignupRequest>,
) -> HttpResponse {
    let email = normalize_email(&payload.email);
    let phone = normalize_phone(&payload.phone);
    if email.is_empty() || payload.name.trim().is_empty() || phone.is_empty() {
        return error_response(StatusCode::BAD_REQUEST, "name, email, and phone are required");
    }
    if let Err(resp) = validate_email(&email) {
        return resp;
    }
    if let Err(resp) = validate_phone(&phone) {
        return resp;
    }
    if let Err(resp) = validate_password(&payload.password) {
        return resp;
    }

    let password_hash = match hash(&payload.password, DEFAULT_COST) {
        Ok(hash) => hash,
        Err(_) => return error_response(StatusCode::INTERNAL_SERVER_ERROR, "hashing failed"),
    };

    let user = match sqlx::query_as::<_, UserRow>(
        "INSERT INTO users (name, email, phone, password_hash, role, email_verified, phone_verified)
         VALUES ($1, $2, $3, $4, $5, false, false)
         RETURNING id, name, email, phone, password_hash, role, email_verified, phone_verified, created_at, updated_at",
    )
    .bind(payload.name.trim())
    .bind(&email)
    .bind(&phone)
    .bind(&password_hash)
    .bind(role.clone())
    .fetch_one(&data.db)
    .await
    {
        Ok(user) => user,
        Err(err) => return db_error_response(err),
    };

    let token = match issue_session(&data, user.email.clone(), role) {
        Ok(token) => token,
        Err(resp) => return resp,
    };

    HttpResponse::Created().json(AuthResponse { token, user: user.to_public() })
}

pub async fn login(
    role: UserRole,
    data: web::Data<AppState>,
    payload: web::Json<LoginRequest>,
) -> HttpResponse {
    let email = normalize_email(&payload.email);
    if email.is_empty() || payload.password.trim().is_empty() {
        return error_response(StatusCode::BAD_REQUEST, "email and password are required");
    }
    if let Err(resp) = validate_email(&email) {
        return resp;
    }

    let user = match sqlx::query_as::<_, UserRow>(
        "SELECT id, name, email, phone, password_hash, role, email_verified, phone_verified, created_at, updated_at
         FROM users WHERE email = $1 AND role = $2",
    )
    .bind(&email)
    .bind(role.clone())
    .fetch_optional(&data.db)
    .await
    {
        Ok(Some(user)) => user,
        Ok(None) => return error_response(StatusCode::UNAUTHORIZED, "invalid credentials"),
        Err(err) => return db_error_response(err),
    };

    let verified = match verify(&payload.password, &user.password_hash) {
        Ok(result) => result,
        Err(_) => return error_response(StatusCode::INTERNAL_SERVER_ERROR, "verification failed"),
    };
    if !verified {
        return error_response(StatusCode::UNAUTHORIZED, "invalid credentials");
    }

    let token = match issue_session(&data, user.email.clone(), role) {
        Ok(token) => token,
        Err(resp) => return resp,
    };

    HttpResponse::Ok().json(AuthResponse { token, user: user.to_public() })
}

pub async fn google_signup(
    role: UserRole,
    data: web::Data<AppState>,
    payload: web::Json<GoogleAuthRequest>,
) -> HttpResponse {
    let phone = payload
        .phone
        .as_ref()
        .map(|value| normalize_phone(value))
        .unwrap_or_default();
    if phone.is_empty() {
        return error_response(StatusCode::BAD_REQUEST, "phone is required");
    }
    if let Err(resp) = validate_phone(&phone) {
        return resp;
    }

    let claims = match verify_google_id_token(&payload.id_token, &vars::google_client_id()).await {
        Ok(claims) => claims,
        Err(resp) => return resp,
    };
    if !claims.email_verified {
        return error_response(StatusCode::UNAUTHORIZED, "google email not verified");
    }
    let email = normalize_email(&claims.email);
    if email.is_empty() {
        return error_response(StatusCode::BAD_REQUEST, "google email missing");
    }
    if let Err(resp) = validate_email(&email) {
        return resp;
    }

    let password_hash = match hash(&Uuid::new_v4().to_string(), DEFAULT_COST) {
        Ok(hash) => hash,
        Err(_) => return error_response(StatusCode::INTERNAL_SERVER_ERROR, "hashing failed"),
    };
    let name = claims
        .name
        .unwrap_or_else(|| email.split('@').next().unwrap_or("user").to_string());

    let user = match sqlx::query_as::<_, UserRow>(
        "INSERT INTO users (name, email, phone, password_hash, role, email_verified, phone_verified)
         VALUES ($1, $2, $3, $4, $5, true, false)
         RETURNING id, name, email, phone, password_hash, role, email_verified, phone_verified, created_at, updated_at",
    )
    .bind(&name)
    .bind(&email)
    .bind(&phone)
    .bind(&password_hash)
    .bind(role.clone())
    .fetch_one(&data.db)
    .await
    {
        Ok(user) => user,
        Err(err) => return db_error_response(err),
    };

    let token = match issue_session(&data, user.email.clone(), role) {
        Ok(token) => token,
        Err(resp) => return resp,
    };

    HttpResponse::Created().json(AuthResponse { token, user: user.to_public() })
}

pub async fn google_login(
    role: UserRole,
    data: web::Data<AppState>,
    payload: web::Json<GoogleAuthRequest>,
) -> HttpResponse {
    let claims = match verify_google_id_token(&payload.id_token, &vars::google_client_id()).await {
        Ok(claims) => claims,
        Err(resp) => return resp,
    };
    if !claims.email_verified {
        return error_response(StatusCode::UNAUTHORIZED, "google email not verified");
    }
    let email = normalize_email(&claims.email);
    if let Err(resp) = validate_email(&email) {
        return resp;
    }

    let user = match sqlx::query_as::<_, UserRow>(
        "SELECT id, name, email, phone, password_hash, role, email_verified, phone_verified, created_at, updated_at
         FROM users WHERE email = $1 AND role = $2",
    )
    .bind(&email)
    .bind(role.clone())
    .fetch_optional(&data.db)
    .await
    {
        Ok(Some(user)) => user,
        Ok(None) => return error_response(StatusCode::NOT_FOUND, "user not found"),
        Err(err) => return db_error_response(err),
    };

    if !user.email_verified {
        if let Err(err) = sqlx::query(
            "UPDATE users SET email_verified = true, updated_at = NOW() WHERE id = $1",
        )
        .bind(user.id)
        .execute(&data.db)
        .await
        {
            return db_error_response(err);
        }
    }

    let token = match issue_session(&data, user.email.clone(), role) {
        Ok(token) => token,
        Err(resp) => return resp,
    };

    HttpResponse::Ok().json(AuthResponse { token, user: user.to_public() })
}

pub async fn phone_login_request(
    role: UserRole,
    data: web::Data<AppState>,
    payload: web::Json<PhoneLoginRequest>,
) -> HttpResponse {
    let phone = normalize_phone(&payload.phone);
    if phone.is_empty() {
        return error_response(StatusCode::BAD_REQUEST, "phone is required");
    }
    if let Err(resp) = validate_phone(&phone) {
        return resp;
    }
    if let Err(resp) = check_rate_limit(
        &data,
        &format!("otp:{}:{phone}", role.as_str()),
        vars::otp_rate_limit_count(),
        vars::otp_rate_limit_window_secs(),
    ) {
        return resp;
    }

    let _user = match sqlx::query_as::<_, UserRow>(
        "SELECT id, name, email, phone, password_hash, role, email_verified, phone_verified, created_at, updated_at
         FROM users WHERE phone = $1 AND role = $2",
    )
    .bind(&phone)
    .bind(role.clone())
    .fetch_optional(&data.db)
    .await
    {
        Ok(Some(user)) => user,
        Ok(None) => return error_response(StatusCode::NOT_FOUND, "user not found"),
        Err(err) => return db_error_response(err),
    };

    let code = format!("{:06}", rand::random::<u32>() % 1_000_000);
    let expires_at = SystemTime::now() + Duration::from_secs(vars::otp_ttl_secs());
    let mut otps = match data.otps.lock() {
        Ok(guard) => guard,
        Err(_) => return error_response(StatusCode::INTERNAL_SERVER_ERROR, "otp store unavailable"),
    };
    otps.insert(
        format!("{}:{phone}", role.as_str()),
        OtpEntry { code: code.clone(), expires_at },
    );

    HttpResponse::Ok().json(OtpResponse {
        message: "otp sent".to_string(),
        otp: if vars::otp_echo() { Some(code) } else { None },
    })
}

pub async fn phone_login_verify(
    role: UserRole,
    data: web::Data<AppState>,
    payload: web::Json<PhoneLoginVerifyRequest>,
) -> HttpResponse {
    let phone = normalize_phone(&payload.phone);
    if phone.is_empty() || payload.code.trim().is_empty() {
        return error_response(StatusCode::BAD_REQUEST, "phone and code are required");
    }
    if let Err(resp) = validate_phone(&phone) {
        return resp;
    }

    let mut otps = match data.otps.lock() {
        Ok(guard) => guard,
        Err(_) => return error_response(StatusCode::INTERNAL_SERVER_ERROR, "otp store unavailable"),
    };
    let key = format!("{}:{phone}", role.as_str());
    let otp_entry = match otps.get(&key) {
        Some(entry) => entry.clone(),
        None => return error_response(StatusCode::UNAUTHORIZED, "otp not found"),
    };
    if otp_entry.expires_at < SystemTime::now() {
        otps.remove(&key);
        return error_response(StatusCode::UNAUTHORIZED, "otp expired");
    }
    if otp_entry.code != payload.code.trim() {
        return error_response(StatusCode::UNAUTHORIZED, "otp invalid");
    }
    otps.remove(&key);
    drop(otps);

    let user = match sqlx::query_as::<_, UserRow>(
        "SELECT id, name, email, phone, password_hash, role, email_verified, phone_verified, created_at, updated_at
         FROM users WHERE phone = $1 AND role = $2",
    )
    .bind(&phone)
    .bind(role.clone())
    .fetch_optional(&data.db)
    .await
    {
        Ok(Some(user)) => user,
        Ok(None) => return error_response(StatusCode::NOT_FOUND, "user not found"),
        Err(err) => return db_error_response(err),
    };

    if !user.phone_verified {
        if let Err(err) = sqlx::query(
            "UPDATE users SET phone_verified = true, updated_at = NOW() WHERE id = $1",
        )
        .bind(user.id)
        .execute(&data.db)
        .await
        {
            return db_error_response(err);
        }
    }

    let token = match issue_session(&data, user.email.clone(), role) {
        Ok(token) => token,
        Err(resp) => return resp,
    };

    HttpResponse::Ok().json(AuthResponse { token, user: user.to_public() })
}

pub async fn change_password(
    role: UserRole,
    req: HttpRequest,
    data: web::Data<AppState>,
    payload: web::Json<ChangePasswordRequest>,
) -> HttpResponse {
    if let Err(resp) = validate_password(&payload.new_password) {
        return resp;
    }

    let session = match require_session(&req, &data, role.clone()) {
        Ok(session) => session,
        Err(resp) => return resp,
    };

    let user = match sqlx::query_as::<_, UserRow>(
        "SELECT id, name, email, phone, password_hash, role, email_verified, phone_verified, created_at, updated_at
         FROM users WHERE email = $1 AND role = $2",
    )
    .bind(&session.email)
    .bind(role.clone())
    .fetch_optional(&data.db)
    .await
    {
        Ok(Some(user)) => user,
        Ok(None) => return error_response(StatusCode::NOT_FOUND, "user not found"),
        Err(err) => return db_error_response(err),
    };

    let verified = match verify(&payload.current_password, &user.password_hash) {
        Ok(result) => result,
        Err(_) => return error_response(StatusCode::INTERNAL_SERVER_ERROR, "verification failed"),
    };
    if !verified {
        return error_response(StatusCode::UNAUTHORIZED, "current password is incorrect");
    }

    let password_hash = match hash(&payload.new_password, DEFAULT_COST) {
        Ok(hash) => hash,
        Err(_) => return error_response(StatusCode::INTERNAL_SERVER_ERROR, "hashing failed"),
    };
    if let Err(err) = sqlx::query("UPDATE users SET password_hash = $1, updated_at = NOW() WHERE id = $2")
        .bind(&password_hash)
        .bind(user.id)
        .execute(&data.db)
        .await
    {
        return db_error_response(err);
    }

    HttpResponse::Ok().json(MessageResponse {
        message: "password updated".to_string(),
    })
}

pub async fn update_profile(
    role: UserRole,
    req: HttpRequest,
    data: web::Data<AppState>,
    payload: web::Json<UpdateProfileRequest>,
) -> HttpResponse {
    let session = match require_session(&req, &data, role.clone()) {
        Ok(session) => session,
        Err(resp) => return resp,
    };

    if payload.name.is_none() && payload.phone.is_none() {
        return error_response(StatusCode::BAD_REQUEST, "no fields to update");
    }

    let user = match sqlx::query_as::<_, UserRow>(
        "SELECT id, name, email, phone, password_hash, role, email_verified, phone_verified, created_at, updated_at
         FROM users WHERE email = $1 AND role = $2",
    )
    .bind(&session.email)
    .bind(role.clone())
    .fetch_optional(&data.db)
    .await
    {
        Ok(Some(user)) => user,
        Ok(None) => return error_response(StatusCode::NOT_FOUND, "user not found"),
        Err(err) => return db_error_response(err),
    };

    let mut name = user.name.clone();
    let mut phone_value = user.phone.clone();
    if let Some(name_value) = payload.name.as_ref() {
        if name_value.trim().is_empty() {
            return error_response(StatusCode::BAD_REQUEST, "name cannot be empty");
        }
        name = name_value.trim().to_string();
    }
    if let Some(phone) = payload.phone.as_ref() {
        let next_phone = normalize_phone(phone);
        if next_phone.is_empty() {
            return error_response(StatusCode::BAD_REQUEST, "phone cannot be empty");
        }
        if let Err(resp) = validate_phone(&next_phone) {
            return resp;
        }
        if next_phone != user.phone {
            phone_value = next_phone;
        }
    }

    let updated_user = match sqlx::query_as::<_, UserRow>(
        "UPDATE users SET name = $1, phone = $2, updated_at = NOW() WHERE id = $3
         RETURNING id, name, email, phone, password_hash, role, email_verified, phone_verified, created_at, updated_at",
    )
    .bind(&name)
    .bind(&phone_value)
    .bind(user.id)
    .fetch_one(&data.db)
    .await
    {
        Ok(user) => user,
        Err(err) => return db_error_response(err),
    };

    HttpResponse::Ok().json(updated_user.to_public())
}

pub async fn delete_account(
    role: UserRole,
    req: HttpRequest,
    data: web::Data<AppState>,
) -> HttpResponse {
    let session = match require_session(&req, &data, role.clone()) {
        Ok(session) => session,
        Err(resp) => return resp,
    };

    let result = match sqlx::query(
        "DELETE FROM users WHERE email = $1 AND role = $2",
    )
    .bind(&session.email)
    .bind(role.clone())
    .execute(&data.db)
    .await
    {
        Ok(result) => result,
        Err(err) => return db_error_response(err),
    };
    if result.rows_affected() == 0 {
        return error_response(StatusCode::NOT_FOUND, "user not found");
    }
    if let Err(resp) = remove_all_sessions(&data, &session.email, role) {
        return resp;
    }

    HttpResponse::Ok().json(MessageResponse {
        message: "account deleted".to_string(),
    })
}

pub async fn logout(role: UserRole, req: HttpRequest, data: web::Data<AppState>) -> HttpResponse {
    let _session = match require_session(&req, &data, role) {
        Ok(session) => session,
        Err(resp) => return resp,
    };
    let token = match crate::handlers::extract_bearer_token(&req) {
        Ok(token) => token,
        Err(resp) => return resp,
    };
    if let Err(resp) = remove_session(&data, &token) {
        return resp;
    }
    HttpResponse::Ok().json(MessageResponse {
        message: "logged out".to_string(),
    })
}

pub async fn email_verification_request(
    role: UserRole,
    req: HttpRequest,
    data: web::Data<AppState>,
) -> HttpResponse {
    let session = match require_session(&req, &data, role.clone()) {
        Ok(session) => session,
        Err(resp) => return resp,
    };
    if let Err(resp) = check_rate_limit(
        &data,
        &format!("email-verify:{}:{}", role.as_str(), session.email),
        vars::email_rate_limit_count(),
        vars::email_rate_limit_window_secs(),
    ) {
        return resp;
    }

    let code = format!("{:06}", rand::random::<u32>() % 1_000_000);
    let expires_at = SystemTime::now() + Duration::from_secs(vars::email_verification_ttl_secs());
    let mut verifications = match data.email_verifications.lock() {
        Ok(guard) => guard,
        Err(_) => return error_response(StatusCode::INTERNAL_SERVER_ERROR, "verification store unavailable"),
    };
    verifications.insert(
        role_key(role.clone(), &session.email),
        OtpEntry { code: code.clone(), expires_at },
    );

    HttpResponse::Ok().json(OtpResponse {
        message: "verification sent".to_string(),
        otp: if vars::otp_echo() { Some(code) } else { None },
    })
}

pub async fn email_verification_confirm(
    role: UserRole,
    req: HttpRequest,
    data: web::Data<AppState>,
    payload: web::Json<EmailVerificationVerifyRequest>,
) -> HttpResponse {
    let session = match require_session(&req, &data, role.clone()) {
        Ok(session) => session,
        Err(resp) => return resp,
    };
    if payload.code.trim().is_empty() {
        return error_response(StatusCode::BAD_REQUEST, "code is required");
    }

    let key = role_key(role.clone(), &session.email);
    let mut verifications = match data.email_verifications.lock() {
        Ok(guard) => guard,
        Err(_) => return error_response(StatusCode::INTERNAL_SERVER_ERROR, "verification store unavailable"),
    };
    let entry = match verifications.get(&key) {
        Some(entry) => entry.clone(),
        None => return error_response(StatusCode::UNAUTHORIZED, "verification code not found"),
    };
    if entry.expires_at < SystemTime::now() {
        verifications.remove(&key);
        return error_response(StatusCode::UNAUTHORIZED, "verification code expired");
    }
    if entry.code != payload.code.trim() {
        return error_response(StatusCode::UNAUTHORIZED, "verification code invalid");
    }
    verifications.remove(&key);
    drop(verifications);

    let result = match sqlx::query(
        "UPDATE users SET email_verified = true, updated_at = NOW() WHERE email = $1 AND role = $2",
    )
    .bind(&session.email)
    .bind(role)
    .execute(&data.db)
    .await
    {
        Ok(result) => result,
        Err(err) => return db_error_response(err),
    };
    if result.rows_affected() == 0 {
        return error_response(StatusCode::NOT_FOUND, "user not found");
    }

    HttpResponse::Ok().json(MessageResponse {
        message: "email verified".to_string(),
    })
}

pub async fn password_reset_request(
    role: UserRole,
    data: web::Data<AppState>,
    payload: web::Json<PasswordResetRequest>,
) -> HttpResponse {
    let email = normalize_email(&payload.email);
    if email.is_empty() {
        return error_response(StatusCode::BAD_REQUEST, "email is required");
    }
    if let Err(resp) = validate_email(&email) {
        return resp;
    }
    if let Err(resp) = check_rate_limit(
        &data,
        &format!("reset:{}:{email}", role.as_str()),
        vars::reset_rate_limit_count(),
        vars::reset_rate_limit_window_secs(),
    ) {
        return resp;
    }

    let exists = match sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(1) FROM users WHERE email = $1 AND role = $2",
    )
    .bind(&email)
    .bind(role.clone())
    .fetch_one(&data.db)
    .await
    {
        Ok(count) => count > 0,
        Err(err) => return db_error_response(err),
    };
    if exists {
        let code = format!("{:06}", rand::random::<u32>() % 1_000_000);
        let expires_at = SystemTime::now() + Duration::from_secs(vars::reset_ttl_secs());
        let mut resets = match data.password_resets.lock() {
            Ok(guard) => guard,
            Err(_) => return error_response(StatusCode::INTERNAL_SERVER_ERROR, "reset store unavailable"),
        };
        resets.insert(role_key(role, &email), OtpEntry { code, expires_at });
    }

    HttpResponse::Ok().json(MessageResponse {
        message: "if the account exists, a reset code was sent".to_string(),
    })
}

pub async fn password_reset_confirm(
    role: UserRole,
    data: web::Data<AppState>,
    payload: web::Json<PasswordResetVerifyRequest>,
) -> HttpResponse {
    let email = normalize_email(&payload.email);
    if email.is_empty() || payload.code.trim().is_empty() {
        return error_response(StatusCode::BAD_REQUEST, "email and code are required");
    }
    if let Err(resp) = validate_email(&email) {
        return resp;
    }
    if let Err(resp) = validate_password(&payload.new_password) {
        return resp;
    }

    let key = role_key(role.clone(), &email);
    let mut resets = match data.password_resets.lock() {
        Ok(guard) => guard,
        Err(_) => return error_response(StatusCode::INTERNAL_SERVER_ERROR, "reset store unavailable"),
    };
    let entry = match resets.get(&key) {
        Some(entry) => entry.clone(),
        None => return error_response(StatusCode::UNAUTHORIZED, "reset code not found"),
    };
    if entry.expires_at < SystemTime::now() {
        resets.remove(&key);
        return error_response(StatusCode::UNAUTHORIZED, "reset code expired");
    }
    if entry.code != payload.code.trim() {
        return error_response(StatusCode::UNAUTHORIZED, "reset code invalid");
    }
    resets.remove(&key);
    drop(resets);

    let password_hash = match hash(&payload.new_password, DEFAULT_COST) {
        Ok(hash) => hash,
        Err(_) => return error_response(StatusCode::INTERNAL_SERVER_ERROR, "hashing failed"),
    };
    let result = match sqlx::query(
        "UPDATE users SET password_hash = $1, updated_at = NOW() WHERE email = $2 AND role = $3",
    )
    .bind(&password_hash)
    .bind(&email)
    .bind(role)
    .execute(&data.db)
    .await
    {
        Ok(result) => result,
        Err(err) => return db_error_response(err),
    };
    if result.rows_affected() == 0 {
        return error_response(StatusCode::NOT_FOUND, "user not found");
    }

    HttpResponse::Ok().json(MessageResponse {
        message: "password reset".to_string(),
    })
}
