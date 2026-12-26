// 本体が必ず x を返しても、シグネチャだけでは決まらない
fn first(x: &str, y: &str) -> &str {
    println!("{y}");
    x
}

fn main() {
    println!("{}", first("a", "b"));
}
