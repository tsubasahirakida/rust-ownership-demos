// 名前付きフィールドの struct
#[derive(Debug)]
struct Item {
    name: String,
    price: u32,
    stock: u32,
}

// タプル struct。フィールドに名前がなく、.0 で読む
struct Yen(u32);
struct UserId(u32);

// unit struct。フィールドを持たない
struct NoDiscount;

impl NoDiscount {
    fn apply(&self, price: Yen) -> Yen {
        price
    }
}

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
    println!("{} {}円 在庫{}", red_pen.name, red_pen.price, red_pen.stock);

    let user = UserId(7);
    let price = NoDiscount.apply(Yen(pen.price));
    println!("ユーザー{} の支払い: {}円", user.0, price.0);
}
