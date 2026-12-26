// 定数は型を必ず書く。名前は大文字と _
const MAX_SCORE: u32 = 100;

fn main() {
    // let は変更できない束縛。変えるものには mut を付ける
    let name = "rust";
    let mut count = 0;
    count += 1;
    println!("{name} {count}");

    // シャドーイング：同じ名前で新しい変数を作る。型が変わってもよい
    let input = "  42  ";
    let input = input.trim();
    let input: u32 = input.parse().expect("数値の文字列");
    println!("{input} / {MAX_SCORE}");

    // ブロックの中のシャドーイングは、ブロックを抜けると終わる
    let x = 5;
    {
        let x = x * 2;
        println!("内側の x = {x}");
    }
    println!("外側の x = {x}");

    // 値は後から入れてもよい。どの経路でも入ることが分かれば通る
    #[allow(clippy::needless_late_init)] // 後から値を入れられることを見せるための書き方
    let grade;
    if input >= 60 {
        grade = "合格";
    } else {
        grade = "不合格";
    }
    println!("{grade}");

    // タプル：型の違う値をまとめる。.0 .1 で取るか、分解する
    let point: (i32, f64) = (3, 1.5);
    let (px, py) = point;
    println!("{} {px} {py}", point.0);

    // 配列：同じ型で長さが固定。型は [型; 長さ]
    let scores: [u32; 3] = [72, 85, 90];
    let zeros = [0u8; 4];
    println!("{} {} {:?}", scores[0], scores.len(), zeros);
}
