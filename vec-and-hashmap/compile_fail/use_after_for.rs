fn main() {
    let titles = vec![String::from("設計"), String::from("実装")];
    for title in titles {
        println!("{title}");
    }
    println!("{} 件", titles.len());
}
