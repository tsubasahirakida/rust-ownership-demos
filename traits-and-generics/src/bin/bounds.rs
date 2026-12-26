use std::fmt::Display;

// 自分のトレイトは、標準ライブラリの型にも実装できる
trait Summary {
    fn summary(&self) -> String;
}

impl Summary for u32 {
    fn summary(&self) -> String {
        format!("数値 {self}")
    }
}

impl Summary for Vec<u32> {
    fn summary(&self) -> String {
        format!("{}件の数値", self.len())
    }
}

// 境界：T は Display と Clone を実装した型に限る
fn twice<T: Display + Clone>(value: &T) -> String {
    let copy = value.clone();
    format!("{value} {copy}")
}

// where に分けて書く形。意味は同じ
fn label_all<T, U>(key: &T, value: &U) -> String
where
    T: Display,
    U: Summary,
{
    format!("{key}: {}", value.summary())
}

// 引数の impl Trait は、ジェネリクスの短い書き方
fn print_summary(item: &impl Summary) {
    println!("{}", item.summary());
}

// 戻り値の impl Trait は「Summary を実装した、ある1つの型」
fn default_count() -> impl Summary {
    3_u32
}

fn main() {
    println!("{}", twice(&"ab"));
    println!("{}", twice(&7));
    println!("{}", label_all(&"件数", &vec![1, 2, 3]));
    print_summary(&42_u32);
    print_summary(&default_count());
}
