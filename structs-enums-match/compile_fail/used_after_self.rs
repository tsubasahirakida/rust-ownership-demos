struct Order {
    total: u32,
}

impl Order {
    // self を受け取るメソッド
    fn into_receipt(self) -> String {
        format!("領収書 {}円", self.total)
    }
}

fn main() {
    let order = Order { total: 1200 };
    println!("{}", order.into_receipt());
    println!("{}", order.total);
}
