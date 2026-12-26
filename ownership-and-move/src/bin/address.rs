// ムーブと clone で、ヒープのバッファの場所がどうなるかを表示する
fn main() {
    let s1 = String::from("hello");
    println!(
        "s1: バッファ {:p}, 長さ {}, 容量 {}",
        s1.as_ptr(),
        s1.len(),
        s1.capacity()
    );

    let s2 = s1; // ムーブ
    println!(
        "s2: バッファ {:p}, 長さ {}, 容量 {}",
        s2.as_ptr(),
        s2.len(),
        s2.capacity()
    );

    let s3 = s2.clone();
    println!(
        "s3: バッファ {:p}, 長さ {}, 容量 {}",
        s3.as_ptr(),
        s3.len(),
        s3.capacity()
    );

    println!("String 自体の大きさ: {} バイト", size_of::<String>());
}
