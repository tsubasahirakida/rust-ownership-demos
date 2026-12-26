// Box<dyn Error> のままで種類を調べるには downcast が要る
use std::error::Error;
use std::num::ParseIntError;

fn parse_price(text: &str) -> Result<u32, Box<dyn Error>> {
    let price: u32 = text.parse()?;
    if price == 0 {
        return Err("金額が0です".into());
    }
    Ok(price)
}

fn main() {
    for text in ["abc", "0"] {
        match parse_price(text) {
            Ok(price) => println!("{price}円"),
            Err(e) => match e.downcast_ref::<ParseIntError>() {
                Some(parse) => println!("{text:?}: 数値の形式の誤り（{parse}）"),
                None => println!("{text:?}: それ以外（{e}）"),
            },
        }
    }
}
