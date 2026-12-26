use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::time::sleep;

// 直し方1: ガードを持つ範囲を、await の手前で閉じる
async fn add_scoped(total: Arc<Mutex<u32>>) {
    {
        let mut value = total.lock().unwrap();
        *value += 1;
    } // ここで解錠される
    sleep(Duration::from_millis(10)).await;
}

// 直し方2: await をまたいでロックするなら tokio の Mutex
async fn add_async_lock(total: Arc<tokio::sync::Mutex<u32>>) {
    let mut value = total.lock().await;
    sleep(Duration::from_millis(10)).await;
    *value += 1;
}

#[tokio::main]
async fn main() {
    let total = Arc::new(Mutex::new(0));
    let handles: Vec<_> = (0..10)
        .map(|_| tokio::spawn(add_scoped(Arc::clone(&total))))
        .collect();
    for handle in handles {
        handle.await.expect("タスクが失敗しました");
    }
    println!("std の Mutex: {}", total.lock().unwrap());

    let total = Arc::new(tokio::sync::Mutex::new(0));
    let handles: Vec<_> = (0..10)
        .map(|_| tokio::spawn(add_async_lock(Arc::clone(&total))))
        .collect();
    for handle in handles {
        handle.await.expect("タスクが失敗しました");
    }
    println!("tokio の Mutex: {}", total.lock().await);
}
