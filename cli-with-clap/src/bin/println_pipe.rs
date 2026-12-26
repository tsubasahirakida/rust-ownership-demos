// println! は、出力先が閉じたあとに書こうとすると panic する
fn main() {
    for i in 1..=100_000 {
        println!("{i}");
    }
}
