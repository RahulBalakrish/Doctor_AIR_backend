use chrono::{DateTime, NaiveDate, NaiveTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;


use crate::models::{UserPublic, UserRole};

#[derive(Clone, Debug, Serialize, Deserialize, FromRow)]
pub struct User {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub phone: String,
    pub password_hash: String,
    pub role: UserRole,
    pub email_verified: bool,
    pub phone_verified: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, Serialize, Deserialize, FromRow)]
#[allow(dead_code)]
pub struct PasswordResetToken {
    pub id: Uuid,
    pub user_id: Uuid,
    pub token: String,
    pub expires_at: DateTime<Utc>,
    pub used_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize, FromRow)]
#[allow(dead_code)]
pub struct EmailVerificationCode {
    pub id: Uuid,
    pub user_id: Uuid,
    pub code: String,
    pub expires_at: DateTime<Utc>,
    pub verified_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize, FromRow)]
#[allow(dead_code)]
pub struct PhoneOtpCode {
    pub id: Uuid,
    pub phone: String,
    pub code: String,
    pub attempts: i32,
    pub expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

impl From<User> for UserPublic {
    fn from(value: User) -> Self {
        UserPublic {
            id: value.id,
            email: value.email,
            name: value.name,
            phone: value.phone,
            role: value.role,
            email_verified: value.email_verified,
            phone_verified: value.phone_verified,
        }
    }
}

// ============ ENUMS ============

#[derive(Debug, Clone, Copy, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "appointment_status")]
#[serde(rename_all = "lowercase")]
pub enum AppointmentStatus {
    #[serde(rename = "scheduled")]
    Scheduled,
    #[serde(rename = "confirmed")]
    Confirmed,
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "cancelled")]
    Cancelled,
    #[serde(rename = "no_show")]
    NoShow,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "time_slot_status")]
#[serde(rename_all = "lowercase")]
pub enum TimeSlotStatus {
    #[serde(rename = "available")]
    Available,
    #[serde(rename = "booked")]
    Booked,
    #[serde(rename = "blocked")]
    Blocked,
}

// ============ DOCTOR TIME SLOTS ============

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct DoctorTimeSlot {
    pub id: Uuid,
    pub doctor_id: Uuid,
    pub date: NaiveDate,
    pub start_time: NaiveTime,
    pub end_time: NaiveTime,
    pub status: TimeSlotStatus,
    pub duration_minutes: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateTimeSlotRequest {
    pub date: NaiveDate,
    pub start_time: NaiveTime,
    pub end_time: NaiveTime,
    pub duration_minutes: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct BulkCreateTimeSlotsRequest {
    pub dates: Vec<NaiveDate>,
    pub start_time: NaiveTime,
    pub end_time: NaiveTime,
    pub duration_minutes: Option<i32>,
}

// ============ APPOINTMENTS ============

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Appointment {
    pub id: Uuid,
    pub patient_id: Uuid,
    pub doctor_id: Uuid,
    pub time_slot_id: Uuid,
    pub appointment_date: NaiveDate,
    pub start_time: NaiveTime,
    pub end_time: NaiveTime,
    pub status: AppointmentStatus,
    pub reason_for_visit: Option<String>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct BookAppointmentRequest {
    pub doctor_id: Uuid,
    pub time_slot_id: Uuid,
    pub reason_for_visit: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateAppointmentRequest {
    pub status: Option<AppointmentStatus>,
    pub reason_for_visit: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[allow(dead_code)]
pub struct AppointmentResponse {
    pub id: Uuid,
    pub patient: UserPublic,
    pub doctor: UserPublic,
    pub appointment_date: NaiveDate,
    pub start_time: NaiveTime,
    pub end_time: NaiveTime,
    pub status: AppointmentStatus,
    pub reason_for_visit: Option<String>,
    pub notes: Option<String>,
}

// ============ DOCTOR SPECIALTIES ============

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct DoctorSpecialty {
    pub id: Uuid,
    pub doctor_id: Uuid,
    pub specialty: String,
    pub years_of_experience: Option<i32>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct AddSpecialtyRequest {
    pub specialty: String,
    pub years_of_experience: Option<i32>,
}

// ============ DOCTOR REVIEWS ============

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct DoctorReview {
    pub id: Uuid,
    pub doctor_id: Uuid,
    pub patient_id: Uuid,
    pub rating: i32,
    pub review: Option<String>,
    pub appointment_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateReviewRequest {
    pub appointment_id: Uuid,
    pub rating: i32,
    pub review: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[allow(dead_code)]
pub struct DoctorReviewResponse {
    pub id: Uuid,
    pub patient: UserPublic,
    pub rating: i32,
    pub review: Option<String>,
    pub created_at: DateTime<Utc>,
}

// ============ DOCTOR AVAILABILITY SCHEDULE ============

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct DoctorAvailabilitySchedule {
    pub id: Uuid,
    pub doctor_id: Uuid,
    pub day_of_week: i32,
    pub start_time: NaiveTime,
    pub end_time: NaiveTime,
    pub is_available: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct SetAvailabilityScheduleRequest {
    pub day_of_week: i32,
    pub start_time: NaiveTime,
    pub end_time: NaiveTime,
    pub is_available: bool,
}

// ============ DOCTOR PROFILE EXTENDED ============

#[derive(Debug, Clone, Serialize)]
#[allow(dead_code)]
pub struct DoctorProfileResponse {
    pub user: UserPublic,
    pub specialties: Vec<DoctorSpecialty>,
    pub average_rating: Option<f64>,
    pub total_reviews: i64,
    pub availability_schedule: Vec<DoctorAvailabilitySchedule>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AvailableSlotResponse {
    pub time_slot_id: Uuid,
    pub date: NaiveDate,
    pub start_time: NaiveTime,
    pub end_time: NaiveTime,
}

// ============ ENUMS ============

#[derive(Debug, Clone, Copy, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "message_type")]
#[serde(rename_all = "lowercase")]
pub enum MessageType {
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "image")]
    Image,
    #[serde(rename = "appointment_reminder")]
    AppointmentReminder,
    #[serde(rename = "prescription")]
    Prescription,
    #[serde(rename = "report")]
    Report,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "notification_type")]
#[serde(rename_all = "snake_case")]
pub enum NotificationType {
    #[serde(rename = "appointment_booked")]
    AppointmentBooked,
    #[serde(rename = "appointment_cancelled")]
    AppointmentCancelled,
    #[serde(rename = "appointment_confirmed")]
    AppointmentConfirmed,
    #[serde(rename = "appointment_reminder")]
    AppointmentReminder,
    #[serde(rename = "message_received")]
    MessageReceived,
    #[serde(rename = "review_received")]
    ReviewReceived,
    #[serde(rename = "payment_received")]
    PaymentReceived,
    #[serde(rename = "prescription_ready")]
    PrescriptionReady,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "notification_status")]
#[serde(rename_all = "lowercase")]
pub enum NotificationStatus {
    #[serde(rename = "unread")]
    Unread,
    #[serde(rename = "read")]
    Read,
    #[serde(rename = "archived")]
    Archived,
}

// ============ MESSAGES ============

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Message {
    pub id: Uuid,
    pub sender_id: Uuid,
    pub recipient_id: Uuid,
    pub content: String,
    pub message_type: MessageType,
    pub is_read: bool,
    pub read_at: Option<DateTime<Utc>>,
    pub appointment_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct SendMessageRequest {
    pub recipient_id: Uuid,
    pub content: String,
    pub message_type: Option<MessageType>,
    pub appointment_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize)]
#[allow(dead_code)]
pub struct MessageResponse {
    pub id: Uuid,
    pub sender: UserPublic,
    pub recipient: UserPublic,
    pub content: String,
    pub message_type: MessageType,
    pub is_read: bool,
    pub created_at: DateTime<Utc>,
}

// ============ CONVERSATIONS ============

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Conversation {
    pub id: Uuid,
    pub user_1_id: Uuid,
    pub user_2_id: Uuid,
    pub last_message_id: Option<Uuid>,
    pub last_message_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
#[allow(dead_code)]
pub struct ConversationResponse {
    pub id: Uuid,
    pub other_user: UserPublic,
    pub last_message: Option<String>,
    pub last_message_at: Option<DateTime<Utc>>,
    pub unread_count: i64,
}

// ============ NOTIFICATIONS ============

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Notification {
    pub id: Uuid,
    pub user_id: Uuid,
    pub notification_type: NotificationType,
    pub status: NotificationStatus,
    pub title: String,
    pub body: Option<String>,
    pub data: Option<serde_json::Value>,
    pub related_user_id: Option<Uuid>,
    pub related_appointment_id: Option<Uuid>,
    pub related_message_id: Option<Uuid>,
    pub action_url: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
#[allow(dead_code)]
pub struct NotificationResponse {
    pub id: Uuid,
    pub notification_type: NotificationType,
    pub status: NotificationStatus,
    pub title: String,
    pub body: Option<String>,
    pub action_url: Option<String>,
    pub created_at: DateTime<Utc>,
}

// ============ PUSH TOKENS ============

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct PushToken {
    pub id: Uuid,
    pub user_id: Uuid,
    pub token: String,
    pub device_type: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct RegisterPushTokenRequest {
    pub token: String,
    pub device_type: Option<String>,
}

// ============ MESSAGE ATTACHMENTS ============

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
#[allow(dead_code)]
pub struct MessageAttachment {
    pub id: Uuid,
    pub message_id: Uuid,
    pub file_url: String,
    pub file_type: Option<String>,
    pub file_size: Option<i32>,
    pub created_at: DateTime<Utc>,
}

// ============ NOTIFICATION PREFERENCES ============

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct NotificationPreferences {
    pub id: Uuid,
    pub user_id: Uuid,
    pub appointment_notifications: bool,
    pub message_notifications: bool,
    pub review_notifications: bool,
    pub payment_notifications: bool,
    pub email_notifications: bool,
    pub sms_notifications: bool,
    pub push_notifications: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateNotificationPreferencesRequest {
    pub appointment_notifications: Option<bool>,
    pub message_notifications: Option<bool>,
    pub review_notifications: Option<bool>,
    pub payment_notifications: Option<bool>,
    pub email_notifications: Option<bool>,
    pub sms_notifications: Option<bool>,
    pub push_notifications: Option<bool>,
}

// ============ HELPER STRUCTS ============

#[derive(Debug, Serialize)]
#[allow(dead_code)]
pub struct UnreadCountResponse {
    pub unread_messages: i64,
    pub unread_notifications: i64,
}

#[derive(Debug, Serialize)]
#[allow(dead_code)]
pub struct ConversationMessagesResponse {
    pub conversation_id: Uuid,
    pub messages: Vec<MessageResponse>,
    pub total_count: i64,
}
