// 実行時の引数を u8 に足す。引数しだいで結果が型に収まらなくなる
fn main() {
    let arg = std::env::args().nth(1).expect("足す数を引数で指定する");
    let add: u8 = arg.parse().expect("0から255の整数");
    let base: u8 = 250;

    let sum = base + add;
    println!("{base} + {add} = {sum}");
}
