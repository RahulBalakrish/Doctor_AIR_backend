use actix_web::{web, App, HttpServer, Responder};
use actix_cors::Cors;
mod auth;
mod routes;
mod vars;

struct AppState {
    app_name: String,
}

#[get("/")]
async fn index(data: web::Data<AppState>) -> String {
    let app_name = &data.app_name; // <- get app_name
    format!("Hello {app_name}!") // <- response with app_name
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(move || {
        //Cors::permissive() should only be used development purposes, not to be used in production
        let cors = Cors::permissive();

        App::new()
            .app_data(web::Data::new(AppState {
                app_name: String::from("Actix Web"),
            }))
            .wrap(cors)
            .wrap(auth::Auth)
            .wrap(actix_web::middleware::Logger::default())
            .configure(routes::patient::configure)
            .configure(routes::doctor::configure)
            .route("/", web::get().to(index))
    })
    .bind(format!("{}:{}", vars::domain(), vars::port()))?
    .run()
    .await
}