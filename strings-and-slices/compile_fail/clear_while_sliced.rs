fn first_word(text: &str) -> &str {
    text.split_whitespace().next().unwrap_or("")
}

fn main() {
    let mut line = String::from("GET /users");
    let method = first_word(&line);
    line.clear();
    println!("{method}");
}
