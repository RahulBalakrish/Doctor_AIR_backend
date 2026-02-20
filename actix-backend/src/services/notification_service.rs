use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::{ApiError, Result};
use crate::models::{
    AddEmailBlacklistRequest, AddSmsBlacklistRequest, CreateEmailTemplateRequest, EmailBlacklist,
    EmailLog, EmailTemplate, NotificationQueue, SendBulkEmailRequest, SendEmailRequest,
    SendSmsRequest, SendTemplatedEmailRequest, SmsBlacklist, SmsLog, UpdateEmailTemplateRequest,
};

#[derive(Clone)]
pub struct NotificationService {
    db: PgPool,
}

impl NotificationService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    // ============ EMAIL TEMPLATES ============

    pub async fn create_email_template(
        &self,
        req: CreateEmailTemplateRequest,
    ) -> Result<EmailTemplate> {
        let template = sqlx::query_as::<_, EmailTemplate>(
            "INSERT INTO email_templates (name, subject, body, variables, is_active)
             VALUES ($1, $2, $3, $4, TRUE)
             RETURNING *",
        )
        .bind(&req.name)
        .bind(&req.subject)
        .bind(&req.body)
        .bind(req.variables)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::ValidationError("Could not create template".to_string()))?;

        Ok(template)
    }

    pub async fn get_email_template(&self, name: &str) -> Result<EmailTemplate> {
        let template = sqlx::query_as::<_, EmailTemplate>(
            "SELECT * FROM email_templates WHERE name = $1 AND is_active = TRUE",
        )
        .bind(name)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::ValidationError("Template not found".to_string()))?;

        Ok(template)
    }

    pub async fn list_email_templates(
        &self,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<EmailTemplate>> {
        let templates = sqlx::query_as::<_, EmailTemplate>(
            "SELECT * FROM email_templates WHERE is_active = TRUE ORDER BY created_at DESC LIMIT $1 OFFSET $2",
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(templates)
    }

    pub async fn update_email_template(
        &self,
        template_id: Uuid,
        req: UpdateEmailTemplateRequest,
    ) -> Result<EmailTemplate> {
        let _template = sqlx::query_as::<_, EmailTemplate>(
            "SELECT * FROM email_templates WHERE id = $1",
        )
        .bind(template_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::ValidationError("Template not found".to_string()))?;

        let updated = sqlx::query_as::<_, EmailTemplate>(
            "UPDATE email_templates SET subject = COALESCE($1, subject), body = COALESCE($2, body),
                                        variables = COALESCE($3, variables), is_active = COALESCE($4, is_active),
                                        updated_at = NOW()
             WHERE id = $5
             RETURNING *",
        )
        .bind(req.subject)
        .bind(req.body)
        .bind(req.variables)
        .bind(req.is_active)
        .bind(template_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(updated)
    }

    // ============ EMAIL SENDING ============

    pub async fn send_email(&self, req: SendEmailRequest) -> Result<EmailLog> {
        let is_blacklisted = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM email_blacklist WHERE email = $1",
        )
        .bind(&req.recipient_email)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        if is_blacklisted > 0 {
            return Err(ApiError::ValidationError("Email is blacklisted".to_string()));
        }

        let email_log = sqlx::query_as::<_, EmailLog>(
            "INSERT INTO email_logs (recipient_email, subject, template_name, status)
             VALUES ($1, $2, $3, 'pending')
             RETURNING *",
        )
        .bind(&req.recipient_email)
        .bind(&req.subject)
        .bind(&req.template_name)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        self.queue_notification(
            "email",
            None,
            &req.recipient_email,
            Some(&req.subject),
            &req.body,
            req.template_name.as_deref(),
            req.template_variables,
        )
        .await?;

        Ok(email_log)
    }

    pub async fn send_templated_email(&self, req: SendTemplatedEmailRequest) -> Result<EmailLog> {
        let is_blacklisted = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM email_blacklist WHERE email = $1",
        )
        .bind(&req.recipient_email)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        if is_blacklisted > 0 {
            return Err(ApiError::ValidationError("Email is blacklisted".to_string()));
        }

        let template = self.get_email_template(&req.template_name).await?;

        let email_log = sqlx::query_as::<_, EmailLog>(
            "INSERT INTO email_logs (recipient_email, subject, template_name, status)
             VALUES ($1, $2, $3, 'pending')
             RETURNING *",
        )
        .bind(&req.recipient_email)
        .bind(&template.subject)
        .bind(&req.template_name)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        self.queue_notification(
            "email",
            None,
            &req.recipient_email,
            Some(&template.subject),
            &template.body,
            Some(&req.template_name),
            req.template_variables,
        )
        .await?;

        Ok(email_log)
    }

    pub async fn send_bulk_email(&self, req: SendBulkEmailRequest) -> Result<Vec<EmailLog>> {
        let mut logs = Vec::new();

        for email in req.recipient_emails {
            let is_blacklisted = sqlx::query_scalar::<_, i64>(
                "SELECT COUNT(*) FROM email_blacklist WHERE email = $1",
            )
            .bind(&email)
            .fetch_one(&self.db)
            .await
            .map_err(|_| ApiError::InternalServerError)?;

            if is_blacklisted > 0 {
                continue;
            }

            let email_log = sqlx::query_as::<_, EmailLog>(
                "INSERT INTO email_logs (recipient_email, subject, template_name, status)
                 VALUES ($1, $2, $3, 'pending')
                 RETURNING *",
            )
            .bind(&email)
            .bind(&req.subject)
            .bind(&req.template_name)
            .fetch_one(&self.db)
            .await
            .map_err(|_| ApiError::InternalServerError)?;

            self.queue_notification(
                "email",
                None,
                &email,
                Some(&req.subject),
                &req.body,
                req.template_name.as_deref(),
                req.template_variables.clone(),
            )
            .await?;

            logs.push(email_log);
        }

        Ok(logs)
    }

    pub async fn get_email_logs(
        &self,
        status: Option<&str>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<EmailLog>> {
        let query = if let Some(status) = status {
            sqlx::query_as::<_, EmailLog>(
                "SELECT * FROM email_logs WHERE status = $1 ORDER BY created_at DESC LIMIT $2 OFFSET $3",
            )
            .bind(status)
            .bind(limit)
            .bind(offset)
            .fetch_all(&self.db)
            .await
        } else {
            sqlx::query_as::<_, EmailLog>(
                "SELECT * FROM email_logs ORDER BY created_at DESC LIMIT $1 OFFSET $2",
            )
            .bind(limit)
            .bind(offset)
            .fetch_all(&self.db)
            .await
        };

        query.map_err(|_| ApiError::InternalServerError)
    }

    // ============ SMS SENDING ============

    pub async fn send_sms(&self, req: SendSmsRequest) -> Result<SmsLog> {
        let is_blacklisted = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM sms_blacklist WHERE phone_number = $1",
        )
        .bind(&req.phone_number)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        if is_blacklisted > 0 {
            return Err(ApiError::ValidationError("Phone number is blacklisted".to_string()));
        }

        let sms_log = sqlx::query_as::<_, SmsLog>(
            "INSERT INTO sms_logs (phone_number, message, status)
             VALUES ($1, $2, 'pending')
             RETURNING *",
        )
        .bind(&req.phone_number)
        .bind(&req.message)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        self.queue_notification("sms", None, &req.phone_number, None, &req.message, None, None)
            .await?;

        Ok(sms_log)
    }

    pub async fn get_sms_logs(
        &self,
        status: Option<&str>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<SmsLog>> {
        let query = if let Some(status) = status {
            sqlx::query_as::<_, SmsLog>(
                "SELECT * FROM sms_logs WHERE status = $1 ORDER BY created_at DESC LIMIT $2 OFFSET $3",
            )
            .bind(status)
            .bind(limit)
            .bind(offset)
            .fetch_all(&self.db)
            .await
        } else {
            sqlx::query_as::<_, SmsLog>(
                "SELECT * FROM sms_logs ORDER BY created_at DESC LIMIT $1 OFFSET $2",
            )
            .bind(limit)
            .bind(offset)
            .fetch_all(&self.db)
            .await
        };

        query.map_err(|_| ApiError::InternalServerError)
    }

    // ============ BLACKLIST ============

    pub async fn add_email_blacklist(&self, req: AddEmailBlacklistRequest) -> Result<EmailBlacklist> {
        let blacklist = sqlx::query_as::<_, EmailBlacklist>(
            "INSERT INTO email_blacklist (email, reason)
             VALUES ($1, $2)
             ON CONFLICT (email) DO NOTHING
             RETURNING *",
        )
        .bind(&req.email)
        .bind(&req.reason)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::ValidationError("Could not add to blacklist".to_string()))?;

        Ok(blacklist)
    }

    pub async fn add_sms_blacklist(&self, req: AddSmsBlacklistRequest) -> Result<SmsBlacklist> {
        let blacklist = sqlx::query_as::<_, SmsBlacklist>(
            "INSERT INTO sms_blacklist (phone_number, reason)
             VALUES ($1, $2)
             ON CONFLICT (phone_number) DO NOTHING
             RETURNING *",
        )
        .bind(&req.phone_number)
        .bind(&req.reason)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::ValidationError("Could not add to blacklist".to_string()))?;

        Ok(blacklist)
    }

    pub async fn remove_email_blacklist(&self, email: &str) -> Result<()> {
        sqlx::query("DELETE FROM email_blacklist WHERE email = $1")
            .bind(email)
            .execute(&self.db)
            .await
            .map_err(|_| ApiError::InternalServerError)?;

        Ok(())
    }

    pub async fn remove_sms_blacklist(&self, phone_number: &str) -> Result<()> {
        sqlx::query("DELETE FROM sms_blacklist WHERE phone_number = $1")
            .bind(phone_number)
            .execute(&self.db)
            .await
            .map_err(|_| ApiError::InternalServerError)?;

        Ok(())
    }

    // ============ NOTIFICATION QUEUE ============

    async fn queue_notification(
        &self,
        notification_type: &str,
        recipient_id: Option<Uuid>,
        recipient_address: &str,
        subject: Option<&str>,
        body: &str,
        template_name: Option<&str>,
        template_variables: Option<serde_json::Value>,
    ) -> Result<()> {
        sqlx::query(
            "INSERT INTO notification_queue (notification_type, recipient_id, recipient_address, subject, body, template_name, template_variables, status)
             VALUES ($1, $2, $3, $4, $5, $6, $7, 'pending')",
        )
        .bind(notification_type)
        .bind(recipient_id)
        .bind(recipient_address)
        .bind(subject)
        .bind(body)
        .bind(template_name)
        .bind(template_variables)
        .execute(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(())
    }

    #[allow(dead_code)]
    pub async fn get_pending_notifications(&self, limit: i64) -> Result<Vec<NotificationQueue>> {
        let notifications = sqlx::query_as::<_, NotificationQueue>(
            "SELECT * FROM notification_queue WHERE status = 'pending' ORDER BY created_at ASC LIMIT $1",
        )
        .bind(limit)
        .fetch_all(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(notifications)
    }

    #[allow(dead_code)]
    pub async fn update_notification_status(
        &self,
        notification_id: Uuid,
        status: &str,
        error_message: Option<&str>,
    ) -> Result<()> {
        sqlx::query(
            "UPDATE notification_queue SET status = $1, error_message = $2, updated_at = NOW(), processed_at = NOW()
             WHERE id = $3",
        )
        .bind(status)
        .bind(error_message)
        .bind(notification_id)
        .execute(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(())
    }

    #[allow(dead_code)]
    pub async fn increment_retry_count(&self, notification_id: Uuid) -> Result<()> {
        sqlx::query(
            "UPDATE notification_queue SET retry_count = COALESCE(retry_count, 0) + 1, updated_at = NOW()
             WHERE id = $1",
        )
        .bind(notification_id)
        .execute(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(())
    }

    // ============ STATISTICS ============

    pub async fn get_email_statistics(&self) -> Result<(i64, i64, i64)> {
        let stats = sqlx::query_as::<_, (i64, i64, i64)>(
            "SELECT
                COUNT(*) FILTER (WHERE status = 'sent') as sent,
                COUNT(*) FILTER (WHERE status = 'failed') as failed,
                COUNT(*) FILTER (WHERE status = 'pending') as pending
             FROM email_logs",
        )
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(stats)
    }

    pub async fn get_sms_statistics(&self) -> Result<(i64, i64, i64)> {
        let stats = sqlx::query_as::<_, (i64, i64, i64)>(
            "SELECT
                COUNT(*) FILTER (WHERE status = 'sent') as sent,
                COUNT(*) FILTER (WHERE status = 'failed') as failed,
                COUNT(*) FILTER (WHERE status = 'pending') as pending
             FROM sms_logs",
        )
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(stats)
    }
}
