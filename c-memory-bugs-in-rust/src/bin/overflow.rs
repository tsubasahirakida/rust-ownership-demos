// 引数の添字に書き込む。範囲外なら panic する
// C の malloc と同じく、ヒープの列(Vec)で試す
#[allow(clippy::useless_vec)] // 配列に変えず、わざと Vec にする
fn main() {
    let mut scores = vec![72, 85, 90];
    let index: usize = std::env::args()
        .nth(1)
        .and_then(|text| text.parse().ok())
        .unwrap_or(3); // 有効なのは 0〜2
    scores[index] = 100;
    println!("scores[{index}] = {}", scores[index]);
}
