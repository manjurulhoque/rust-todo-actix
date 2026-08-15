mod models;
mod db;
mod handlers;
mod auth;

use actix_web::{web, App, HttpServer};
use sqlx::postgres::PgPoolOptions;
use dotenv::dotenv;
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
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .service(handlers::todo_handlers::get_todos)
            .service(handlers::todo_handlers::add_todo)
            .service(handlers::todo_handlers::get_todo)
            .service(handlers::auth_handlers::register)
            .service(handlers::auth_handlers::login)
    })
        .bind(("127.0.0.1", 8080))?
        .run()
        .await
}
