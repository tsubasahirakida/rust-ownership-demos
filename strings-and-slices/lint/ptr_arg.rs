fn byte_len(name: &String) -> usize {
    name.len()
}

fn main() {
    println!("{}", byte_len(&String::from("佐藤")));
}
