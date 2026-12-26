fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

fn main() {
    let first = String::from("borrow checker");
    let result;
    {
        let second = String::from("lifetime");
        result = longest(&first, &second);
    }
    println!("長い方: {result}");
}
