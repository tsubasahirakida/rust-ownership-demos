use std::time::{Duration, Instant};

use tokio::time::sleep;

async fn fetch(name: &str, millis: u64) -> String {
    sleep(Duration::from_millis(millis)).await;
    format!("{name}を取得")
}

#[tokio::main]
async fn main() {
    let start = Instant::now();
    let user = fetch("ユーザー", 200).await;
    let orders = fetch("注文", 300).await;
    println!(
        "順番に await: {user}、{orders}（{}ms）",
        start.elapsed().as_millis()
    );

    let start = Instant::now();
    let (user, orders) = tokio::join!(fetch("ユーザー", 200), fetch("注文", 300));
    println!(
        "join!: {user}、{orders}（{}ms）",
        start.elapsed().as_millis()
    );
}
