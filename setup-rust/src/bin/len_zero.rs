// clippy の指摘を見るための例。
// 次の allow の行を消して `cargo clippy` を実行すると、指摘が出る。
#[allow(clippy::len_zero)] // 章で指摘を出すために、わざと残している書き方
fn main() {
    let scores = [72, 85, 90];
    if scores.len() == 0 {
        println!("点数がありません");
    } else {
        println!("{}件の点数があります", scores.len());
    }
}
