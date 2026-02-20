use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, Type};
use std::time::SystemTime;
use uuid::Uuid;

pub mod db;
use crate::models::db::{DoctorAvailabilitySchedule, DoctorSpecialty};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Hash, Type)]
#[sqlx(type_name = "user_role", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum UserRole {
    Patient,
    Doctor,
    Physician,
    Phlebotomist,
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct Session {
    pub email: String,
    pub role: UserRole,
    #[allow(dead_code)]
    pub created_at: SystemTime,
    pub expires_at: SystemTime,
}

#[derive(Clone, Debug, Serialize)]
pub struct UserPublic {
    pub id: Uuid,
    pub email: String,
    pub name: String,
    pub phone: String,
    pub role: UserRole,
    pub email_verified: bool,
    pub phone_verified: bool,
}

#[derive(Debug, Deserialize)]
pub struct SignupRequest {
    pub email: String,
    pub password: String,
    pub name: String,
    pub phone: String,
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct ChangePasswordRequest {
    pub current_password: String,
    pub new_password: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateProfileRequest {
    pub name: Option<String>,
    pub phone: Option<String>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct PhoneLoginRequest {
    pub phone: String,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct PhoneLoginVerifyRequest {
    pub phone: String,
    pub code: String,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct GoogleAuthRequest {
    pub id_token: String,
    pub phone: Option<String>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct EmailVerificationVerifyRequest {
    pub code: String,
}

#[derive(Debug, Deserialize)]
pub struct PasswordResetRequest {
    pub email: String,
}

#[derive(Debug, Deserialize)]
pub struct PasswordResetVerifyRequest {
    #[allow(dead_code)]
    pub email: String,
    pub code: String,
    pub new_password: String,
}

#[derive(Debug, Serialize)]
pub struct AuthResponse<T> {
    pub token: String,
    pub user: T,
}

#[derive(Debug, Serialize)]
pub struct MessageResponse {
    pub message: String,
}

#[derive(Debug, Serialize)]
#[allow(dead_code)]
pub struct OtpResponse {
    pub message: String,
    pub otp: Option<String>,
}

#[derive(Debug, Serialize)]
#[allow(dead_code)]
pub struct ErrorResponse {
    pub error: String,
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct OtpEntry {
    pub code: String,
    pub expires_at: SystemTime,
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct RateLimitEntry {
    pub count: u32,
    pub window_start: SystemTime,
}

// ============ SEARCH REQUEST/RESPONSE ============

#[derive(Debug, Deserialize, Clone)]
pub struct DoctorSearchRequest {
    pub query: Option<String>,
    pub specialty: Option<String>,
    pub city: Option<String>,
    pub min_rating: Option<f64>,
    pub max_fee: Option<i32>,
    pub is_verified: Option<bool>,
    pub available_today: Option<bool>,
    pub sort_by: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct DoctorSearchResult {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub phone: String,
    pub address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub country: Option<String>,
    pub bio: Option<String>,
    pub profile_image_url: Option<String>,
    pub is_verified: bool,
    pub average_rating: Option<f64>,
    pub total_reviews: i64,
    pub specialties_count: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct DoctorDetailResponse {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub phone: String,
    pub address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub country: Option<String>,
    pub postal_code: Option<String>,
    pub bio: Option<String>,
    pub profile_image_url: Option<String>,
    pub is_verified: bool,
    pub specialties: Vec<DoctorSpecialty>,
    pub average_rating: Option<f64>,
    pub total_reviews: i64,
    pub recent_reviews: Vec<DoctorReviewWithPatient>,
    pub availability_schedule: Vec<DoctorAvailabilitySchedule>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DoctorReviewWithPatient {
    pub id: Uuid,
    pub patient_name: String,
    pub rating: i32,
    pub review: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
#[allow(dead_code)]
pub struct SearchResultsResponse {
    pub total_count: i64,
    pub results: Vec<DoctorSearchResult>,
    pub filters_applied: SearchFiltersApplied,
}

#[derive(Debug, Clone, Serialize)]
#[allow(dead_code)]
pub struct SearchFiltersApplied {
    pub query: Option<String>,
    pub specialty: Option<String>,
    pub city: Option<String>,
    pub min_rating: Option<f64>,
    pub max_fee: Option<i32>,
}

// ============ FAVORITE DOCTORS ============

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct FavoriteDoctor {
    pub id: Uuid,
    pub patient_id: Uuid,
    pub doctor_id: Uuid,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
#[allow(dead_code)]
pub struct FavoriteDoctorResponse {
    pub id: Uuid,
    pub doctor: DoctorSearchResult,
    pub created_at: DateTime<Utc>,
}

// ============ SEARCH HISTORY ============

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SearchHistory {
    pub id: Uuid,
    pub user_id: Uuid,
    pub search_query: Option<String>,
    pub filters: Option<serde_json::Value>,
    pub results_count: Option<i32>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
#[allow(dead_code)]
pub struct SearchHistoryResponse {
    pub id: Uuid,
    pub search_query: Option<String>,
    pub filters: Option<serde_json::Value>,
    pub results_count: Option<i32>,
    pub created_at: DateTime<Utc>,
}

// ============ DOCTOR LOCATION ============

#[derive(Debug, Deserialize)]
pub struct UpdateDoctorLocationRequest {
    pub address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub country: Option<String>,
    pub postal_code: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateDoctorProfileRequest {
    pub bio: Option<String>,
    pub profile_image_url: Option<String>,
}

// ============ SEARCH STATISTICS ============

#[derive(Debug, Clone, Serialize)]
pub struct SpecialtyStats {
    pub specialty: String,
    pub doctor_count: i64,
    pub average_rating: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CityStats {
    pub city: String,
    pub doctor_count: i64,
}

// ============ ADMIN / MODERATION MODELS ============

#[derive(Debug, Clone, Copy, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "admin_role")]
#[serde(rename_all = "snake_case")]
pub enum AdminRole {
    #[serde(rename = "super_admin")]
    SuperAdmin,
    #[serde(rename = "admin")]
    Admin,
    #[serde(rename = "moderator")]
    Moderator,
    #[serde(rename = "support")]
    Support,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "moderation_action")]
#[serde(rename_all = "snake_case")]
pub enum ModerationAction {
    #[serde(rename = "approve")]
    Approve,
    #[serde(rename = "reject")]
    Reject,
    #[serde(rename = "suspend")]
    Suspend,
    #[serde(rename = "ban")]
    Ban,
    #[serde(rename = "warning")]
    Warning,
    #[serde(rename = "flag_for_review")]
    FlagForReview,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AdminUser {
    pub id: Uuid,
    pub user_id: Uuid,
    pub admin_role: AdminRole,
    pub permissions: serde_json::Value,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
#[allow(dead_code)]
pub struct AdminUserResponse {
    pub id: Uuid,
    pub user: UserPublic,
    pub admin_role: AdminRole,
    pub permissions: serde_json::Value,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateAdminRequest {
    pub user_id: Uuid,
    pub admin_role: AdminRole,
    pub permissions: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateAdminRequest {
    pub admin_role: Option<AdminRole>,
    pub permissions: Option<serde_json::Value>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct UserReport {
    pub id: Uuid,
    pub reported_user_id: Uuid,
    pub reporter_id: Option<Uuid>,
    pub reason: String,
    pub description: Option<String>,
    pub status: String,
    pub reviewed_by: Option<Uuid>,
    pub review_notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
#[allow(dead_code)]
pub struct UserReportResponse {
    pub id: Uuid,
    pub reported_user: UserPublic,
    pub reporter: Option<UserPublic>,
    pub reason: String,
    pub description: Option<String>,
    pub status: String,
    pub review_notes: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateUserReportRequest {
    pub reported_user_id: Uuid,
    pub reason: String,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ReviewUserReportRequest {
    pub status: String,
    pub review_notes: Option<String>,
    pub action: Option<ModerationAction>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct DoctorVerification {
    pub id: Uuid,
    pub doctor_id: Uuid,
    pub status: String,
    pub license_number: Option<String>,
    pub license_expiry: Option<NaiveDate>,
    pub credentials_url: Option<String>,
    pub verified_by: Option<Uuid>,
    pub verification_notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
#[allow(dead_code)]
pub struct DoctorVerificationResponse {
    pub id: Uuid,
    pub doctor: UserPublic,
    pub status: String,
    pub license_number: Option<String>,
    pub license_expiry: Option<NaiveDate>,
    pub credentials_url: Option<String>,
    pub verification_notes: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct VerifyDoctorRequest {
    pub doctor_id: Uuid,
    pub status: String,
    pub license_number: Option<String>,
    pub license_expiry: Option<NaiveDate>,
    pub verification_notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[allow(dead_code)]
pub struct ModerationLog {
    pub id: Uuid,
    pub admin_id: Option<Uuid>,
    pub action: ModerationAction,
    pub target_type: String,
    pub target_id: Uuid,
    pub reason: Option<String>,
    pub details: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[allow(dead_code)]
pub struct PlatformMetrics {
    pub id: Uuid,
    pub date: NaiveDate,
    pub total_users: Option<i32>,
    pub total_doctors: Option<i32>,
    pub total_patients: Option<i32>,
    pub total_appointments: Option<i32>,
    pub completed_appointments: Option<i32>,
    pub cancelled_appointments: Option<i32>,
    pub total_reviews: Option<i32>,
    pub avg_rating: Option<f64>,
    pub new_signups: Option<i32>,
    pub active_users: Option<i32>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DashboardStatsResponse {
    pub total_users: i64,
    pub total_doctors: i64,
    pub total_patients: i64,
    pub total_appointments: i64,
    pub completed_appointments: i64,
    pub cancelled_appointments: i64,
    pub average_rating: Option<f64>,
    pub pending_verifications: i64,
    pub pending_reports: i64,
    pub open_support_tickets: i64,
    pub active_admins: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Announcement {
    pub id: Uuid,
    pub title: String,
    pub body: String,
    pub announcement_type: Option<String>,
    pub priority: Option<i32>,
    pub is_active: bool,
    pub start_date: Option<DateTime<Utc>>,
    pub end_date: Option<DateTime<Utc>>,
    pub created_by: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateAnnouncementRequest {
    pub title: String,
    pub body: String,
    pub announcement_type: Option<String>,
    pub priority: Option<i32>,
    pub start_date: Option<DateTime<Utc>>,
    pub end_date: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateAnnouncementRequest {
    pub title: Option<String>,
    pub body: Option<String>,
    pub is_active: Option<bool>,
    pub priority: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SupportTicket {
    pub id: Uuid,
    pub user_id: Option<Uuid>,
    pub subject: String,
    pub description: String,
    pub category: Option<String>,
    pub priority: String,
    pub status: String,
    pub assigned_to: Option<Uuid>,
    pub resolution_notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub resolved_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize)]
#[allow(dead_code)]
pub struct SupportTicketResponse {
    pub id: Uuid,
    pub user: Option<UserPublic>,
    pub subject: String,
    pub description: String,
    pub category: Option<String>,
    pub priority: String,
    pub status: String,
    pub assigned_to: Option<UserPublic>,
    pub resolution_notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub resolved_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct CreateSupportTicketRequest {
    pub subject: String,
    pub description: String,
    pub category: Option<String>,
    pub priority: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateSupportTicketRequest {
    pub status: Option<String>,
    pub priority: Option<String>,
    pub assigned_to: Option<Uuid>,
    pub resolution_notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AuditLog {
    pub id: Uuid,
    pub admin_id: Option<Uuid>,
    pub action: String,
    pub resource_type: String,
    pub resource_id: Option<Uuid>,
    pub old_values: Option<serde_json::Value>,
    pub new_values: Option<serde_json::Value>,
    pub ip_address: Option<String>,
    pub created_at: DateTime<Utc>,
}

// ============ EMAIL/SMS/NOTIFICATIONS ============

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct EmailTemplate {
    pub id: Uuid,
    pub name: String,
    pub subject: String,
    pub body: String,
    pub variables: Option<serde_json::Value>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateEmailTemplateRequest {
    pub name: String,
    pub subject: String,
    pub body: String,
    pub variables: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateEmailTemplateRequest {
    pub subject: Option<String>,
    pub body: Option<String>,
    pub variables: Option<serde_json::Value>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct EmailLog {
    pub id: Uuid,
    pub user_id: Option<Uuid>,
    pub recipient_email: String,
    pub subject: String,
    pub template_name: Option<String>,
    pub status: String,
    pub error_message: Option<String>,
    pub sent_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
#[allow(dead_code)]
pub struct EmailLogResponse {
    pub id: Uuid,
    pub recipient_email: String,
    pub subject: String,
    pub status: String,
    pub sent_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SmsLog {
    pub id: Uuid,
    pub user_id: Option<Uuid>,
    pub phone_number: String,
    pub message: String,
    pub status: String,
    pub provider: Option<String>,
    pub provider_message_id: Option<String>,
    pub error_message: Option<String>,
    pub sent_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
#[allow(dead_code)]
pub struct SmsLogResponse {
    pub id: Uuid,
    pub phone_number: String,
    pub status: String,
    pub sent_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct SendEmailRequest {
    pub recipient_email: String,
    pub subject: String,
    pub body: String,
    pub template_name: Option<String>,
    pub template_variables: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub struct SendSmsRequest {
    pub phone_number: String,
    pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct SendTemplatedEmailRequest {
    pub recipient_email: String,
    pub template_name: String,
    pub template_variables: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub struct SendBulkEmailRequest {
    pub recipient_emails: Vec<String>,
    pub subject: String,
    pub body: String,
    pub template_name: Option<String>,
    pub template_variables: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct EmailBlacklist {
    pub id: Uuid,
    pub email: String,
    pub reason: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SmsBlacklist {
    pub id: Uuid,
    pub phone_number: String,
    pub reason: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct AddEmailBlacklistRequest {
    pub email: String,
    pub reason: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AddSmsBlacklistRequest {
    pub phone_number: String,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[allow(dead_code)]
pub struct NotificationQueue {
    pub id: Uuid,
    pub notification_type: String,
    pub recipient_id: Option<Uuid>,
    pub recipient_address: String,
    pub subject: Option<String>,
    pub body: String,
    pub template_name: Option<String>,
    pub template_variables: Option<serde_json::Value>,
    pub status: String,
    pub retry_count: Option<i32>,
    pub max_retries: Option<i32>,
    pub error_message: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub processed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize)]
#[allow(dead_code)]
pub struct NotificationStatsResponse {
    pub total_sent: i64,
    pub total_failed: i64,
    pub pending: i64,
    pub email_sent: i64,
    pub sms_sent: i64,
}

#[derive(Debug, Clone, Serialize)]
#[allow(dead_code)]
pub struct EmailStatsResponse {
    pub total_sent: i64,
    pub total_failed: i64,
    pub pending: i64,
    pub bounce_rate: f64,
}

// ============ HEALTH RECORDS ============

#[derive(Debug, Clone, Copy, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "document_type")]
#[serde(rename_all = "snake_case")]
pub enum DocumentType {
    #[serde(rename = "lab_report")]
    LabReport,
    #[serde(rename = "imaging")]
    Imaging,
    #[serde(rename = "prescription")]
    Prescription,
    #[serde(rename = "discharge_summary")]
    DischargeSummary,
    #[serde(rename = "medical_history")]
    MedicalHistory,
    #[serde(rename = "vaccination_record")]
    VaccinationRecord,
    #[serde(rename = "allergy_report")]
    AllergyReport,
    #[serde(rename = "pathology_report")]
    PathologyReport,
    #[serde(rename = "other")]
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct HealthDocument {
    pub id: Uuid,
    pub patient_id: Uuid,
    pub doctor_id: Option<Uuid>,
    pub appointment_id: Option<Uuid>,
    pub document_type: DocumentType,
    pub title: String,
    pub description: Option<String>,
    pub file_url: String,
    pub file_size: Option<i32>,
    pub file_name: Option<String>,
    pub mime_type: Option<String>,
    pub is_private: bool,
    pub is_archived: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
#[allow(dead_code)]
pub struct HealthDocumentResponse {
    pub id: Uuid,
    pub title: String,
    pub document_type: DocumentType,
    pub description: Option<String>,
    pub file_name: Option<String>,
    pub file_size: Option<i32>,
    pub doctor: Option<UserPublic>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct UploadHealthDocumentRequest {
    pub document_type: DocumentType,
    pub title: String,
    pub description: Option<String>,
    pub appointment_id: Option<Uuid>,
    pub is_private: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateHealthDocumentRequest {
    pub title: Option<String>,
    pub description: Option<String>,
    pub is_private: Option<bool>,
    pub is_archived: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct MedicalCondition {
    pub id: Uuid,
    pub patient_id: Uuid,
    pub condition_name: String,
    pub description: Option<String>,
    pub diagnosis_date: Option<NaiveDate>,
    pub status: Option<String>,
    pub severity: Option<String>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct AddMedicalConditionRequest {
    pub condition_name: String,
    pub description: Option<String>,
    pub diagnosis_date: Option<NaiveDate>,
    pub status: Option<String>,
    pub severity: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateMedicalConditionRequest {
    pub condition_name: Option<String>,
    pub description: Option<String>,
    pub status: Option<String>,
    pub severity: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct PatientAllergy {
    pub id: Uuid,
    pub patient_id: Uuid,
    pub allergen: String,
    pub reaction: Option<String>,
    pub severity: Option<String>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct AddAllergyRequest {
    pub allergen: String,
    pub reaction: Option<String>,
    pub severity: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateAllergyRequest {
    pub allergen: Option<String>,
    pub reaction: Option<String>,
    pub severity: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct VaccinationRecord {
    pub id: Uuid,
    pub patient_id: Uuid,
    pub vaccine_name: String,
    pub vaccination_date: NaiveDate,
    pub expiry_date: Option<NaiveDate>,
    pub provider: Option<String>,
    pub batch_number: Option<String>,
    pub certificate_url: Option<String>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct AddVaccinationRequest {
    pub vaccine_name: String,
    pub vaccination_date: NaiveDate,
    pub expiry_date: Option<NaiveDate>,
    pub provider: Option<String>,
    pub batch_number: Option<String>,
    pub certificate_url: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateVaccinationRequest {
    pub vaccine_name: Option<String>,
    pub vaccination_date: Option<NaiveDate>,
    pub expiry_date: Option<NaiveDate>,
    pub provider: Option<String>,
    pub batch_number: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct MedicalSummary {
    pub id: Uuid,
    pub patient_id: Uuid,
    pub summary: String,
    pub last_updated_by: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateMedicalSummaryRequest {
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct DocumentSharing {
    pub id: Uuid,
    pub document_id: Uuid,
    pub shared_with_user_id: Uuid,
    pub permission_level: Option<String>,
    pub shared_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct ShareDocumentRequest {
    pub shared_with_user_id: Uuid,
    pub permission_level: Option<String>,
    pub expires_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[allow(dead_code)]
pub struct DocumentAccessLog {
    pub id: Uuid,
    pub document_id: Uuid,
    pub user_id: Option<Uuid>,
    pub action: Option<String>,
    pub access_timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
#[allow(dead_code)]
pub struct PatientHealthRecordsSummary {
    pub patient_id: Uuid,
    pub documents_count: i64,
    pub medical_conditions: Vec<MedicalCondition>,
    pub allergies: Vec<PatientAllergy>,
    pub vaccinations: Vec<VaccinationRecord>,
    pub medical_summary: Option<String>,
    pub last_updated: DateTime<Utc>,
}

impl UserRole {
    pub fn as_str(&self) -> &'static str {
        match self {
            UserRole::Patient => "patient",
            UserRole::Doctor => "doctor",
            UserRole::Physician => "physician",
            UserRole::Phlebotomist => "phlebotomist",
        }
    }
}
