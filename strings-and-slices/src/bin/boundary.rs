fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 引数で、先頭から何バイト切り出すかを受け取る（例: -- 5）
    let n: usize = match std::env::args().nth(1) {
        Some(arg) => arg.parse()?,
        None => 4,
    };
    let text = "Rust言語";
    println!("{}", &text[..n]);
    Ok(())
}
