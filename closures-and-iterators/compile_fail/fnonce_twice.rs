fn main() {
    let name = String::from("Rust");
    let take_name = move || name;
    let a = take_name();
    let b = take_name();
    println!("{a} {b}");
}
