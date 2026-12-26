use std::collections::HashMap;
use std::num::ParseIntError;

// 1つでも失敗したら、? でそのまま呼び出し元に返す
fn total(text: &str) -> Result<u32, ParseIntError> {
    let prices: Vec<u32> = text.split(',').map(str::parse).collect::<Result<_, _>>()?;
    Ok(prices.iter().sum())
}

fn main() {
    let text = "3,1,4";

    // 変数の型で、作る型が決まる
    let chars: Vec<&str> = text.split(',').collect();
    // turbofish：メソッドの側に型を書く。_ は要素の型を推論させる
    let same = text.split(',').collect::<Vec<_>>();
    println!("{chars:?} {same:?}");

    // HashMap：(キー, 値) の組を集める
    let stock: HashMap<&str, u32> = [("ペン", 3)].into_iter().collect();
    println!("{stock:?}");

    // String：文字を集める
    let upper: String = "abc".chars().map(|c| c.to_ascii_uppercase()).collect();
    println!("{upper}");

    // Result のイテレータは、Result<Vec<_>, _> にまとめられる
    let ok: Result<Vec<u32>, ParseIntError> = text.split(',').map(str::parse).collect();
    let ng: Result<Vec<u32>, ParseIntError> = "3,x,4".split(',').map(str::parse).collect();
    println!("{ok:?}");
    println!("{ng:?}");
    println!("{:?}", total(text));
}
