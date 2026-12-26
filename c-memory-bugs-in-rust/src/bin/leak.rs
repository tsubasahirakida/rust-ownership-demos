// 引数に forget を渡すと、わざと解放させない
fn main() {
    let forget = std::env::args().nth(1).as_deref() == Some("forget");
    for _ in 0..1000 {
        let buf = vec![b'a'; 1024];
        if forget {
            std::mem::forget(buf); // 安全な Rust で呼べる。buf は解放されない
        }
    }
    println!("done");
}
