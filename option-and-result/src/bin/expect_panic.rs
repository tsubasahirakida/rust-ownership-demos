fn main() {
    let input = std::env::args().nth(1).unwrap_or_else(|| "120".to_string());
    let price: u32 = input.parse().expect("価格は0以上の整数で指定してください");
    println!("価格: {price}円");

    // 失敗しないはずの処理には、成功するはずの理由を書く
    let port: u16 = "8080".parse().expect("8080 は u16 に収まる数字のリテラル");
    println!("ポート: {port}");
}
