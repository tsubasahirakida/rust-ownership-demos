fn main() {
    // 引数がなければ "120" を使う
    let input = std::env::args().nth(1).unwrap_or_else(|| "120".to_string());
    let price: u32 = input.parse().unwrap();
    println!("価格: {price}円");
}
