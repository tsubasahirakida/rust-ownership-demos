// 支払い方法。種類ごとに違うデータを持てる
enum Payment {
    Cash,
    Card { last4: String },
}

struct Order {
    price: u32,
    payment: Payment,
}

// 成功なら領収の文、失敗なら理由を返す
fn receipt(order: &Order) -> Result<String, String> {
    if order.price == 0 {
        return Err("金額が0円です".to_string());
    }
    let method = match &order.payment {
        Payment::Cash => "現金".to_string(),
        Payment::Card { last4 } => format!("カード（下4桁 {last4}）"),
    };
    Ok(format!("{}円を{method}で支払いました", order.price))
}

fn main() {
    let last4 = "4242".to_string();
    let inputs = [
        (1200, Payment::Cash),
        (500, Payment::Card { last4 }),
        (0, Payment::Cash),
    ];
    for (price, payment) in inputs {
        let order = Order { price, payment };
        match receipt(&order) {
            Ok(text) => println!("{text}"),
            Err(reason) => println!("失敗: {reason}"),
        }
    }
}
