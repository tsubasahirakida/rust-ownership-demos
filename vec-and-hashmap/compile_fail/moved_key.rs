use std::collections::HashMap;

fn main() {
    let mut stock = HashMap::new();
    let name = String::from("apple");
    stock.insert(name, 3);
    println!("{name}");
}
