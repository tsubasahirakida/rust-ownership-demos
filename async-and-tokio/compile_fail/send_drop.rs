use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::time::sleep;

async fn add(total: Arc<Mutex<u32>>) {
    let mut value = total.lock().unwrap();
    *value += 1;
    drop(value); // 明示的に解錠しても通らない
    sleep(Duration::from_millis(10)).await;
}

#[tokio::main]
async fn main() {
    let total = Arc::new(Mutex::new(0));
    let handle = tokio::spawn(add(Arc::clone(&total)));
    handle.await.unwrap();
}
