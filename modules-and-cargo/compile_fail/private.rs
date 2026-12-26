mod price {
    pub fn with_tax(price: u32) -> u32 {
        price + tax(price)
    }

    fn tax(price: u32) -> u32 {
        price / 10
    }
}

fn main() {
    println!("{}", price::with_tax(100));
    println!("{}", price::tax(100));
}
