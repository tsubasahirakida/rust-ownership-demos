// 参照が生きているのは、最後に使った所まで
fn main() {
    let mut scores = vec![72, 85, 90];

    let first = &scores[0];
    println!("最初の点: {first}"); // first を使うのはここが最後

    scores.push(60); // first はもう使わないので、借りた状態は終わっている
    println!("{scores:?}");

    {
        let edit = &mut scores;
        edit.push(70);
    } // edit はここでスコープを抜ける

    let count = &scores;
    println!("件数: {}", count.len());

    // 引数の中で読むのは、push が書き換えを始める前に終わる
    scores.push(scores.len() as i32);
    println!("{scores:?}");
}
