use actix_web::web::{self, ServiceConfig};

use crate::handlers;

pub fn configure(app: &mut ServiceConfig) {
    app.service(
        web::scope("/doctors")
            .route("/signup", web::post().to(handlers::doctor::signup))
            .route("/signup/google", web::post().to(handlers::doctor::google_signup))
            .route("/login", web::post().to(handlers::doctor::login))
            .route("/login/google", web::post().to(handlers::doctor::google_login))
            .route("/login/phone/request", web::post().to(handlers::doctor::phone_login_request))
            .route("/login/phone/verify", web::post().to(handlers::doctor::phone_login_verify))
            .route("/logout", web::post().to(handlers::doctor::logout))
            .route("/email/verify/request", web::post().to(handlers::doctor::email_verification_request))
            .route("/email/verify/confirm", web::post().to(handlers::doctor::email_verification_confirm))
            .route("/password/reset/request", web::post().to(handlers::doctor::password_reset_request))
            .route("/password/reset/confirm", web::post().to(handlers::doctor::password_reset_confirm))
            .route("/password", web::patch().to(handlers::doctor::change_password))
            .route("/profile", web::patch().to(handlers::doctor::update_profile))
            .route("/account", web::delete().to(handlers::doctor::delete_account)),
    );
}
