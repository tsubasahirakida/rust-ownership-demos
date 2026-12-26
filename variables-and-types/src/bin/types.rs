// 数値と文字の型、型の変換
fn main() {
    let a = 10; // 何も指定しなければ i32
    let b = 2.5; // 何も指定しなければ f64
    let big: u64 = 10_000_000_000; // _ は桁区切り
    println!("{a} {b} {big}");

    // 整数の割り算は0に向かって切り捨てる
    println!("{} {}", 7 / 2, -7 / 2);
    println!("{}", 7.0 / 2.0);

    // char は Unicode スカラ値1つ。大きさは4バイト
    let c: char = 'あ';
    println!("{c} {} {}バイト", c as u32, size_of::<char>());

    // 広げる変換は From / into。値は失われない
    let small: i32 = 300;
    let wide: i64 = i64::from(small);
    println!("{wide}");

    // as は無条件に変換する。入りきらない値は切り捨てや丸めになる
    println!("{}", small as u8);
    println!("{}", -1_i32 as u32);
    println!("{} {}", 3.9_f64 as i32, 1000.0_f64 as u8);

    // try_from は入りきらないことを失敗として返す
    println!("{:?}", u8::try_from(small));
    println!("{:?}", u8::try_from(200_i32));
}
