use actix_web::{web, HttpResponse};
use serde_json::json;

use crate::errors::{ApiError, Result};
use crate::middleware::auth::AuthExtractor;
use crate::models::{
    AdminRole, CreateAdminRequest, CreateAnnouncementRequest, CreateSupportTicketRequest,
    CreateUserReportRequest, DashboardStatsResponse, ReviewUserReportRequest,
    UpdateAdminRequest, UpdateAnnouncementRequest, UpdateSupportTicketRequest, UserRole,
    VerifyDoctorRequest,
};
use crate::state::AppState;

async fn verify_admin_role(
    data: &AppState,
    claims: &AuthExtractor,
    required_role: AdminRole,
) -> Result<()> {
    let admin = data
        .admin_service
        .get_admin_by_user(claims.claims.sub)
        .await
        .map_err(|_| ApiError::Unauthorized)?;

    if !admin.is_active {
        return Err(ApiError::Unauthorized);
    }

    let allowed = match required_role {
        AdminRole::SuperAdmin => matches!(admin.admin_role, AdminRole::SuperAdmin),
        AdminRole::Admin => matches!(admin.admin_role, AdminRole::SuperAdmin | AdminRole::Admin),
        AdminRole::Moderator => matches!(
            admin.admin_role,
            AdminRole::SuperAdmin | AdminRole::Admin | AdminRole::Moderator
        ),
        AdminRole::Support => true,
    };

    if !allowed {
        return Err(ApiError::Unauthorized);
    }

    Ok(())
}

// ============ DASHBOARD ============

pub async fn get_dashboard_stats(
    data: web::Data<AppState>,
    claims: AuthExtractor,
) -> Result<HttpResponse> {
    verify_admin_role(&data, &claims, AdminRole::Admin).await?;

    let (
        total_users,
        total_doctors,
        total_patients,
        total_appointments,
        completed_appointments,
        cancelled_appointments,
        avg_rating,
        pending_verifications,
        pending_reports,
        open_tickets,
        active_admins,
    ) = data.admin_service.get_dashboard_stats().await?;

    let stats = DashboardStatsResponse {
        total_users,
        total_doctors,
        total_patients,
        total_appointments,
        completed_appointments,
        cancelled_appointments,
        average_rating: avg_rating,
        pending_verifications,
        pending_reports,
        open_support_tickets: open_tickets,
        active_admins,
    };

    Ok(HttpResponse::Ok().json(stats))
}

// ============ ADMIN MANAGEMENT ============

pub async fn create_admin(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    payload: web::Json<CreateAdminRequest>,
) -> Result<HttpResponse> {
    verify_admin_role(&data, &claims, AdminRole::SuperAdmin).await?;

    let admin = data.admin_service.create_admin(payload.into_inner()).await?;

    Ok(HttpResponse::Created().json(admin))
}

pub async fn get_admin(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    admin_id: web::Path<uuid::Uuid>,
) -> Result<HttpResponse> {
    verify_admin_role(&data, &claims, AdminRole::Admin).await?;

    let admin = data.admin_service.get_admin(admin_id.into_inner()).await?;

    Ok(HttpResponse::Ok().json(admin))
}

pub async fn update_admin(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    admin_id: web::Path<uuid::Uuid>,
    payload: web::Json<UpdateAdminRequest>,
) -> Result<HttpResponse> {
    verify_admin_role(&data, &claims, AdminRole::SuperAdmin).await?;

    let admin_id = admin_id.into_inner();
    let admin = data
        .admin_service
        .update_admin(admin_id, payload.into_inner())
        .await?;

    let _ = data
        .admin_service
        .log_audit(
            Some(claims.claims.sub),
            "update_admin",
            "admin_user",
            Some(admin_id),
            None,
            None,
        )
        .await;

    Ok(HttpResponse::Ok().json(admin))
}

pub async fn list_admins(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    web::Query(params): web::Query<std::collections::HashMap<String, String>>,
) -> Result<HttpResponse> {
    verify_admin_role(&data, &claims, AdminRole::Admin).await?;

    let limit = params
        .get("limit")
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(50);

    let offset = params
        .get("offset")
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(0);

    let admins = data.admin_service.list_admins(limit, offset).await?;

    Ok(HttpResponse::Ok().json(json!({
        "admins": admins,
        "count": admins.len()
    })))
}

// ============ USER REPORTS ============

pub async fn create_user_report(
    data: web::Data<AppState>,
    payload: web::Json<CreateUserReportRequest>,
) -> Result<HttpResponse> {
    let report = data
        .admin_service
        .create_user_report(payload.into_inner())
        .await?;

    Ok(HttpResponse::Created().json(report))
}

pub async fn get_user_reports(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    web::Query(params): web::Query<std::collections::HashMap<String, String>>,
) -> Result<HttpResponse> {
    verify_admin_role(&data, &claims, AdminRole::Moderator).await?;

    let status = params.get("status").map(|value| value.as_str());
    let limit = params
        .get("limit")
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(50);

    let offset = params
        .get("offset")
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(0);

    let reports = data
        .admin_service
        .get_user_reports(status, limit, offset)
        .await?;

    Ok(HttpResponse::Ok().json(json!({
        "reports": reports,
        "count": reports.len()
    })))
}

pub async fn review_user_report(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    report_id: web::Path<uuid::Uuid>,
    payload: web::Json<ReviewUserReportRequest>,
) -> Result<HttpResponse> {
    verify_admin_role(&data, &claims, AdminRole::Moderator).await?;

    let report_id = report_id.into_inner();
    let report = data
        .admin_service
        .review_user_report(report_id, claims.claims.sub, payload.into_inner())
        .await?;

    let _ = data
        .admin_service
        .log_audit(
            Some(claims.claims.sub),
            "review_user_report",
            "user_report",
            Some(report_id),
            None,
            None,
        )
        .await;

    Ok(HttpResponse::Ok().json(report))
}

// ============ DOCTOR VERIFICATION ============

pub async fn get_pending_verifications(
    data: web::Data<AppState>,
    claims: AuthExtractor,
) -> Result<HttpResponse> {
    verify_admin_role(&data, &claims, AdminRole::Admin).await?;

    let verifications = data.admin_service.get_pending_verifications().await?;

    Ok(HttpResponse::Ok().json(json!({
        "verifications": verifications,
        "count": verifications.len()
    })))
}

pub async fn verify_doctor(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    payload: web::Json<VerifyDoctorRequest>,
) -> Result<HttpResponse> {
    verify_admin_role(&data, &claims, AdminRole::Admin).await?;

    let verification = data
        .admin_service
        .verify_doctor(claims.claims.sub, payload.into_inner())
        .await?;

    let _ = data
        .admin_service
        .log_audit(
            Some(claims.claims.sub),
            "verify_doctor",
            "doctor_verification",
            Some(verification.doctor_id),
            None,
            None,
        )
        .await;

    Ok(HttpResponse::Ok().json(verification))
}

// ============ MODERATION LOGS ============

#[allow(dead_code)]
pub async fn get_moderation_logs(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    web::Query(params): web::Query<std::collections::HashMap<String, String>>,
) -> Result<HttpResponse> {
    verify_admin_role(&data, &claims, AdminRole::Moderator).await?;

    let limit = params
        .get("limit")
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(50);

    let offset = params
        .get("offset")
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(0);

    let logs = data.admin_service.get_moderation_logs(limit, offset).await?;

    Ok(HttpResponse::Ok().json(json!({
        "logs": logs,
        "count": logs.len()
    })))
}

// ============ ANNOUNCEMENTS ============

pub async fn create_announcement(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    payload: web::Json<CreateAnnouncementRequest>,
) -> Result<HttpResponse> {
    verify_admin_role(&data, &claims, AdminRole::Admin).await?;

    let announcement = data
        .admin_service
        .create_announcement(claims.claims.sub, payload.into_inner())
        .await?;

    let _ = data
        .admin_service
        .log_audit(
            Some(claims.claims.sub),
            "create_announcement",
            "announcement",
            Some(announcement.id),
            None,
            None,
        )
        .await;

    Ok(HttpResponse::Created().json(announcement))
}

pub async fn get_announcements(
    data: web::Data<AppState>,
    web::Query(params): web::Query<std::collections::HashMap<String, String>>,
) -> Result<HttpResponse> {
    let limit = params
        .get("limit")
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(10);

    let offset = params
        .get("offset")
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(0);

    let announcements = data.admin_service.get_announcements(limit, offset).await?;

    Ok(HttpResponse::Ok().json(json!({
        "announcements": announcements,
        "count": announcements.len()
    })))
}

pub async fn update_announcement(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    announcement_id: web::Path<uuid::Uuid>,
    payload: web::Json<UpdateAnnouncementRequest>,
) -> Result<HttpResponse> {
    verify_admin_role(&data, &claims, AdminRole::Admin).await?;

    let announcement_id = announcement_id.into_inner();
    let announcement = data
        .admin_service
        .update_announcement(announcement_id, payload.into_inner())
        .await?;

    let _ = data
        .admin_service
        .log_audit(
            Some(claims.claims.sub),
            "update_announcement",
            "announcement",
            Some(announcement_id),
            None,
            None,
        )
        .await;

    Ok(HttpResponse::Ok().json(announcement))
}

// ============ SUPPORT TICKETS ============

pub async fn create_support_ticket(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    payload: web::Json<CreateSupportTicketRequest>,
) -> Result<HttpResponse> {
    let user_id = if claims.claims.role == UserRole::Patient {
        Some(claims.claims.sub)
    } else {
        None
    };

    let ticket = data
        .admin_service
        .create_support_ticket(user_id, payload.into_inner())
        .await?;

    Ok(HttpResponse::Created().json(ticket))
}

pub async fn get_support_tickets(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    web::Query(params): web::Query<std::collections::HashMap<String, String>>,
) -> Result<HttpResponse> {
    verify_admin_role(&data, &claims, AdminRole::Support).await?;

    let status = params.get("status").map(|value| value.as_str());
    let limit = params
        .get("limit")
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(50);

    let offset = params
        .get("offset")
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(0);

    let tickets = data.admin_service.get_support_tickets(status, limit, offset).await?;

    Ok(HttpResponse::Ok().json(json!({
        "tickets": tickets,
        "count": tickets.len()
    })))
}

pub async fn update_support_ticket(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    ticket_id: web::Path<uuid::Uuid>,
    payload: web::Json<UpdateSupportTicketRequest>,
) -> Result<HttpResponse> {
    verify_admin_role(&data, &claims, AdminRole::Support).await?;

    let ticket_id = ticket_id.into_inner();
    let ticket = data
        .admin_service
        .update_support_ticket(ticket_id, payload.into_inner())
        .await?;

    let _ = data
        .admin_service
        .log_audit(
            Some(claims.claims.sub),
            "update_support_ticket",
            "support_ticket",
            Some(ticket_id),
            None,
            None,
        )
        .await;

    Ok(HttpResponse::Ok().json(ticket))
}

// ============ AUDIT LOGS ============

pub async fn get_audit_logs(
    data: web::Data<AppState>,
    claims: AuthExtractor,
    web::Query(params): web::Query<std::collections::HashMap<String, String>>,
) -> Result<HttpResponse> {
    verify_admin_role(&data, &claims, AdminRole::SuperAdmin).await?;

    let limit = params
        .get("limit")
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(50);

    let offset = params
        .get("offset")
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(0);

    let logs = data.admin_service.get_audit_logs(limit, offset).await?;

    Ok(HttpResponse::Ok().json(json!({
        "logs": logs,
        "count": logs.len()
    })))
}
