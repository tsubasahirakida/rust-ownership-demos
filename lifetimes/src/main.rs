// 戻り値は、x と y の両方が使える間だけ使える
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

fn main() {
    // 指す先（name）を、参照より長く生かす
    let name = String::from("Rust");
    let shown;
    {
        shown = &name;
    }
    println!("{shown}");

    // longest の戻り値は、短い方が生きている範囲で使う
    let first = String::from("borrow checker");
    let result;
    {
        let second = String::from("lifetime");
        result = longest(&first, &second);
        println!("長い方: {result}");
    }
}
