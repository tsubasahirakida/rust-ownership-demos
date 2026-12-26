// if 式の版
fn fizzbuzz_if(n: u32) -> String {
    if n.is_multiple_of(15) {
        "FizzBuzz".to_string()
    } else if n.is_multiple_of(3) {
        "Fizz".to_string()
    } else if n.is_multiple_of(5) {
        "Buzz".to_string()
    } else {
        n.to_string()
    }
}

// match の版。余りの組で場合分けする
fn fizzbuzz_match(n: u32) -> String {
    match (n % 3, n % 5) {
        (0, 0) => "FizzBuzz".to_string(),
        (0, _) => "Fizz".to_string(),
        (_, 0) => "Buzz".to_string(),
        _ => n.to_string(),
    }
}

// 数値と範囲のパターン
fn size(n: u32) -> &'static str {
    match n {
        0 => "なし",
        1 | 2 => "少し",
        3..=9 => "いくつか",
        _ => "たくさん",
    }
}

fn main() {
    for n in 1..=15 {
        assert_eq!(fizzbuzz_if(n), fizzbuzz_match(n));
        print!("{} ", fizzbuzz_match(n));
    }
    println!();
    for n in [0, 2, 7, 100] {
        println!("{n}: {}", size(n));
    }
}
