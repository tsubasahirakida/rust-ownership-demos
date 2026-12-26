fn consume(text: String) {
    println!("受け取った: {text}");
}

fn main() {
    let text = String::from("hello");
    let view = &text;
    consume(text);
    println!("長さ {}", view.len());
}
