use std::time::Duration;

use tokio::time::sleep;

#[tokio::main]
async fn main() {
    let name = String::from("集計");

    // spawn した時点で、タスクは裏で動き始める
    let handle = tokio::spawn(async move {
        println!("{name}: 開始");
        sleep(Duration::from_millis(50)).await;
        println!("{name}: 終了");
        42
    });

    sleep(Duration::from_millis(100)).await;
    println!("main: まだ handle を await していない");

    // タスクが panic すると Err が返る
    let result = handle.await.expect("タスクが失敗しました");
    println!("main: 結果は {result}");
}
