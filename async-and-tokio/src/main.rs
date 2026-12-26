async fn greet(name: &str) -> String {
    println!("  greet の中: {name}");
    format!("こんにちは、{name}さん")
}

#[tokio::main]
async fn main() {
    println!("1. greet を呼ぶ");
    let future = greet("田中");
    println!("2. 呼んだだけで、まだ何も起きていない");
    let message = future.await;
    println!("3. {message}");
}
