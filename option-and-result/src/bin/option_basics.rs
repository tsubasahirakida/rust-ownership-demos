// 値段を調べる。知らない品物には値段がないので Option を返す
fn price_of(name: &str) -> Option<u32> {
    match name {
        "ペン" => Some(120),
        "ノート" => Some(200),
        _ => None,
    }
}

// Option を返す関数の中では、? は None ならそこで None を返す
fn total_of(first: &str, second: &str) -> Option<u32> {
    Some(price_of(first)? + price_of(second)?)
}

fn show(name: &str) {
    // 1. match：2つの場合を両方書く
    match price_of(name) {
        Some(price) => println!("{name}は{price}円"),
        None => println!("{name}は扱っていません"),
    }
}

fn main() {
    show("ペン");
    show("消しゴム");

    // 2. if let：値があるときだけ使う
    if let Some(price) = price_of("ノート") {
        println!("ノートは{price}円");
    }

    // let else：値がなければ抜けて、あれば続ける
    let Some(price) = price_of("ペン") else {
        println!("ペンがありません");
        return;
    };
    println!("ペン2本で{}円", price * 2);

    println!("{:?}", total_of("ペン", "ノート"));
    println!("{:?}", total_of("ペン", "消しゴム"));
}
