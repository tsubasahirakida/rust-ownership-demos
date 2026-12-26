use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

/// ハンドラが返すエラー。種類ごとにステータスコードが決まる
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("タスクがありません")]
    NotFound,
    #[error("{0}")]
    Invalid(&'static str),
    #[error("サーバでエラーが起きました")]
    Database(#[from] sqlx::Error),
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = match &self {
            AppError::NotFound => StatusCode::NOT_FOUND,
            AppError::Invalid(_) => StatusCode::UNPROCESSABLE_ENTITY,
            AppError::Database(source) => {
                // 原因はログにだけ出し、クライアントには返さない
                eprintln!("database error: {source}");
                StatusCode::INTERNAL_SERVER_ERROR
            }
        };
        let body = ErrorBody {
            error: self.to_string(),
        };
        (status, Json(body)).into_response()
    }
}
