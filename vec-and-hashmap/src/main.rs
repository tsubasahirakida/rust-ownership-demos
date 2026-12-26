fn main() {
    // 空の Vec を作って push する。型は中身から推論される
    let mut names = Vec::new();
    for name in ["Aoi", "Ren"] {
        names.push(name);
    }

    // vec! で最初の要素を書いて作る
    let scores = vec![72, 85, 90];

    println!("{names:?} {scores:?}");
    println!("len={} first={}", scores.len(), scores[0]);
}
