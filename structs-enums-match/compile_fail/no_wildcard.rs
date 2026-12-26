fn size(n: u32) -> &'static str {
    match n {
        0 => "なし",
        1 | 2 => "少し",
        3..=9 => "いくつか",
    }
}

fn main() {
    println!("{}", size(100));
}
