// 在庫数を返す。知らない品物なら None
fn stock(name: &str) -> Option<u32> {
    if name == "ペン" { Some(8) } else { None }
}

// 半分を返す。奇数なら None
fn half(n: u32) -> Option<u32> {
    if n.is_multiple_of(2) {
        Some(n / 2)
    } else {
        None
    }
}

// 0でなければ Ok、0なら Err
fn non_zero(n: u32) -> Result<u32, String> {
    if n == 0 {
        Err("0です".to_string())
    } else {
        Ok(n)
    }
}

fn main() {
    let some = stock("ペン"); // Some(8)
    let none = stock("消しゴム"); // None

    // map：中身があれば変換する。None は None のまま
    println!("{:?} {:?}", some.map(|n| n + 1), none.map(|n| n + 1));
    // and_then：Option を返す処理をつなぐ
    println!("{:?} {:?}", some.and_then(half), Some(7).and_then(half));
    // unwrap_or：None のときの値を渡す
    println!("{} {}", some.unwrap_or(0), none.unwrap_or(0));
    // unwrap_or_else：None のときだけ呼ぶ処理を渡す
    let fallback = none.unwrap_or_else(|| {
        println!("（代わりの値を計算）");
        100
    });
    println!("{fallback}");
    // unwrap_or_default：型の既定値（u32 なら 0）
    println!("{}", none.unwrap_or_default());
    // ok_or：None を Err にして Result に変える
    println!("{:?}", none.ok_or("在庫がありません"));
    println!("{} {}", some.is_some(), some.is_none());

    let ok = non_zero(8); // Ok(8)
    let err = non_zero(0); // Err("0です")

    println!("{} {}", ok.is_ok(), ok.is_err());
    // map_err：Err の中身だけを変換する
    println!("{:?}", non_zero(0).map_err(|e| format!("読み込み: {e}")));
    // ok：Result を Option にする。エラーの中身は捨てる
    println!("{:?} {:?}", ok.ok(), err.ok());
}
