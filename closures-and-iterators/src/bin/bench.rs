use std::hint::black_box;
use std::time::Instant;

// 偶数だけを2乗して足す
fn sum_for(data: &[u64]) -> u64 {
    let mut total = 0;
    for &x in data {
        if x % 2 == 0 {
            total += x * x;
        }
    }
    total
}

fn sum_iter(data: &[u64]) -> u64 {
    data.iter().filter(|&&x| x % 2 == 0).map(|&x| x * x).sum()
}

// 100回呼んだ時間。black_box は、計算が省かれないようにする
fn measure(f: fn(&[u64]) -> u64, data: &[u64]) -> (u64, u128) {
    let start = Instant::now();
    let mut result = 0;
    for _ in 0..100 {
        result = black_box(f(black_box(data)));
    }
    (result, start.elapsed().as_millis())
}

fn main() {
    let data: Vec<u64> = (0..10_000_000).map(|i| i % 1000).collect();

    for round in 1..=5 {
        let (a, for_ms) = measure(sum_for, &data);
        let (b, iter_ms) = measure(sum_iter, &data);
        assert_eq!(a, b);
        println!("{round}回目  for {for_ms}ms  iter {iter_ms}ms");
    }
}
