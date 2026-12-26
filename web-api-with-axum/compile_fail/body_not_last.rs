// コンパイルが通らない例：本文を読む Json を、引数の最後に置いていない
use axum::extract::State;
use axum::routing::post;
use axum::{Json, Router};
use serde::Deserialize;
use sqlx::SqlitePool;

#[derive(Deserialize)]
struct CreateTask {
    title: String,
}

async fn create_task(Json(input): Json<CreateTask>, State(_pool): State<SqlitePool>) -> String {
    input.title
}

fn main() {
    let _app: Router<SqlitePool> = Router::new().route("/tasks", post(create_task));
}
