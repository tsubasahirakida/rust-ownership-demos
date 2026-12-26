use std::sync::{Barrier, Mutex};
use std::thread;

// 残高を調べるロックと、引くロックが別々
fn withdraw_split(balance: &Mutex<i32>, amount: i32, barrier: &Barrier) {
    let enough = *balance.lock().unwrap() >= amount;
    // ここでロックは外れている。2人とも調べ終えるまで待つ
    barrier.wait();
    if enough {
        *balance.lock().unwrap() -= amount;
    }
}

// 調べてから引くまで、同じガードを持ち続ける
fn withdraw(balance: &Mutex<i32>, amount: i32) {
    let mut value = balance.lock().unwrap();
    if *value >= amount {
        *value -= amount;
    }
}

fn run(split: bool) -> i32 {
    let balance = Mutex::new(100);
    let barrier = Barrier::new(2);
    thread::scope(|s| {
        for _ in 0..2 {
            s.spawn(|| {
                if split {
                    withdraw_split(&balance, 80, &barrier);
                } else {
                    withdraw(&balance, 80);
                }
            });
        }
    });
    balance.into_inner().unwrap()
}

fn main() {
    println!("ロックを分けた: {}", run(true));
    println!("ロックを持ち続けた: {}", run(false));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_lock_overdraws() {
        assert_eq!(run(true), -60);
    }

    #[test]
    fn single_lock_keeps_balance() {
        assert_eq!(run(false), 20);
    }
}
