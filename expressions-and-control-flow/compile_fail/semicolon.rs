fn add_tax(price: u32) -> u32 {
    price * 110 / 100;
}

fn main() {
    println!("{}", add_tax(3000));
}
