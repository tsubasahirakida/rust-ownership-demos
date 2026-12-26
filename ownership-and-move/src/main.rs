fn add_mark(mut title: String) -> String {
    title.push_str("（確認済み）");
    title
}

fn show_score(score: u32) {
    println!("受け取った score = {score}");
}

// 所有権を受け取り、長さと一緒に返す
fn measure(name: String) -> (String, usize) {
    let length = name.len();
    (name, length)
}

fn main() {
    // スコープと所有者
    {
        let note = String::from("牛乳を買う");
        println!("{note}");
    } // ここで note がスコープを抜け、String のバッファが解放される

    // ムーブ
    let s1 = String::from("hello");
    let s2 = s1;
    println!("{s2}");

    // clone はヒープの中身まで複製する
    let a = String::from("hello");
    let b = a.clone();
    println!("{a} {b}");

    // Copy の型は、代入しても元を使える
    let x = 5;
    let y = x;
    println!("{x} {y}");

    // 関数に渡して、戻り値で受け取る
    let title = String::from("設計書");
    let title = add_mark(title);
    println!("{title}");

    // Copy の型は、関数に渡しても元を使える
    let score = 80;
    show_score(score);
    println!("呼んだ後の score = {score}");

    // タプルで返してもらう
    let name = String::from("Rust");
    let (name, length) = measure(name);
    println!("{name} は {length} バイト");
}
