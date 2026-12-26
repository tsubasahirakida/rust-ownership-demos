// 名前付きフィールドの struct
#[derive(Debug)]
#[allow(dead_code)] // name と stock は {:?} の表示でしか使わない
struct Item {
    name: String,
    price: u32,
    stock: u32,
}

// タプル struct。フィールドに名前がなく、.0 で読む
struct Yen(u32);
struct UserId(u32);

fn new_item(name: String, price: u32) -> Item {
    // 変数名とフィールド名が同じなら、name: name を name と書ける
    Item {
        name,
        price,
        stock: 0,
    }
}

fn main() {
    let pen = new_item("ペン".to_string(), 120);

    // struct update 構文。指定しないフィールドは pen から取る
    let red_pen = Item {
        name: "赤ペン".to_string(),
        ..pen
    };
    println!("{pen:?}");
    println!("{red_pen:?}");

    let user = UserId(7);
    let price = Yen(pen.price);
    println!("ユーザー{} の支払い: {}円", user.0, price.0);
}
