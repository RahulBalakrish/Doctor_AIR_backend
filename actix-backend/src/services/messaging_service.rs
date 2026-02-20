use sqlx::PgPool;
use uuid::Uuid;

use crate::errors::{ApiError, Result};
use crate::models::db::{
    Conversation, Message, MessageType, Notification, NotificationPreferences, NotificationStatus,
    NotificationType, PushToken, RegisterPushTokenRequest, SendMessageRequest,
    UpdateNotificationPreferencesRequest,
};

#[derive(Clone)]
pub struct MessagingService {
    db: PgPool,
}

impl MessagingService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    // ============ MESSAGES ============

    pub async fn send_message(
        &self,
        sender_id: Uuid,
        req: SendMessageRequest,
    ) -> Result<Message> {
        let message_type = req.message_type.unwrap_or(MessageType::Text);

        let message = sqlx::query_as::<_, Message>(
            "INSERT INTO messages (sender_id, recipient_id, content, message_type, appointment_id)
             VALUES ($1, $2, $3, $4, $5)
             RETURNING *"
        )
        .bind(sender_id)
        .bind(req.recipient_id)
        .bind(&req.content)
        .bind(message_type)
        .bind(req.appointment_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        // Update or create conversation
        self.update_or_create_conversation(sender_id, req.recipient_id, message.id)
            .await?;

        // Create notification for recipient
        self.create_notification(
            req.recipient_id,
            NotificationType::MessageReceived,
            "New message",
            Some(&format!("You have a new message")),
            Some(sender_id),
            None,
            Some(message.id),
        )
        .await?;

        Ok(message)
    }

    pub async fn get_conversation_messages(
        &self,
        user_id: Uuid,
        other_user_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Message>> {
        let messages = sqlx::query_as::<_, Message>(
            "SELECT * FROM messages 
             WHERE (sender_id = $1 AND recipient_id = $2) OR (sender_id = $2 AND recipient_id = $1)
             ORDER BY created_at DESC
             LIMIT $3 OFFSET $4"
        )
        .bind(user_id)
        .bind(other_user_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(messages)
    }

    pub async fn mark_message_as_read(&self, message_id: Uuid) -> Result<Message> {
        let message = sqlx::query_as::<_, Message>(
            "UPDATE messages SET is_read = TRUE, read_at = NOW(), updated_at = NOW()
             WHERE id = $1
             RETURNING *"
        )
        .bind(message_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::ValidationError("Message not found".to_string()))?;

        Ok(message)
    }

    #[allow(dead_code)]
    pub async fn mark_conversation_as_read(
        &self,
        user_id: Uuid,
        other_user_id: Uuid,
    ) -> Result<()> {
        sqlx::query(
            "UPDATE messages SET is_read = TRUE, read_at = NOW(), updated_at = NOW()
             WHERE recipient_id = $1 AND sender_id = $2 AND is_read = FALSE"
        )
        .bind(user_id)
        .bind(other_user_id)
        .execute(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(())
    }

    pub async fn get_unread_message_count(&self, user_id: Uuid) -> Result<i64> {
        let result = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM messages WHERE recipient_id = $1 AND is_read = FALSE"
        )
        .bind(user_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(result)
    }

    // ============ CONVERSATIONS ============

    async fn update_or_create_conversation(
        &self,
        user_1_id: Uuid,
        user_2_id: Uuid,
        last_message_id: Uuid,
    ) -> Result<()> {
        sqlx::query(
            "INSERT INTO conversations (user_1_id, user_2_id, last_message_id, last_message_at, updated_at)
             VALUES ($1, $2, $3, NOW(), NOW())
             ON CONFLICT (user_1_id, user_2_id) DO UPDATE
             SET last_message_id = EXCLUDED.last_message_id, last_message_at = NOW(), updated_at = NOW()
             WHERE (conversations.user_1_id = $1 AND conversations.user_2_id = $2)
                OR (conversations.user_1_id = $2 AND conversations.user_2_id = $1)"
        )
        .bind(user_1_id.min(user_2_id))
        .bind(user_1_id.max(user_2_id))
        .bind(last_message_id)
        .execute(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(())
    }

    pub async fn get_user_conversations(
        &self,
        user_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Conversation>> {
        let conversations = sqlx::query_as::<_, Conversation>(
            "SELECT * FROM conversations 
             WHERE user_1_id = $1 OR user_2_id = $1
             ORDER BY last_message_at DESC NULLS LAST
             LIMIT $2 OFFSET $3"
        )
        .bind(user_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(conversations)
    }

    #[allow(dead_code)]
    pub async fn get_conversation(
        &self,
        user_id: Uuid,
        other_user_id: Uuid,
    ) -> Result<Option<Conversation>> {
        let conversation = sqlx::query_as::<_, Conversation>(
            "SELECT * FROM conversations 
             WHERE (user_1_id = $1 AND user_2_id = $2) OR (user_1_id = $2 AND user_2_id = $1)"
        )
        .bind(user_id)
        .bind(other_user_id)
        .fetch_optional(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(conversation)
    }

    // ============ NOTIFICATIONS ============

    pub async fn create_notification(
        &self,
        user_id: Uuid,
        notification_type: NotificationType,
        title: &str,
        body: Option<&str>,
        related_user_id: Option<Uuid>,
        related_appointment_id: Option<Uuid>,
        related_message_id: Option<Uuid>,
    ) -> Result<Notification> {
        // Check user preferences first
        let prefs = self.get_or_create_notification_preferences(user_id).await?;

        let should_notify = match notification_type {
            NotificationType::AppointmentBooked
            | NotificationType::AppointmentCancelled
            | NotificationType::AppointmentConfirmed
            | NotificationType::AppointmentReminder => prefs.appointment_notifications,
            NotificationType::MessageReceived => prefs.message_notifications,
            NotificationType::ReviewReceived => prefs.review_notifications,
            NotificationType::PaymentReceived => prefs.payment_notifications,
            _ => true,
        };

        if !should_notify {
            return Err(ApiError::ValidationError("Notifications disabled for this type".to_string()));
        }

        let notification = sqlx::query_as::<_, Notification>(
            "INSERT INTO notifications (user_id, notification_type, title, body, related_user_id, related_appointment_id, related_message_id, status)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
             RETURNING *"
        )
        .bind(user_id)
        .bind(notification_type)
        .bind(title)
        .bind(body)
        .bind(related_user_id)
        .bind(related_appointment_id)
        .bind(related_message_id)
        .bind(NotificationStatus::Unread)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(notification)
    }

    pub async fn get_user_notifications(
        &self,
        user_id: Uuid,
        status: Option<NotificationStatus>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Notification>> {
        let query = if let Some(status) = status {
            sqlx::query_as::<_, Notification>(
                "SELECT * FROM notifications 
                 WHERE user_id = $1 AND status = $2
                 ORDER BY created_at DESC
                 LIMIT $3 OFFSET $4"
            )
            .bind(user_id)
            .bind(status)
            .bind(limit)
            .bind(offset)
            .fetch_all(&self.db)
            .await
        } else {
            sqlx::query_as::<_, Notification>(
                "SELECT * FROM notifications 
                 WHERE user_id = $1
                 ORDER BY created_at DESC
                 LIMIT $2 OFFSET $3"
            )
            .bind(user_id)
            .bind(limit)
            .bind(offset)
            .fetch_all(&self.db)
            .await
        };

        query.map_err(|_| ApiError::InternalServerError)
    }

    pub async fn mark_notification_as_read(&self, notification_id: Uuid) -> Result<Notification> {
        let notification = sqlx::query_as::<_, Notification>(
            "UPDATE notifications SET status = $1, updated_at = NOW()
             WHERE id = $2
             RETURNING *"
        )
        .bind(NotificationStatus::Read)
        .bind(notification_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::ValidationError("Notification not found".to_string()))?;

        Ok(notification)
    }

    pub async fn get_unread_notification_count(&self, user_id: Uuid) -> Result<i64> {
        let count = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM notifications WHERE user_id = $1 AND status = $2"
        )
        .bind(user_id)
        .bind(NotificationStatus::Unread)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(count)
    }

    // ============ NOTIFICATION PREFERENCES ============

    pub async fn get_notification_preferences(&self, user_id: Uuid) -> Result<NotificationPreferences> {
        let prefs = sqlx::query_as::<_, NotificationPreferences>(
            "SELECT * FROM notification_preferences WHERE user_id = $1"
        )
        .bind(user_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::ValidationError("Preferences not found".to_string()))?;

        Ok(prefs)
    }

    async fn get_or_create_notification_preferences(&self, user_id: Uuid) -> Result<NotificationPreferences> {
        let prefs = sqlx::query_as::<_, NotificationPreferences>(
            "INSERT INTO notification_preferences (user_id)
             VALUES ($1)
             ON CONFLICT (user_id) DO NOTHING
             RETURNING *"
        )
        .bind(user_id)
        .fetch_optional(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        if let Some(prefs) = prefs {
            return Ok(prefs);
        }

        self.get_notification_preferences(user_id).await
    }

    pub async fn update_notification_preferences(
        &self,
        user_id: Uuid,
        req: UpdateNotificationPreferencesRequest,
    ) -> Result<NotificationPreferences> {
        let mut prefs = self.get_or_create_notification_preferences(user_id).await?;

        if let Some(val) = req.appointment_notifications {
            prefs.appointment_notifications = val;
        }
        if let Some(val) = req.message_notifications {
            prefs.message_notifications = val;
        }
        if let Some(val) = req.review_notifications {
            prefs.review_notifications = val;
        }
        if let Some(val) = req.payment_notifications {
            prefs.payment_notifications = val;
        }
        if let Some(val) = req.email_notifications {
            prefs.email_notifications = val;
        }
        if let Some(val) = req.sms_notifications {
            prefs.sms_notifications = val;
        }
        if let Some(val) = req.push_notifications {
            prefs.push_notifications = val;
        }

        let updated = sqlx::query_as::<_, NotificationPreferences>(
            "UPDATE notification_preferences 
             SET appointment_notifications = $1, message_notifications = $2, review_notifications = $3,
                 payment_notifications = $4, email_notifications = $5, sms_notifications = $6,
                 push_notifications = $7, updated_at = NOW()
             WHERE user_id = $8
             RETURNING *"
        )
        .bind(prefs.appointment_notifications)
        .bind(prefs.message_notifications)
        .bind(prefs.review_notifications)
        .bind(prefs.payment_notifications)
        .bind(prefs.email_notifications)
        .bind(prefs.sms_notifications)
        .bind(prefs.push_notifications)
        .bind(user_id)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(updated)
    }

    // ============ PUSH TOKENS ============

    pub async fn register_push_token(
        &self,
        user_id: Uuid,
        req: RegisterPushTokenRequest,
    ) -> Result<PushToken> {
        let token = sqlx::query_as::<_, PushToken>(
            "INSERT INTO push_tokens (user_id, token, device_type, is_active)
             VALUES ($1, $2, $3, $4)
             ON CONFLICT (user_id, token) DO UPDATE
             SET is_active = TRUE, updated_at = NOW()
             RETURNING *"
        )
        .bind(user_id)
        .bind(&req.token)
        .bind(&req.device_type)
        .bind(true)
        .fetch_one(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(token)
    }

    pub async fn get_user_push_tokens(&self, user_id: Uuid) -> Result<Vec<PushToken>> {
        let tokens = sqlx::query_as::<_, PushToken>(
            "SELECT * FROM push_tokens WHERE user_id = $1 AND is_active = TRUE"
        )
        .bind(user_id)
        .fetch_all(&self.db)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

        Ok(tokens)
    }

    pub async fn deactivate_push_token(&self, token_id: Uuid) -> Result<()> {
        sqlx::query("UPDATE push_tokens SET is_active = FALSE WHERE id = $1")
            .bind(token_id)
            .execute(&self.db)
            .await
            .map_err(|_| ApiError::InternalServerError)?;

        Ok(())
    }
}
