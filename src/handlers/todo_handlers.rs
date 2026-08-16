use crate::db;
use crate::models::{Claims, CreateTodo, UpdateTodo};
use actix_web::{delete, get, post, put, web, HttpResponse, Responder};
use serde_json::json;
use sqlx::{Pool, Postgres};

#[get("")]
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

#[post("")]
pub async fn add_todo(
    pool: web::Data<Pool<Postgres>>,
    claims: web::ReqData<Claims>,
    item: web::Json<CreateTodo>,
) -> impl Responder {
    match db::create_todo(pool.get_ref(), item.into_inner(), claims.user_id).await {
        Ok(todo) => HttpResponse::Created().json(json!({
            "todo": todo
        })),
        Err(_) => HttpResponse::InternalServerError().json(json!({
            "error": "Internal server error",
        })),
    }
}

#[get("/me")]
pub async fn my_todos(
    pool: web::Data<Pool<Postgres>>,
    claims: web::ReqData<Claims>,
) -> impl Responder {
    match db::fetch_todos_by_user(pool.get_ref(), claims.user_id).await {
        Ok(todos) => HttpResponse::Ok().json(json!({
            "todos": todos
        })),
        Err(_) => HttpResponse::InternalServerError().json(json!({
            "error": "Internal server error",
        })),
    }
}

#[get("/{id}")]
pub async fn get_todo(
    pool: web::Data<Pool<Postgres>>,
    path: web::Path<i32>,
) -> impl Responder {
    let id = path.into_inner();

    match db::get_todo(pool.get_ref(), id).await {
        Ok(todo) => HttpResponse::Ok().json(todo),
        Err(sqlx::Error::RowNotFound) => HttpResponse::NotFound().json(json!({
            "error": "No todo found",
        })),
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}

#[put("/{id}")]
pub async fn update_todo(
    pool: web::Data<Pool<Postgres>>,
    claims: web::ReqData<Claims>,
    path: web::Path<i32>,
    item: web::Json<UpdateTodo>,
) -> impl Responder {
    let id = path.into_inner();

    match db::update_todo(pool.get_ref(), id, item.into_inner(), claims.user_id).await {
        Ok(todo) => HttpResponse::Ok().json(json!({
            "todo": todo
        })),
        Err(sqlx::Error::RowNotFound) => HttpResponse::NotFound().json(json!({
            "error": "No todo found",
        })),
        Err(_) => HttpResponse::InternalServerError().json(json!({
            "error": "Internal server error",
        })),
    }
}

#[delete("/{id}")]
pub async fn delete_todo(
    pool: web::Data<Pool<Postgres>>,
    claims: web::ReqData<Claims>,
    path: web::Path<i32>,
) -> impl Responder {
    let id = path.into_inner();

    match db::delete_todo(pool.get_ref(), id, claims.user_id).await {
        Ok(todo) => HttpResponse::Ok().json(json!({
            "todo": todo
        })),
        Err(sqlx::Error::RowNotFound) => HttpResponse::NotFound().json(json!({
            "error": "No todo found",
        })),
        Err(_) => HttpResponse::InternalServerError().json(json!({
            "error": "Internal server error",
        })),
    }
}
