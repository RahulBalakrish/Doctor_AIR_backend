use actix_web::{web, HttpResponse};
use serde::Deserialize;
use serde_json::json;

use crate::errors::{ApiError, Result};
use crate::middleware::auth::AuthExtractor;
use crate::models::db::{
    NotificationStatus, RegisterPushTokenRequest, SendMessageRequest,
    UpdateNotificationPreferencesRequest,
};
use crate::state::AppState;

#[derive(Deserialize)]
pub(crate) struct Pagination {
    limit: Option<i64>,
    offset: Option<i64>,
}

#[derive(Deserialize)]
pub(crate) struct NotificationQuery {
    status: Option<String>,
    limit: Option<i64>,
    offset: Option<i64>,
}

fn parse_notification_status(value: &str) -> Result<NotificationStatus> {
    match value.trim().to_lowercase().as_str() {
        "unread" => Ok(NotificationStatus::Unread),
        "read" => Ok(NotificationStatus::Read),
        "archived" => Ok(NotificationStatus::Archived),
        _ => Err(ApiError::ValidationError("invalid notification status".to_string())),
    }
}

// ============ MESSAGES ============

pub async fn send_message(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    payload: web::Json<SendMessageRequest>,
) -> Result<HttpResponse> {
    let message = data
        .messaging_service
        .send_message(claims.claims.sub, payload.into_inner())
        .await?;
    Ok(HttpResponse::Created().json(message))
}

pub async fn get_unread_message_count(
    data: web::Data<AppState>,
    claims: AuthExtractor,
) -> Result<HttpResponse> {
    let count = data
        .messaging_service
        .get_unread_message_count(claims.claims.sub)
        .await?;
    Ok(HttpResponse::Ok().json(json!({ "count": count })))
}

// ============ CONVERSATIONS ============

pub async fn get_conversations(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    web::Query(params): web::Query<Pagination>,
) -> Result<HttpResponse> {
    let limit = params.limit.unwrap_or(50);
    let offset = params.offset.unwrap_or(0);
    let conversations = data
        .messaging_service
        .get_user_conversations(claims.claims.sub, limit, offset)
        .await?;
    Ok(HttpResponse::Ok().json(conversations))
}

pub async fn get_conversation(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    other_user_id: web::Path<uuid::Uuid>,
    web::Query(params): web::Query<Pagination>,
) -> Result<HttpResponse> {
    let limit = params.limit.unwrap_or(50);
    let offset = params.offset.unwrap_or(0);
    let messages = data
        .messaging_service
        .get_conversation_messages(claims.claims.sub, other_user_id.into_inner(), limit, offset)
        .await?;
    Ok(HttpResponse::Ok().json(messages))
}

pub async fn mark_message_as_read(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    message_id: web::Path<uuid::Uuid>,
) -> Result<HttpResponse> {
    let message = data
        .messaging_service
        .mark_message_as_read(message_id.into_inner())
        .await?;
    if message.recipient_id != claims.claims.sub {
        return Err(ApiError::Unauthorized);
    }
    Ok(HttpResponse::Ok().json(message))
}

// ============ NOTIFICATIONS ============

pub async fn get_notifications(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    web::Query(params): web::Query<NotificationQuery>,
) -> Result<HttpResponse> {
    let status = match params.status.as_deref() {
        Some(value) => Some(parse_notification_status(value)?),
        None => None,
    };
    let limit = params.limit.unwrap_or(50);
    let offset = params.offset.unwrap_or(0);
    let notifications = data
        .messaging_service
        .get_user_notifications(claims.claims.sub, status, limit, offset)
        .await?;
    Ok(HttpResponse::Ok().json(notifications))
}

pub async fn get_unread_count(
    data: web::Data<AppState>,
    claims: AuthExtractor,
) -> Result<HttpResponse> {
    let count = data
        .messaging_service
        .get_unread_notification_count(claims.claims.sub)
        .await?;
    Ok(HttpResponse::Ok().json(json!({ "count": count })))
}

pub async fn mark_notification_as_read(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    notification_id: web::Path<uuid::Uuid>,
) -> Result<HttpResponse> {
    let notification = data
        .messaging_service
        .mark_notification_as_read(notification_id.into_inner())
        .await?;
    if notification.user_id != claims.claims.sub {
        return Err(ApiError::Unauthorized);
    }
    Ok(HttpResponse::Ok().json(notification))
}

// ============ NOTIFICATION PREFERENCES ============

pub async fn get_notification_preferences(
    data: web::Data<AppState>,
    claims: AuthExtractor,
) -> Result<HttpResponse> {
    let prefs = data
        .messaging_service
        .get_notification_preferences(claims.claims.sub)
        .await?;
    Ok(HttpResponse::Ok().json(prefs))
}

pub async fn update_notification_preferences(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    payload: web::Json<UpdateNotificationPreferencesRequest>,
) -> Result<HttpResponse> {
    let prefs = data
        .messaging_service
        .update_notification_preferences(claims.claims.sub, payload.into_inner())
        .await?;
    Ok(HttpResponse::Ok().json(prefs))
}

// ============ PUSH TOKENS ============

pub async fn register_push_token(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    payload: web::Json<RegisterPushTokenRequest>,
) -> Result<HttpResponse> {
    let token = data
        .messaging_service
        .register_push_token(claims.claims.sub, payload.into_inner())
        .await?;
    Ok(HttpResponse::Created().json(token))
}

pub async fn get_push_tokens(
    data: web::Data<AppState>,
    claims: AuthExtractor,
) -> Result<HttpResponse> {
    let tokens = data
        .messaging_service
        .get_user_push_tokens(claims.claims.sub)
        .await?;
    Ok(HttpResponse::Ok().json(tokens))
}

pub async fn deactivate_push_token(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    token_id: web::Path<uuid::Uuid>,
) -> Result<HttpResponse> {
    let tokens = data
        .messaging_service
        .get_user_push_tokens(claims.claims.sub)
        .await?;
    let token_id = token_id.into_inner();
    if !tokens.iter().any(|token| token.id == token_id) {
        return Err(ApiError::Unauthorized);
    }
    data.messaging_service.deactivate_push_token(token_id).await?;
    Ok(HttpResponse::Ok().json(json!({ "message": "push token deactivated" })))
}
