// macro_rules! の読み方：引数の形ごとに、展開するコードを書く
macro_rules! max_of {
    // 引数が1つのとき
    ($x:expr) => {
        $x
    };
    // 2つ以上のとき。$(...),+ は「, 区切りで1回以上」
    ($x:expr, $($rest:expr),+) => {
        std::cmp::max($x, max_of!($($rest),+))
    };
}

fn main() {
    println!("{}", max_of!(3));
    println!("{}", max_of!(3, 9, 4));
}
