use sqlx::PgPool;

use crate::services::{
    AdminService, AppointmentService, AuthService, HealthDocumentsService, MessagingService,
    NotificationService, OtpService, SearchService, UserService,
};

#[allow(dead_code)]
pub struct AppState {
    pub db: PgPool,
    pub auth_service: AuthService,
    pub user_service: UserService,
    pub otp_service: OtpService,
    pub appointment_service: AppointmentService,
    pub messaging_service: MessagingService,
    pub search_service: SearchService,
    pub admin_service: AdminService,
    pub notification_service: NotificationService,
    pub health_documents_service: HealthDocumentsService,
    pub jwt_secret: String,
}
