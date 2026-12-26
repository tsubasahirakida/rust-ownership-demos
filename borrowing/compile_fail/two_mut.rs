fn main() {
    let mut name = String::from("Rust");
    let first = &mut name;
    let second = &mut name;
    first.push('!');
    second.push('?');
    println!("{name}");
}
