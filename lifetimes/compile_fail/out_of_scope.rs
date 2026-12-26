fn main() {
    let shown;
    {
        let name = String::from("Rust");
        shown = &name;
    }
    println!("{shown}");
}
