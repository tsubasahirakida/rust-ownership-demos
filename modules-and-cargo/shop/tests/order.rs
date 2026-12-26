// 統合テスト：ライブラリの公開された部分だけを、外のクレートとして使う
use shop::{Cart, price};

#[test]
fn total_includes_tax() {
    let mut cart = Cart::new();
    cart.add(120);
    cart.add(80);
    assert_eq!(cart.total(), 220);
}

#[test]
fn member_price() {
    assert_eq!(price::discount::member(1000), 990);
}
