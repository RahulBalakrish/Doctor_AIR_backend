use actix_web::{web, App, HttpServer};
use actix_cors::Cors;
use std::collections::HashMap;
use std::sync::Mutex;
mod auth;
mod db;
mod google;
mod handlers;
mod models;
mod routes;
mod state;
mod vars;

use crate::state::AppState;

async fn index(data: web::Data<AppState>) -> String {
    let app_name = &data.app_name; // <- get app_name
    format!("Hello {app_name}!") // <- response with app_name
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let db_url = vars::db_url();
    let db_pool = sqlx::PgPool::connect(&db_url)
        .await
        .map_err(|err| std::io::Error::new(std::io::ErrorKind::Other, err.to_string()))?;

    HttpServer::new(move || {
        //Cors::permissive() should only be used development purposes, not to be used in production
        let cors = Cors::permissive();

        App::new()
            .app_data(web::Data::new(AppState {
                app_name: String::from("Actix Web"),
                db: db_pool.clone(),
                sessions: Mutex::new(HashMap::new()),
                otps: Mutex::new(HashMap::new()),
                email_verifications: Mutex::new(HashMap::new()),
                password_resets: Mutex::new(HashMap::new()),
                rate_limits: Mutex::new(HashMap::new()),
            }))
            .wrap(cors)
            .wrap(auth::Auth)
            .wrap(actix_web::middleware::Logger::default())
            .configure(routes::patient::configure)
            .configure(routes::doctor::configure)
            .configure(routes::physician::configure)
            .configure(routes::phlebotomist::configure)
            .route("/", web::get().to(index))
    })
    .bind(format!("{}:{}", vars::domain(), vars::port()))?
    .run()
    .await
}
