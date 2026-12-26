use std::time::Duration;

use tokio::time::sleep;

// 破棄されるときに表示する値
struct Cleanup;

impl Drop for Cleanup {
    fn drop(&mut self) {
        println!("  後片付け（Future が破棄された）");
    }
}

async fn slow_job() -> &'static str {
    let _cleanup = Cleanup;
    println!("  開始");
    sleep(Duration::from_millis(500)).await;
    println!("  この行は表示されない");
    "完了"
}

#[tokio::main]
async fn main() {
    // 先に終わった分岐を採り、残りの Future は破棄する
    tokio::select! {
        result = slow_job() => println!("結果: {result}"),
        _ = sleep(Duration::from_millis(100)) => println!("100ms で打ち切り"),
    }
}
