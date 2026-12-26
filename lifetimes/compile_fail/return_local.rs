fn greet(name: &str) -> &str {
    let text = format!("こんにちは、{name}");
    &text
}

fn main() {
    println!("{}", greet("Aoi"));
}
