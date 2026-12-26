//! 割引

/// 会員価格（1割引き）の税込み金額を返す
pub fn member(price: u32) -> u32 {
    // super は親モジュール（price）を指す
    super::with_tax(price * 9 / 10)
}
