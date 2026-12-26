use sqlx::SqlitePool;
use web_api_with_axum::{app, setup};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // mode=rwc は、ファイルがなければ作る指定
    let pool = SqlitePool::connect("sqlite:tasks.db?mode=rwc").await?;
    setup(&pool).await?;

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    println!("http://{} で待ち受けます", listener.local_addr()?);
    axum::serve(listener, app(pool)).await?;
    Ok(())
}
