// panic が起きると、途中の値の Drop が呼ばれる（巻き戻し）
struct Guard(&'static str);

impl Drop for Guard {
    fn drop(&mut self) {
        println!("drop: {}", self.0);
    }
}

fn step(divisor: u32) {
    let _inner = Guard("step の中の値");
    let result = 100 / divisor; // 0 なら panic
    println!("結果: {result}");
}

fn main() {
    let divisor: u32 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(5);
    let _outer = Guard("main の中の値");
    step(divisor);
}
