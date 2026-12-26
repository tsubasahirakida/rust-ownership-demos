//! 金額の計算

pub mod discount; // price/discount.rs を読み込む

/// 税率（%）。クレートの中だけで使える
pub(crate) const TAX_PERCENT: u32 = 10;

/// 税込みの金額を返す。1円未満は切り捨てる。
///
/// ```
/// assert_eq!(shop::price::with_tax(100), 110);
/// ```
pub fn with_tax(price: u32) -> u32 {
    price + tax(price)
}

// pub がないので、このモジュールと子モジュールの中だけで使える
fn tax(price: u32) -> u32 {
    price * TAX_PERCENT / 100
}

#[cfg(test)]
mod tests {
    use super::*; // 親モジュールの非公開の関数も使える

    #[test]
    fn tax_is_rounded_down() {
        assert_eq!(tax(105), 10);
    }
}
