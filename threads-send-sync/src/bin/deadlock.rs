use std::sync::{Arc, Barrier, Mutex, mpsc};
use std::thread;
use std::time::Duration;

fn main() {
    let a = Arc::new(Mutex::new(0));
    let b = Arc::new(Mutex::new(0));
    // 2つのスレッドが1つ目のロックを取るまで待ち合わせる
    let barrier = Arc::new(Barrier::new(2));
    let (done_tx, done_rx) = mpsc::channel();

    let orders = [
        ("a→b", Arc::clone(&a), Arc::clone(&b)),
        ("b→a", Arc::clone(&b), Arc::clone(&a)),
    ];
    for (name, first, second) in orders {
        let barrier = Arc::clone(&barrier);
        let done_tx = done_tx.clone();
        thread::spawn(move || {
            let _first = first.lock().unwrap();
            println!("{name}: 1つ目を取った");
            barrier.wait();
            let _second = second.lock().unwrap(); // ここで止まる
            println!("{name}: 2つ目を取った");
            let _ = done_tx.send(name);
        });
    }

    // 止まったままにならないよう、2秒だけ待つ
    match done_rx.recv_timeout(Duration::from_secs(2)) {
        Ok(name) => println!("{name} が終わった"),
        Err(_) => println!("2秒待っても、どちらも終わらない"),
    }
    // main が終わると、残りのスレッドごとプロセスが終了する
}
