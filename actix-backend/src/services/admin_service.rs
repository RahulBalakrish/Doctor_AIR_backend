use chrono::{NaiveDate, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::{ApiError, Result};
use crate::models::{
    AdminUser, Announcement, AuditLog, CreateAdminRequest, CreateAnnouncementRequest,
    CreateSupportTicketRequest, CreateUserReportRequest, DoctorVerification, ModerationAction,
    ModerationLog, PlatformMetrics, ReviewUserReportRequest, SupportTicket, UpdateAdminRequest,
    UpdateAnnouncementRequest, UpdateSupportTicketRequest, UserReport, VerifyDoctorRequest,
};

#[derive(Clone)]
pub struct AdminService {
    db: PgPool,
}

impl AdminService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    // ============ ADMIN MANAGEMENT ============

    pub async fn create_admin(&self, req: CreateAdminRequest) -> Result<AdminUser> {
        let admin = sqlx::query_as::<_, AdminUser>(
            "INSERT INTO admin_users (user_id, admin_role, permissions, is_active)
             VALUES ($1, $2, $3, TRUE)
             RETURNING *",
        )
        .bind(req.user_id)
        .bind(req.admin_role)
        .bind(req.permissions.unwrap_or_else(|| serde_json::json!({})))
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::ValidationError("Could not create admin".to_string()))?;

        Ok(admin)
    }

    pub async fn get_admin(&self, admin_id: Uuid) -> Result<AdminUser> {
        let admin = sqlx::query_as::<_, AdminUser>(
            "SELECT * FROM admin_users WHERE id = $1",
        )
        .bind(admin_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::ValidationError("Admin not found".to_string()))?;

        Ok(admin)
    }

    pub async fn get_admin_by_user(&self, user_id: Uuid) -> Result<AdminUser> {
        let admin = sqlx::query_as::<_, AdminUser>(
            "SELECT * FROM admin_users WHERE user_id = $1",
        )
        .bind(user_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::ValidationError("Admin not found".to_string()))?;

        Ok(admin)
    }

    pub async fn update_admin(&self, admin_id: Uuid, req: UpdateAdminRequest) -> Result<AdminUser> {
        let admin = self.get_admin(admin_id).await?;

        let admin_role = req.admin_role.unwrap_or(admin.admin_role);
        let permissions = req.permissions.unwrap_or(admin.permissions);
        let is_active = req.is_active.unwrap_or(admin.is_active);

        let updated = sqlx::query_as::<_, AdminUser>(
            "UPDATE admin_users SET admin_role = $1, permissions = $2, is_active = $3, updated_at = NOW()
             WHERE id = $4
             RETURNING *",
        )
        .bind(admin_role)
        .bind(permissions)
        .bind(is_active)
        .bind(admin_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(updated)
    }

    pub async fn list_admins(&self, limit: i64, offset: i64) -> Result<Vec<AdminUser>> {
        let admins = sqlx::query_as::<_, AdminUser>(
            "SELECT * FROM admin_users WHERE is_active = TRUE ORDER BY created_at DESC LIMIT $1 OFFSET $2",
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(admins)
    }

    // ============ USER REPORTS ============

    pub async fn create_user_report(&self, req: CreateUserReportRequest) -> Result<UserReport> {
        let report = sqlx::query_as::<_, UserReport>(
            "INSERT INTO user_reports (reported_user_id, reporter_id, reason, description, status)
             VALUES ($1, $2, $3, $4, 'pending')
             RETURNING *",
        )
        .bind(req.reported_user_id)
        .bind::<Option<Uuid>>(None)
        .bind(&req.reason)
        .bind(&req.description)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(report)
    }

    pub async fn get_user_reports(
        &self,
        status: Option<&str>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<UserReport>> {
        let query = if let Some(status) = status {
            sqlx::query_as::<_, UserReport>(
                "SELECT * FROM user_reports WHERE status = $1 ORDER BY created_at DESC LIMIT $2 OFFSET $3",
            )
            .bind(status)
            .bind(limit)
            .bind(offset)
            .fetch_all(&self.db)
            .await
        } else {
            sqlx::query_as::<_, UserReport>(
                "SELECT * FROM user_reports ORDER BY created_at DESC LIMIT $1 OFFSET $2",
            )
            .bind(limit)
            .bind(offset)
            .fetch_all(&self.db)
            .await
        };

        query.map_err(|_| ApiError::InternalServerError)
    }

    pub async fn review_user_report(
        &self,
        report_id: Uuid,
        admin_id: Uuid,
        req: ReviewUserReportRequest,
    ) -> Result<UserReport> {
        let updated = sqlx::query_as::<_, UserReport>(
            "UPDATE user_reports SET status = $1, reviewed_by = $2, review_notes = $3, updated_at = NOW()
             WHERE id = $4
             RETURNING *",
        )
        .bind(&req.status)
        .bind(admin_id)
        .bind(&req.review_notes)
        .bind(report_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        if let Some(action) = req.action {
            self.log_moderation(admin_id, action, "user_report", report_id, None, None)
                .await?;
        }

        Ok(updated)
    }

    // ============ DOCTOR VERIFICATION ============

    pub async fn get_pending_verifications(&self) -> Result<Vec<DoctorVerification>> {
        let verifications = sqlx::query_as::<_, DoctorVerification>(
            "SELECT * FROM doctor_verifications WHERE status = 'pending' ORDER BY created_at ASC",
        )
        .fetch_all(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(verifications)
    }

    pub async fn verify_doctor(
        &self,
        admin_id: Uuid,
        req: VerifyDoctorRequest,
    ) -> Result<DoctorVerification> {
        let verification = sqlx::query_as::<_, DoctorVerification>(
            "INSERT INTO doctor_verifications (doctor_id, status, license_number, license_expiry, verification_notes, verified_by)
             VALUES ($1, $2, $3, $4, $5, $6)
             ON CONFLICT (doctor_id) DO UPDATE
             SET status = EXCLUDED.status, license_number = EXCLUDED.license_number,
                 license_expiry = EXCLUDED.license_expiry, verification_notes = EXCLUDED.verification_notes,
                 verified_by = EXCLUDED.verified_by, updated_at = NOW()
             RETURNING *",
        )
        .bind(req.doctor_id)
        .bind(&req.status)
        .bind(&req.license_number)
        .bind(req.license_expiry)
        .bind(&req.verification_notes)
        .bind(admin_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        if req.status == "approved" {
            sqlx::query("UPDATE users SET is_verified = TRUE WHERE id = $1")
                .bind(req.doctor_id)
                .execute(&self.db)
                .await
                .map_err(|_| ApiError::InternalServerError)?;
        }

        self.log_moderation(
            admin_id,
            if req.status == "approved" {
                ModerationAction::Approve
            } else {
                ModerationAction::Reject
            },
            "doctor_verification",
            req.doctor_id,
            Some(&req.status),
            None,
        )
        .await?;

        Ok(verification)
    }

    // ============ MODERATION ============

    async fn log_moderation(
        &self,
        admin_id: Uuid,
        action: ModerationAction,
        target_type: &str,
        target_id: Uuid,
        reason: Option<&str>,
        details: Option<serde_json::Value>,
    ) -> Result<()> {
        sqlx::query(
            "INSERT INTO moderation_logs (admin_id, action, target_type, target_id, reason, details)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(admin_id)
        .bind(action)
        .bind(target_type)
        .bind(target_id)
        .bind(reason)
        .bind(details)
        .execute(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(())
    }

    #[allow(dead_code)]
    pub async fn get_moderation_logs(&self, limit: i64, offset: i64) -> Result<Vec<ModerationLog>> {
        let logs = sqlx::query_as::<_, ModerationLog>(
            "SELECT * FROM moderation_logs ORDER BY created_at DESC LIMIT $1 OFFSET $2",
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(logs)
    }

    // ============ PLATFORM METRICS ============

    pub async fn get_dashboard_stats(
        &self,
    ) -> Result<(i64, i64, i64, i64, i64, i64, Option<f64>, i64, i64, i64, i64)> {
        let stats = sqlx::query_as::<_, (i64, i64, i64, i64, i64, i64, Option<f64>, i64, i64, i64, i64)>(
            "SELECT
                (SELECT COUNT(*) FROM users) as total_users,
                (SELECT COUNT(*) FROM users WHERE role = 'doctor' OR role = 'physician') as total_doctors,
                (SELECT COUNT(*) FROM users WHERE role = 'patient') as total_patients,
                (SELECT COUNT(*) FROM appointments) as total_appointments,
                (SELECT COUNT(*) FROM appointments WHERE status = 'completed') as completed_appointments,
                (SELECT COUNT(*) FROM appointments WHERE status = 'cancelled') as cancelled_appointments,
                (SELECT AVG(rating)::float8 FROM doctor_reviews) as avg_rating,
                (SELECT COUNT(*) FROM doctor_verifications WHERE status = 'pending') as pending_verifications,
                (SELECT COUNT(*) FROM user_reports WHERE status = 'pending') as pending_reports,
                (SELECT COUNT(*) FROM support_tickets WHERE status = 'open') as open_tickets,
                (SELECT COUNT(*) FROM admin_users WHERE is_active = TRUE) as active_admins",
        )
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(stats)
    }

    #[allow(dead_code)]
    pub async fn get_metrics_for_date(&self, date: NaiveDate) -> Result<Option<PlatformMetrics>> {
        let metrics = sqlx::query_as::<_, PlatformMetrics>(
            "SELECT * FROM platform_metrics WHERE date = $1",
        )
        .bind(date)
        .fetch_optional(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(metrics)
    }

    // ============ ANNOUNCEMENTS ============

    pub async fn create_announcement(
        &self,
        admin_id: Uuid,
        req: CreateAnnouncementRequest,
    ) -> Result<Announcement> {
        let announcement = sqlx::query_as::<_, Announcement>(
            "INSERT INTO announcements (title, body, announcement_type, priority, start_date, end_date, created_by, is_active)
             VALUES ($1, $2, $3, $4, $5, $6, $7, TRUE)
             RETURNING *",
        )
        .bind(&req.title)
        .bind(&req.body)
        .bind(&req.announcement_type)
        .bind(req.priority.unwrap_or(0))
        .bind(req.start_date)
        .bind(req.end_date)
        .bind(admin_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(announcement)
    }

    pub async fn get_announcements(&self, limit: i64, offset: i64) -> Result<Vec<Announcement>> {
        let announcements = sqlx::query_as::<_, Announcement>(
            "SELECT * FROM announcements WHERE is_active = TRUE ORDER BY priority DESC, created_at DESC LIMIT $1 OFFSET $2",
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(announcements)
    }

    pub async fn update_announcement(
        &self,
        announcement_id: Uuid,
        req: UpdateAnnouncementRequest,
    ) -> Result<Announcement> {
        let _announcement = sqlx::query_as::<_, Announcement>(
            "SELECT * FROM announcements WHERE id = $1",
        )
        .bind(announcement_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::ValidationError("Announcement not found".to_string()))?;

        let updated = sqlx::query_as::<_, Announcement>(
            "UPDATE announcements SET title = COALESCE($1, title), body = COALESCE($2, body),
                                      is_active = COALESCE($3, is_active), priority = COALESCE($4, priority),
                                      updated_at = NOW()
             WHERE id = $5
             RETURNING *",
        )
        .bind(req.title)
        .bind(req.body)
        .bind(req.is_active)
        .bind(req.priority)
        .bind(announcement_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(updated)
    }

    // ============ SUPPORT TICKETS ============

    pub async fn create_support_ticket(
        &self,
        user_id: Option<Uuid>,
        req: CreateSupportTicketRequest,
    ) -> Result<SupportTicket> {
        let priority = req.priority.unwrap_or_else(|| "medium".to_string());

        let ticket = sqlx::query_as::<_, SupportTicket>(
            "INSERT INTO support_tickets (user_id, subject, description, category, priority, status)
             VALUES ($1, $2, $3, $4, $5, 'open')
             RETURNING *",
        )
        .bind(user_id)
        .bind(&req.subject)
        .bind(&req.description)
        .bind(&req.category)
        .bind(&priority)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(ticket)
    }

    pub async fn get_support_tickets(
        &self,
        status: Option<&str>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<SupportTicket>> {
        let query = if let Some(status) = status {
            sqlx::query_as::<_, SupportTicket>(
                "SELECT * FROM support_tickets WHERE status = $1 ORDER BY priority DESC, created_at DESC LIMIT $2 OFFSET $3",
            )
            .bind(status)
            .bind(limit)
            .bind(offset)
            .fetch_all(&self.db)
            .await
        } else {
            sqlx::query_as::<_, SupportTicket>(
                "SELECT * FROM support_tickets ORDER BY priority DESC, created_at DESC LIMIT $1 OFFSET $2",
            )
            .bind(limit)
            .bind(offset)
            .fetch_all(&self.db)
            .await
        };

        query.map_err(|_| ApiError::InternalServerError)
    }

    pub async fn update_support_ticket(
        &self,
        ticket_id: Uuid,
        req: UpdateSupportTicketRequest,
    ) -> Result<SupportTicket> {
        let ticket = sqlx::query_as::<_, SupportTicket>(
            "SELECT * FROM support_tickets WHERE id = $1",
        )
        .bind(ticket_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::ValidationError("Ticket not found".to_string()))?;

        let status = req.status.as_deref().unwrap_or(&ticket.status);
        let resolved_at = if status == "resolved" {
            Some(Utc::now())
        } else {
            ticket.resolved_at
        };

        let updated = sqlx::query_as::<_, SupportTicket>(
            "UPDATE support_tickets SET status = $1, priority = COALESCE($2, priority),
                                        assigned_to = COALESCE($3, assigned_to),
                                        resolution_notes = COALESCE($4, resolution_notes),
                                        resolved_at = COALESCE($5, resolved_at),
                                        updated_at = NOW()
             WHERE id = $6
             RETURNING *",
        )
        .bind(status)
        .bind(&req.priority)
        .bind(req.assigned_to)
        .bind(&req.resolution_notes)
        .bind(resolved_at)
        .bind(ticket_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(updated)
    }

    // ============ AUDIT LOGS ============

    pub async fn log_audit(
        &self,
        admin_id: Option<Uuid>,
        action: &str,
        resource_type: &str,
        resource_id: Option<Uuid>,
        old_values: Option<serde_json::Value>,
        new_values: Option<serde_json::Value>,
    ) -> Result<()> {
        sqlx::query(
            "INSERT INTO audit_logs (admin_id, action, resource_type, resource_id, old_values, new_values)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(admin_id)
        .bind(action)
        .bind(resource_type)
        .bind(resource_id)
        .bind(old_values)
        .bind(new_values)
        .execute(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(())
    }

    pub async fn get_audit_logs(&self, limit: i64, offset: i64) -> Result<Vec<AuditLog>> {
        let logs = sqlx::query_as::<_, AuditLog>(
            "SELECT * FROM audit_logs ORDER BY created_at DESC LIMIT $1 OFFSET $2",
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(logs)
    }
}
