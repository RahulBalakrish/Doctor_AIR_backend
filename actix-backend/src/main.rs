use actix_cors::Cors;
use actix_web::{middleware::Logger, web, App, HttpServer};
use std::env;

use dotenv::dotenv;

use crate::middleware::auth::AuthMiddleware;
use crate::state::AppState;

mod errors;
mod handlers;
mod middleware;
mod models;
mod routes;
mod services;
mod state;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();
    env_logger::init();

    let db_url = env::var("DATABASE_URL")
        .map_err(|err| std::io::Error::new(std::io::ErrorKind::Other, err.to_string()))?;
    let jwt_secret = env::var("JWT_SECRET")
        .map_err(|err| std::io::Error::new(std::io::ErrorKind::Other, err.to_string()))?;
    let jwt_ttl_secs: i64 = env::var("JWT_TTL_SECS")
        .unwrap_or_else(|_| "86400".to_string())
        .parse::<i64>()
        .unwrap_or(86400);
    let otp_ttl_secs: i64 = env::var("OTP_TTL_SECS")
        .unwrap_or_else(|_| "300".to_string())
        .parse::<i64>()
        .unwrap_or(300);
    let otp_max_attempts: i32 = env::var("OTP_MAX_ATTEMPTS")
        .unwrap_or_else(|_| "3".to_string())
        .parse::<i32>()
        .unwrap_or(3);

    let db_pool = sqlx::PgPool::connect(&db_url)
        .await
        .map_err(|err| std::io::Error::new(std::io::ErrorKind::Other, err.to_string()))?;

    let auth_service = services::AuthService::new(
        db_pool.clone(),
        jwt_secret.clone(),
        jwt_ttl_secs,
    );
    let user_service = services::UserService::new(db_pool.clone());
    let otp_service = services::OtpService::new(db_pool.clone(), otp_ttl_secs, otp_max_attempts);
    let appointment_service = services::AppointmentService::new(db_pool.clone());
    let messaging_service = services::MessagingService::new(db_pool.clone());
    let search_service = services::SearchService::new(db_pool.clone());
    let admin_service = services::AdminService::new(db_pool.clone());
    let notification_service = services::NotificationService::new(db_pool.clone());
    let health_documents_service = services::HealthDocumentsService::new(db_pool.clone());

    HttpServer::new(move || {
        let cors = Cors::permissive();

        App::new()
            .app_data(web::Data::new(AppState {
                db: db_pool.clone(),
                auth_service: auth_service.clone(),
                user_service: user_service.clone(),
                otp_service: otp_service.clone(),
                jwt_secret: jwt_secret.clone(),
                appointment_service: appointment_service.clone(),
                messaging_service: messaging_service.clone(),
                search_service: search_service.clone(),
                admin_service: admin_service.clone(),
                notification_service: notification_service.clone(),
                health_documents_service: health_documents_service.clone(),
            }))
            .wrap(cors)
            .wrap(Logger::default())
            .wrap(AuthMiddleware)
            .configure(routes::configure)
    })
    .bind((
        env::var("DOMAIN").unwrap_or_else(|_| "0.0.0.0".to_string()),
        env::var("PORT")
            .unwrap_or_else(|_| "9000".to_string())
            .parse::<u16>()
            .unwrap_or(9000),
    ))?
    .run()
    .await
}
