// 生成された宣言を取り込んで、中身を表示する
const BINDINGS: &str = include_str!(concat!(env!("OUT_DIR"), "/bindings.rs"));

fn main() {
    println!("{BINDINGS}");
}
