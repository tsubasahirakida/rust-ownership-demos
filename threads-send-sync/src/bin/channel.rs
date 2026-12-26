use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel::<String>();

    for worker in 1..=2 {
        let tx = tx.clone(); // 送信側は複製できる
        thread::spawn(move || {
            let report = format!("worker {worker} 完了");
            tx.send(report).expect("受信側がありません");
            // report はここでは使えない（所有権を送った）
        });
    }
    drop(tx); // 元の送信側を捨てる。残すと受信が終わらない

    // すべての送信側が破棄されるとループが終わる
    let mut reports: Vec<String> = rx.iter().collect();
    reports.sort(); // 届く順番は決まらないので並べ替える
    println!("{reports:?}");
}
