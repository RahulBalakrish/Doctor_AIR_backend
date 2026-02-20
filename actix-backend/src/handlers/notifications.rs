use actix_web::{web, HttpResponse};
use serde_json::json;

use crate::errors::{ApiError, Result};
use crate::middleware::auth::AuthExtractor;
use crate::models::{
    AddEmailBlacklistRequest, AddSmsBlacklistRequest, CreateEmailTemplateRequest, MessageResponse,
    SendBulkEmailRequest, SendEmailRequest, SendSmsRequest, SendTemplatedEmailRequest,
    UpdateEmailTemplateRequest, UserRole,
};
use crate::state::AppState;

async fn ensure_admin(data: &AppState, claims: &AuthExtractor) -> Result<()> {
    let admin = data
        .admin_service
        .get_admin_by_user(claims.claims.sub)
        .await
        .map_err(|_| ApiError::Unauthorized)?;

    if !admin.is_active {
        return Err(ApiError::Unauthorized);
    }

    Ok(())
}

async fn is_admin(data: &AppState, claims: &AuthExtractor) -> bool {
    data.admin_service
        .get_admin_by_user(claims.claims.sub)
        .await
        .map(|admin| admin.is_active)
        .unwrap_or(false)
}

// ============ EMAIL TEMPLATES ============

pub async fn create_email_template(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    payload: web::Json<CreateEmailTemplateRequest>,
) -> Result<HttpResponse> {
    ensure_admin(&data, &claims).await?;

    let template = data
        .notification_service
        .create_email_template(payload.into_inner())
        .await?;

    Ok(HttpResponse::Created().json(template))
}

pub async fn get_email_template(
    data: web::Data<AppState>,
    name: web::Path<String>,
) -> Result<HttpResponse> {
    let template = data
        .notification_service
        .get_email_template(&name.into_inner())
        .await?;

    Ok(HttpResponse::Ok().json(template))
}

pub async fn list_email_templates(
    data: web::Data<AppState>,
    web::Query(params): web::Query<std::collections::HashMap<String, String>>,
) -> Result<HttpResponse> {
    let limit = params
        .get("limit")
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(50);

    let offset = params
        .get("offset")
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(0);

    let templates = data
        .notification_service
        .list_email_templates(limit, offset)
        .await?;

    Ok(HttpResponse::Ok().json(json!({
        "templates": templates,
        "count": templates.len()
    })))
}

pub async fn update_email_template(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    template_id: web::Path<uuid::Uuid>,
    payload: web::Json<UpdateEmailTemplateRequest>,
) -> Result<HttpResponse> {
    ensure_admin(&data, &claims).await?;

    let template = data
        .notification_service
        .update_email_template(template_id.into_inner(), payload.into_inner())
        .await?;

    Ok(HttpResponse::Ok().json(template))
}

// ============ SEND EMAIL ============

pub async fn send_email(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    payload: web::Json<SendEmailRequest>,
) -> Result<HttpResponse> {
    ensure_admin(&data, &claims).await?;

    let email_log = data
        .notification_service
        .send_email(payload.into_inner())
        .await?;

    Ok(HttpResponse::Created().json(json!({
        "id": email_log.id,
        "recipient_email": email_log.recipient_email,
        "status": email_log.status,
        "message": "Email queued for sending"
    })))
}

pub async fn send_templated_email(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    payload: web::Json<SendTemplatedEmailRequest>,
) -> Result<HttpResponse> {
    ensure_admin(&data, &claims).await?;

    let email_log = data
        .notification_service
        .send_templated_email(payload.into_inner())
        .await?;

    Ok(HttpResponse::Created().json(json!({
        "id": email_log.id,
        "recipient_email": email_log.recipient_email,
        "status": email_log.status,
        "message": "Email queued for sending"
    })))
}

pub async fn send_bulk_email(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    payload: web::Json<SendBulkEmailRequest>,
) -> Result<HttpResponse> {
    ensure_admin(&data, &claims).await?;

    let email_logs = data
        .notification_service
        .send_bulk_email(payload.into_inner())
        .await?;

    Ok(HttpResponse::Created().json(json!({
        "count": email_logs.len(),
        "status": "queued",
        "message": format!("{} emails queued for sending", email_logs.len())
    })))
}

pub async fn get_email_logs(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    web::Query(params): web::Query<std::collections::HashMap<String, String>>,
) -> Result<HttpResponse> {
    ensure_admin(&data, &claims).await?;

    let status = params.get("status").map(|value| value.as_str());
    let limit = params
        .get("limit")
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(50);

    let offset = params
        .get("offset")
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(0);

    let logs = data
        .notification_service
        .get_email_logs(status, limit, offset)
        .await?;

    Ok(HttpResponse::Ok().json(json!({
        "logs": logs,
        "count": logs.len()
    })))
}

// ============ SEND SMS ============

pub async fn send_sms(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    payload: web::Json<SendSmsRequest>,
) -> Result<HttpResponse> {
    ensure_admin(&data, &claims).await?;

    let sms_log = data
        .notification_service
        .send_sms(payload.into_inner())
        .await?;

    Ok(HttpResponse::Created().json(json!({
        "id": sms_log.id,
        "phone_number": sms_log.phone_number,
        "status": sms_log.status,
        "message": "SMS queued for sending"
    })))
}

pub async fn get_sms_logs(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    web::Query(params): web::Query<std::collections::HashMap<String, String>>,
) -> Result<HttpResponse> {
    ensure_admin(&data, &claims).await?;

    let status = params.get("status").map(|value| value.as_str());
    let limit = params
        .get("limit")
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(50);

    let offset = params
        .get("offset")
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(0);

    let logs = data
        .notification_service
        .get_sms_logs(status, limit, offset)
        .await?;

    Ok(HttpResponse::Ok().json(json!({
        "logs": logs,
        "count": logs.len()
    })))
}

// ============ EMAIL BLACKLIST ============

pub async fn add_email_blacklist(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    payload: web::Json<AddEmailBlacklistRequest>,
) -> Result<HttpResponse> {
    if !is_admin(&data, &claims).await && claims.claims.role != UserRole::Patient {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    let blacklist = data
        .notification_service
        .add_email_blacklist(payload.into_inner())
        .await?;

    Ok(HttpResponse::Created().json(json!({
        "email": blacklist.email,
        "reason": blacklist.reason,
        "message": "Email added to blacklist"
    })))
}

pub async fn remove_email_blacklist(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    email: web::Path<String>,
) -> Result<HttpResponse> {
    ensure_admin(&data, &claims).await?;

    data.notification_service
        .remove_email_blacklist(&email.into_inner())
        .await?;

    Ok(HttpResponse::Ok().json(MessageResponse {
        message: "Email removed from blacklist".to_string(),
    }))
}

// ============ SMS BLACKLIST ============

pub async fn add_sms_blacklist(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    payload: web::Json<AddSmsBlacklistRequest>,
) -> Result<HttpResponse> {
    if !is_admin(&data, &claims).await && claims.claims.role != UserRole::Patient {
        return Err(crate::errors::ApiError::Unauthorized);
    }

    let blacklist = data
        .notification_service
        .add_sms_blacklist(payload.into_inner())
        .await?;

    Ok(HttpResponse::Created().json(json!({
        "phone_number": blacklist.phone_number,
        "reason": blacklist.reason,
        "message": "Phone number added to blacklist"
    })))
}

pub async fn remove_sms_blacklist(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    phone_number: web::Path<String>,
) -> Result<HttpResponse> {
    ensure_admin(&data, &claims).await?;

    data.notification_service
        .remove_sms_blacklist(&phone_number.into_inner())
        .await?;

    Ok(HttpResponse::Ok().json(MessageResponse {
        message: "Phone number removed from blacklist".to_string(),
    }))
}

// ============ STATISTICS ============

pub async fn get_email_statistics(
    data: web::Data<AppState>,
    claims: AuthExtractor,
) -> Result<HttpResponse> {
    ensure_admin(&data, &claims).await?;

    let (sent, failed, pending) = data.notification_service.get_email_statistics().await?;

    Ok(HttpResponse::Ok().json(json!({
        "total_sent": sent,
        "total_failed": failed,
        "pending": pending
    })))
}

pub async fn get_sms_statistics(
    data: web::Data<AppState>,
    claims: AuthExtractor,
) -> Result<HttpResponse> {
    ensure_admin(&data, &claims).await?;

    let (sent, failed, pending) = data.notification_service.get_sms_statistics().await?;

    Ok(HttpResponse::Ok().json(json!({
        "total_sent": sent,
        "total_failed": failed,
        "pending": pending
    })))
}
