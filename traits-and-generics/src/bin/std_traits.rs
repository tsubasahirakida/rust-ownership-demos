use std::fmt;
use std::ops::Add;

#[derive(Debug, Clone, Copy)]
struct Yen(u32);

// Display：{} で表示できるようになる。to_string() も使える
impl fmt::Display for Yen {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}円", self.0)
    }
}

// From：u32 から Yen を作る。into() も使えるようになる
impl From<u32> for Yen {
    fn from(value: u32) -> Self {
        Yen(value)
    }
}

// Add：+ 演算子の中身
impl Add for Yen {
    type Output = Yen;

    fn add(self, other: Yen) -> Yen {
        Yen(self.0 + other.0)
    }
}

fn main() {
    let price = Yen::from(1000);
    let fee: Yen = 500.into();
    let total = price + fee;
    println!("{total}");
    println!("{}", total.to_string().len());
    println!("{total:?}");
}
