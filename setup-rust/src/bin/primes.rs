// debug と release で実行時間を比べるための例。200万未満の素数を数える。
use std::time::Instant;

fn is_prime(n: u32) -> bool {
    if n < 2 {
        return false;
    }
    let mut d = 2;
    while d * d <= n {
        if n.is_multiple_of(d) {
            return false;
        }
        d += 1;
    }
    true
}

fn main() {
    let start = Instant::now();
    let mut count = 0;
    for n in 0..2_000_000 {
        if is_prime(n) {
            count += 1;
        }
    }
    println!("素数は{count}個（{:?}）", start.elapsed());
}
