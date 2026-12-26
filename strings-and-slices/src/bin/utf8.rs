fn main() {
    let text = "Rust言語";
    println!("len={}", text.len());
    println!("chars={}", text.chars().count());

    // 1文字ずつ取り出し、UTF-8 で何バイトかを調べる
    for c in text.chars() {
        print!("{c}:{} ", c.len_utf8());
    }
    println!();

    // バイトの範囲で切り出す。境界でなければ get は None を返す
    println!("{}", &text[0..4]);
    println!("{}", &text[4..7]);
    println!("{:?}", text.get(4..5));
    println!("{:?}", text.chars().nth(4));

    // 5バイト以内で、文字の境界まで戻して切り詰める
    println!("{}", &text[..text.floor_char_boundary(5)]);

    // 絵文字は複数の char の組み合わせになることがある
    let family = "👨‍👩‍👧";
    println!(
        "family: len={} chars={}",
        family.len(),
        family.chars().count()
    );
}
