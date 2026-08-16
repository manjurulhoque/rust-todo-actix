mod models;
mod db;
mod handlers;
mod auth;

use actix_web::middleware::Logger;
use actix_web::{web, App, HttpServer};
use actix_web_httpauth::middleware::HttpAuthentication;
use dotenv::dotenv;
use sqlx::postgres::PgPoolOptions;
use std::env;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let pool = PgPoolOptions::new()
        .max_connections(100)
        .connect(&database_url)
        .await
        .expect("Failed to create pool");

    println!("🚀 Server started successfully at http://127.0.0.1:8080");

    HttpServer::new(move || {
        let auth_middleware = HttpAuthentication::with_fn(auth::validator);

        App::new()
            .wrap(Logger::default())
            .app_data(web::Data::new(pool.clone()))
            .service(handlers::core_handlers::health_check)
            .service(
                web::scope("/auth")
                    .service(handlers::auth_handlers::register)
                    .service(handlers::auth_handlers::login),
            )
            .service(
                web::scope("/todos")
                    .wrap(auth_middleware)
                    .service(handlers::todo_handlers::my_todos)
                    .service(handlers::todo_handlers::get_todos)
                    .service(handlers::todo_handlers::add_todo)
                    .service(handlers::todo_handlers::get_todo)
                    .service(handlers::todo_handlers::update_todo)
                    .service(handlers::todo_handlers::delete_todo),
            )
    })
        .bind(("127.0.0.1", 8080))?
        .run()
        .await
}
