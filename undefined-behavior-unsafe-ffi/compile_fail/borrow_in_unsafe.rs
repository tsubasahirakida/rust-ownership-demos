fn main() {
    let mut name = String::from("Rust");
    unsafe {
        let first = &mut name;
        let second = &mut name;
        first.push('!');
        second.push('?');
    }
}
