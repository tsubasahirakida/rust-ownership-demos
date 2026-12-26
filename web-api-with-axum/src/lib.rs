mod error;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

pub use error::AppError;

/// 保存しているタスク。応答の JSON にもなる
#[derive(Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
struct Task {
    id: i64,
    title: String,
    note: Option<String>,
    done: bool,
    created_at: String,
}

/// POST /tasks の本文
#[derive(Debug, Deserialize)]
struct CreateTask {
    title: String,
    note: Option<String>,
}

/// GET /tasks のクエリ文字列
#[derive(Debug, Deserialize)]
struct ListParams {
    done: Option<bool>,
}

/// テーブルがなければ作る
pub async fn setup(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS tasks (
            id         INTEGER PRIMARY KEY AUTOINCREMENT,
            title      TEXT    NOT NULL,
            note       TEXT,
            done       BOOLEAN NOT NULL DEFAULT 0,
            created_at TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
        )",
    )
    .execute(pool)
    .await?;
    Ok(())
}

/// ルートの一覧。テストからも呼ぶ
pub fn app(pool: SqlitePool) -> Router {
    Router::new()
        .route("/tasks", get(list_tasks).post(create_task))
        .route("/tasks/{id}", get(get_task).delete(delete_task))
        .route("/tasks/{id}/done", post(complete_task))
        .with_state(pool)
}

async fn list_tasks(
    State(pool): State<SqlitePool>,
    Query(params): Query<ListParams>,
) -> Result<Json<Vec<Task>>, AppError> {
    let tasks = sqlx::query_as::<_, Task>(
        "SELECT id, title, note, done, created_at FROM tasks
         WHERE $1 IS NULL OR done = $1
         ORDER BY id",
    )
    .bind(params.done)
    .fetch_all(&pool)
    .await?;
    Ok(Json(tasks))
}

async fn create_task(
    State(pool): State<SqlitePool>,
    Json(input): Json<CreateTask>,
) -> Result<(StatusCode, Json<Task>), AppError> {
    let title = input.title.trim();
    if title.is_empty() {
        return Err(AppError::Invalid("title は空にできません"));
    }
    let task = sqlx::query_as::<_, Task>(
        "INSERT INTO tasks (title, note) VALUES ($1, $2)
         RETURNING id, title, note, done, created_at",
    )
    .bind(title)
    .bind(input.note)
    .fetch_one(&pool)
    .await?;
    Ok((StatusCode::CREATED, Json(task)))
}

async fn get_task(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
) -> Result<Json<Task>, AppError> {
    let task = sqlx::query_as::<_, Task>(
        "SELECT id, title, note, done, created_at FROM tasks WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&pool)
    .await?
    .ok_or(AppError::NotFound)?;
    Ok(Json(task))
}

async fn complete_task(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
) -> Result<Json<Task>, AppError> {
    let task = sqlx::query_as::<_, Task>(
        "UPDATE tasks SET done = 1 WHERE id = $1
         RETURNING id, title, note, done, created_at",
    )
    .bind(id)
    .fetch_optional(&pool)
    .await?
    .ok_or(AppError::NotFound)?;
    Ok(Json(task))
}

async fn delete_task(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
) -> Result<StatusCode, AppError> {
    let result = sqlx::query("DELETE FROM tasks WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}
