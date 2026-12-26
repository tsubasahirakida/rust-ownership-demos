use std::mem::size_of;

// 引数を &str にすると、String も文字列リテラルも受けられる
fn greet(name: &str) {
    println!("こんにちは、{name}さん");
}

fn main() {
    // 型そのものの大きさ
    println!("String: {} バイト", size_of::<String>());
    println!("&str: {} バイト", size_of::<&str>());

    // String はバッファを持ち、容量が足りる間は同じ場所に書き足す
    let mut text = String::with_capacity(16);
    text.push_str("Rust");
    println!(
        "len={} capacity={} ptr={:p}",
        text.len(),
        text.capacity(),
        text.as_ptr()
    );

    // &str は text の一部を指す。コピーは作らない
    let head: &str = &text[0..2];
    println!("head={head} len={} ptr={:p}", head.len(), head.as_ptr());

    // リテラルは実行ファイルの中の文字列を指す
    let literal: &'static str = "Rust";
    println!("literal ptr={:p}", literal.as_ptr());

    // &String は &str として渡せる（deref coercion）
    let owned = String::from("佐藤");
    greet(&owned);
    greet("鈴木");
    greet(owned.as_str());

    // &str から String を作る3つの書き方
    let a = "abc".to_string();
    let b = String::from("abc");
    let c = "abc".to_owned();
    println!("{a} {b} {c}");

    // + は左の String をムーブして、右の &str を書き足す
    let first = String::from("Hello, ");
    let second = String::from("Rust");
    let joined = first + &second;
    println!("{joined} / {second}");
}
