use actix_web::web::{self, ServiceConfig};

use crate::handlers;

pub fn configure(app: &mut ServiceConfig) {
    app.service(
        web::scope("/phlebotomists")
            .route("/signup", web::post().to(handlers::phlebotomist::signup))
            .route("/signup/google", web::post().to(handlers::phlebotomist::google_signup))
            .route("/login", web::post().to(handlers::phlebotomist::login))
            .route("/login/google", web::post().to(handlers::phlebotomist::google_login))
            .route(
                "/login/phone/request",
                web::post().to(handlers::phlebotomist::phone_login_request),
            )
            .route(
                "/login/phone/verify",
                web::post().to(handlers::phlebotomist::phone_login_verify),
            )
            .route("/logout", web::post().to(handlers::phlebotomist::logout))
            .route(
                "/email/verify/request",
                web::post().to(handlers::phlebotomist::email_verification_request),
            )
            .route(
                "/email/verify/confirm",
                web::post().to(handlers::phlebotomist::email_verification_confirm),
            )
            .route(
                "/password/reset/request",
                web::post().to(handlers::phlebotomist::password_reset_request),
            )
            .route(
                "/password/reset/confirm",
                web::post().to(handlers::phlebotomist::password_reset_confirm),
            )
            .route("/password", web::patch().to(handlers::phlebotomist::change_password))
            .route("/profile", web::patch().to(handlers::phlebotomist::update_profile))
            .route("/account", web::delete().to(handlers::phlebotomist::delete_account)),
    );
}
