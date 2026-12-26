use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use tower::ServiceExt;
use web_api_with_axum::{app, setup};

/// テストごとに、空のインメモリ DB を持つアプリを作る
async fn test_app() -> Router {
    let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
    setup(&pool).await.unwrap();
    app(pool)
}

/// 1回リクエストを送って、ステータスと本文の JSON を返す
async fn send(app: &Router, method: &str, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    let mut request = Request::builder().method(method).uri(uri);
    let body = match body {
        Some(value) => {
            request = request.header(header::CONTENT_TYPE, "application/json");
            Body::from(value.to_string())
        }
        None => Body::empty(),
    };

    let response = app
        .clone()
        .oneshot(request.body(body).unwrap())
        .await
        .unwrap();

    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, json)
}

#[tokio::test]
async fn missing_task_is_404() {
    let request = Request::builder()
        .uri("/tasks/99")
        .body(Body::empty())
        .unwrap();
    let response = test_app().await.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn create_complete_delete() {
    let app = test_app().await;

    let input = json!({ "title": "  設計書を読む  " });
    let (status, task) = send(&app, "POST", "/tasks", Some(input)).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(task["title"], "設計書を読む");
    assert_eq!(task["done"], false);
    assert_eq!(task["note"], Value::Null);

    let (status, task) = send(&app, "POST", "/tasks/1/done", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(task["done"], true);

    let (_, tasks) = send(&app, "GET", "/tasks?done=false", None).await;
    assert_eq!(tasks, json!([]));

    let (status, _) = send(&app, "DELETE", "/tasks/1", None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = send(&app, "GET", "/tasks/1", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn empty_title_is_rejected() {
    let app = test_app().await;

    let input = json!({ "title": "   " });
    let (status, body) = send(&app, "POST", "/tasks", Some(input)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"], "title は空にできません");
}
