//! 注文の合計を計算するライブラリ

mod cart; // cart.rs を読み込む（非公開）
pub mod price; // price.rs を読み込む（公開）

// cart の中の Cart を、shop::Cart として見せる
pub use cart::Cart;
