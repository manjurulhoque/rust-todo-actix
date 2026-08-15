use crate::db;
use crate::models::CreateTodo;
use actix_web::{get, post, web, HttpResponse, Responder};
use serde_json::json;
use sqlx::{Pool, Postgres};

#[get("/todos")]
pub async fn get_todos(pool: web::Data<Pool<Postgres>>) -> impl Responder {
    match db::fetch_all_todos(pool.get_ref()).await {
        Ok(todos) => HttpResponse::Ok().json(json!({
            "todos": todos
        })),
        Err(_) => HttpResponse::InternalServerError().json(json!({
            "error": "Internal server error",
        })),
    }
}

#[post("/todos")]
pub async fn add_todo(
    pool: web::Data<Pool<Postgres>>,
    item: web::Json<CreateTodo>,
) -> impl Responder {
    match db::create_todo(pool.get_ref(), item.into_inner()).await {
        Ok(todo) => HttpResponse::Created().json(json!({
            "todo": todo
        })),
        Err(_) => HttpResponse::InternalServerError().json(json!({
            "error": "Internal server error",
        })),
    }
}

#[get("/todos/{id}")]
pub async fn get_todo(
    pool: web::Data<Pool<Postgres>>,
    path: web::Path<i32>,
) -> impl Responder {
    let id = path.into_inner();

    // Call your service function
    match db::get_todo(pool.get_ref(), id).await {
        Ok(todo) => HttpResponse::Ok().json(todo),
        Err(sqlx::Error::RowNotFound) => HttpResponse::NotFound().json(json!({
            "error": "No todo found",
        })),
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}
