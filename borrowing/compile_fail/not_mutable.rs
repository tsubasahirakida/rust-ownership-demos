fn main() {
    let list = Vec::new();
    let edit = &mut list;
    edit.push("a");
    println!("{list:?}");
}
