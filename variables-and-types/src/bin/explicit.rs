// オーバーフローしたときの扱いを、コードで選ぶ
fn main() {
    let arg = std::env::args().nth(1).expect("足す数を引数で指定する");
    let add: u8 = arg.parse().expect("0から255の整数");
    let base: u8 = 250;

    println!("checked_add:    {:?}", base.checked_add(add));
    println!("wrapping_add:   {}", base.wrapping_add(add));
    println!("saturating_add: {}", base.saturating_add(add));
}
