use crate::models::{CreateTodo, Todo, UpdateTodo};
use sqlx::{Pool, Postgres};

pub async fn fetch_all_todos(pool: &Pool<Postgres>) -> Result<Vec<Todo>, sqlx::Error> {
    sqlx::query_as::<_, Todo>(
        "SELECT id, title, description, completed, user_id, created_at, updated_at FROM todos",
    )
    .fetch_all(pool)
    .await
}

pub async fn create_todo(
    pool: &Pool<Postgres>,
    data: CreateTodo,
    user_id: i32,
) -> Result<Todo, sqlx::Error> {
    sqlx::query_as::<_, Todo>(
        "INSERT INTO todos (title, description, user_id)
         VALUES ($1, $2, $3)
         RETURNING id, title, description, completed, user_id, created_at, updated_at",
    )
    .bind(data.title)
    .bind(data.description)
    .bind(user_id)
    .fetch_one(pool)
    .await
}

pub async fn get_todo(pool: &Pool<Postgres>, id: i32) -> Result<Todo, sqlx::Error> {
    sqlx::query_as::<_, Todo>(
        "SELECT id, title, description, completed, user_id, created_at, updated_at
         FROM todos WHERE id = $1",
    )
    .bind(id)
    .fetch_one(pool)
    .await
}

pub async fn update_todo(
    pool: &Pool<Postgres>,
    id: i32,
    data: UpdateTodo,
    user_id: i32,
) -> Result<Todo, sqlx::Error> {
    sqlx::query_as::<_, Todo>(
        "UPDATE todos
         SET title = $1, description = $2, completed = $3, updated_at = NOW()
         WHERE id = $4 AND user_id = $5
         RETURNING id, title, description, completed, user_id, created_at, updated_at",
    )
    .bind(data.title)
    .bind(data.description)
    .bind(data.completed)
    .bind(id)
    .bind(user_id)
    .fetch_one(pool)
    .await
}

pub async fn delete_todo(
    pool: &Pool<Postgres>,
    id: i32,
    user_id: i32,
) -> Result<Todo, sqlx::Error> {
    sqlx::query_as::<_, Todo>(
        "DELETE FROM todos
         WHERE id = $1 AND user_id = $2
         RETURNING id, title, description, completed, user_id, created_at, updated_at",
    )
    .bind(id)
    .bind(user_id)
    .fetch_one(pool)
    .await
}

pub async fn fetch_todos_by_user(
    pool: &Pool<Postgres>,
    user_id: i32,
) -> Result<Vec<Todo>, sqlx::Error> {
    sqlx::query_as::<_, Todo>(
        "SELECT id, title, description, completed, user_id, created_at, updated_at
         FROM todos WHERE user_id = $1",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}
