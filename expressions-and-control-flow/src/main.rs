// 最後の式に ; を付けないので、この値が戻り値になる
fn add_tax(price: u32) -> u32 {
    price * 110 / 100
}

// 途中で返すときは return を使う
fn shipping_fee(total: u32) -> u32 {
    if total >= 5000 {
        return 0;
    }
    500
}

// 戻り値を書かない関数は () を返す
fn print_total(total: u32) {
    println!("合計: {total}円");
}

fn main() {
    // ブロックは式。最後の式がブロックの値になる
    let total = {
        let price = add_tax(3000);
        price + shipping_fee(price)
    };
    print_total(total);

    // if も式。三項演算子の代わりに使える
    let label = if total >= 5000 {
        "5000円以上"
    } else {
        "5000円未満"
    };
    println!("{label}");

    // 戻り値のない関数の値は ()
    #[allow(clippy::let_unit_value)] // () を値として見せるための書き方
    let unit = print_total(total);
    println!("{unit:?}");
}
