fn parity(n: u32) -> &'static str {
    match n {
        x if x % 2 == 0 => "偶数",
        x if x % 2 == 1 => "奇数",
    }
}

fn main() {
    println!("{}", parity(3));
}
