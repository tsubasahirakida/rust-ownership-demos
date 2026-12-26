use std::error::Error;

// 違う型のエラーを、1つの戻り値の型で返せる
fn parse_price(text: &str) -> Result<u32, Box<dyn Error>> {
    let price: u32 = text.parse()?; // ParseIntError が入る
    if price == 0 {
        return Err("金額が0です".into()); // &str も入る
    }
    Ok(price)
}

fn main() {
    for text in ["120", "abc", "0"] {
        match parse_price(text) {
            Ok(price) => println!("{price}"),
            Err(e) => println!("失敗: {e}"),
        }
    }
}
