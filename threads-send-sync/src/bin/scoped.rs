use std::thread;

fn main() {
    let scores = vec![72, 85, 90];
    let mut total = 0;
    let mut max = 0;

    thread::scope(|s| {
        // scores は共有参照で、2つのスレッドから読める
        s.spawn(|| total = scores.iter().sum());
        s.spawn(|| max = scores.iter().copied().max().unwrap_or(0));
    }); // ここで2つのスレッドの終了を待つ

    // scope の後は、借りていた値をまた使える
    println!("{scores:?} 合計={total} 最大={max}");
}
