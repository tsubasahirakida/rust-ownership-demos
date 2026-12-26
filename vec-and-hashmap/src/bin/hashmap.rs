use std::collections::HashMap;

fn main() {
    let mut stock = HashMap::new();
    let name = String::from("apple");
    stock.insert(name, 3); // name はマップへムーブする
    stock.insert(String::from("banana"), 0);

    // キーが String でも、&str で引ける
    println!("{:?}", stock.get("apple"));
    println!("{:?}", stock.get("cherry"));
    println!("{}", stock.contains_key("banana"));

    // 値だけをコピーで取り出す（ないときは 0）
    let apples = stock.get("apple").copied().unwrap_or(0);
    println!("apples={apples}");

    // insert は、前の値があれば返す
    println!("{:?}", stock.insert(String::from("apple"), 5));

    // entry: なければ入れて、値への可変参照を受け取る
    *stock.entry(String::from("cherry")).or_insert(10) -= 1;
    *stock.entry(String::from("banana")).or_default() += 2;

    println!("{:?}", stock.remove("cherry"));
    println!("len={} apple={}", stock.len(), stock["apple"]);
}
