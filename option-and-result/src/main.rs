// "価格,数量" の文字列を読み、合計金額を返す（? を使う版）
fn total_price(line: &str) -> Result<u64, String> {
    let (price, quantity) = line
        .split_once(',')
        .ok_or_else(|| "区切りの , がありません".to_string())?;
    let price: u32 = price
        .parse()
        .map_err(|e| format!("価格が数値ではありません: {e}"))?;
    let quantity: u32 = quantity
        .parse()
        .map_err(|e| format!("数量が数値ではありません: {e}"))?;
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
