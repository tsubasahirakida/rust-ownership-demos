use std::time::{Duration, Instant};

use tokio::time::sleep;

// 100ms ごとに、開始からの経過時間を表示する
async fn ticker(start: Instant) {
    for i in 1..=4 {
        sleep(Duration::from_millis(100)).await;
        println!("  tick {i}: {}ms", start.elapsed().as_millis());
    }
}

// スレッドを1本だけ使うランタイム
#[tokio::main(flavor = "current_thread")]
async fn main() {
    println!("std::thread::sleep を async の中で呼ぶ");
    let start = Instant::now();
    let handle = tokio::spawn(ticker(start));
    sleep(Duration::from_millis(150)).await;
    std::thread::sleep(Duration::from_millis(500)); // スレッドごと止まる
    handle.await.expect("ticker が失敗しました");

    println!("spawn_blocking に移す");
    let start = Instant::now();
    let handle = tokio::spawn(ticker(start));
    sleep(Duration::from_millis(150)).await;
    tokio::task::spawn_blocking(|| std::thread::sleep(Duration::from_millis(500)))
        .await
        .expect("処理が失敗しました");
    handle.await.expect("ticker が失敗しました");
}
