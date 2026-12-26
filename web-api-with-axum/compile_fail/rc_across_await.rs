// コンパイルが通らない例：Rc を .await をまたいで持つハンドラ
use std::rc::Rc;

use axum::Router;
use axum::routing::get;

async fn handler() -> String {
    let name = Rc::new(String::from("axum"));
    tokio::task::yield_now().await;
    name.to_string()
}

fn main() {
    let _app: Router = Router::new().route("/", get(handler));
}
