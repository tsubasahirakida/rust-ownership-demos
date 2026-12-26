use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let stock = Mutex::new(vec!["りんご"]);

    // ブロックを抜けるとガードが破棄されて解錠される
    {
        let mut items = stock.lock().unwrap();
        items.push("みかん");
    }
    println!("解錠後: {:?}", stock.lock().unwrap());

    // ロックを持ったまま panic すると poisoned になる
    let balance = Arc::new(Mutex::new(100));
    let shared = Arc::clone(&balance);
    let result = thread::spawn(move || {
        let _guard = shared.lock().unwrap();
        panic!("更新の途中で失敗");
    })
    .join();
    println!("join は Err か: {}", result.is_err());

    match balance.lock() {
        Ok(value) => println!("残高: {value}"),
        Err(poisoned) => println!("poisoned。中の値: {}", poisoned.into_inner()),
    }
}
