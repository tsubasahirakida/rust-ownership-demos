// crate はこのクレートのルートを指す
use crate::price::{self, TAX_PERCENT};

/// 買い物かご
#[derive(Debug, Default)]
pub struct Cart {
    prices: Vec<u32>, // pub がないので、外から直接は触れない
}

impl Cart {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, price: u32) {
        self.prices.push(price);
    }

    pub fn len(&self) -> usize {
        self.prices.len()
    }

    pub fn is_empty(&self) -> bool {
        self.prices.is_empty()
    }

    pub fn total(&self) -> u32 {
        price::with_tax(self.prices.iter().sum())
    }

    pub fn summary(&self) -> String {
        format!(
            "{}点、{}円（税{}%込み）",
            self.len(),
            self.total(),
            TAX_PERCENT
        )
    }
}
