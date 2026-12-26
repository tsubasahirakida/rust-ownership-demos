fn save(name: String) {
    println!("保存: {name}");
}

fn main() {
    let name = String::from("report");
    for _ in 0..2 {
        save(name);
    }
}
