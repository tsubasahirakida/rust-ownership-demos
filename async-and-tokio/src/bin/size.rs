use std::time::Duration;

use tokio::time::sleep;

// buffer を await の後でも使う
async fn keeps_buffer() -> u8 {
    let buffer = [1u8; 1024];
    sleep(Duration::from_millis(1)).await;
    buffer[0]
}

// await の前に必要な値を取り出し、buffer は使い終える
async fn drops_buffer() -> u8 {
    let first = {
        let buffer = [1u8; 1024];
        buffer[0]
    };
    sleep(Duration::from_millis(1)).await;
    first
}

#[tokio::main]
async fn main() {
    let a = keeps_buffer();
    let b = drops_buffer();
    println!("keeps_buffer: {} バイト", size_of_val(&a));
    println!("drops_buffer: {} バイト", size_of_val(&b));
    println!("{} {}", a.await, b.await);
}
