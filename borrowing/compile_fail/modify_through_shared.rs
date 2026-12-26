fn add_item(list: &Vec<u32>) {
    list.push(1);
}

fn main() {
    let mut list = Vec::new();
    add_item(&list);
    list.push(2);
    println!("{list:?}");
}
