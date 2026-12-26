// "価格,数量" の文字列を読み、合計金額を返す（match だけで書く版）
fn total_price(line: &str) -> Result<u64, String> {
    let (price, quantity) = match line.split_once(',') {
        Some(pair) => pair,
        None => return Err("区切りの , がありません".to_string()),
    };
    let price: u32 = match price.parse() {
        Ok(n) => n,
        Err(e) => return Err(format!("価格が数値ではありません: {e}")),
    };
    let quantity: u32 = match quantity.parse() {
        Ok(n) => n,
        Err(e) => return Err(format!("数量が数値ではありません: {e}")),
    };
    if quantity == 0 {
        return Err("数量が0です".to_string());
    }
    Ok(u64::from(price) * u64::from(quantity))
}

fn main() {
    for line in ["120,3", "120", "abc,3", "120,0"] {
        match total_price(line) {
            Ok(total) => println!("{line:?} -> 合計 {total}円"),
            Err(reason) => println!("{line:?} -> 失敗: {reason}"),
        }
    }
}
