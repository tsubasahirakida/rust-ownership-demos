fn greeting() -> &String {
    let text = String::from("こんにちは");
    &text
}

fn main() {
    println!("{}", greeting());
}
