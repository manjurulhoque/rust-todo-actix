use crate::models::{CreateTodo, Todo};
use sqlx::{Pool, Postgres};

pub async fn fetch_all_todos(pool: &Pool<Postgres>) -> Result<Vec<Todo>, sqlx::Error> {
    sqlx::query_as::<_, Todo>("SELECT id, title, description, completed FROM todos")
        .fetch_all(pool)
        .await
}

pub async fn create_todo(pool: &Pool<Postgres>, data: CreateTodo) -> Result<Todo, sqlx::Error> {
    sqlx::query_as::<_, Todo>(
        "INSERT INTO todos (title, description) VALUES ($1, $2) RETURNING id, title, description, completed"
    )
        .bind(data.title)
        .bind(data.description)
        .fetch_one(pool)
        .await
}

pub async fn get_todo(pool: &Pool<Postgres>, id: i32) -> Result<Todo, sqlx::Error> {
    sqlx::query_as::<_, Todo>("SELECT * FROM todos WHERE id = $1") // Add the type here
        .bind(id)
        .fetch_one(pool)
        .await
}