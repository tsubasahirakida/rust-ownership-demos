use serde::Serialize;
use shop::{Cart, price};

#[derive(Serialize)]
struct Receipt {
    count: usize,
    total: u32,
}

fn main() -> Result<(), serde_json::Error> {
    let mut cart = Cart::new();
    cart.add(120);
    cart.add(80);
    println!("{}", cart.summary());
    println!("会員なら {}円", price::discount::member(200));

    let receipt = Receipt {
        count: cart.len(),
        total: cart.total(),
    };
    println!("{}", serde_json::to_string(&receipt)?);
    Ok(())
}
