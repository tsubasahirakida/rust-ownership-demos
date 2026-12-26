// axum 0.7 までの :id の書き方は、0.8 ではルートの登録時に panic する
use axum::Router;
use axum::routing::get;

fn main() {
    let _app: Router = Router::new().route("/tasks/:id", get(|| async { "task" }));
}
