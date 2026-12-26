use std::thread;
use std::time::Duration;

fn main() {
    let name = String::from("在庫");

    // move で name の所有権を新しいスレッドに移す
    let handle = thread::spawn(move || {
        for i in 1..=3 {
            println!("{name}の確認 {i}");
            thread::sleep(Duration::from_millis(10));
        }
        name.len() // スレッドの戻り値
    });

    for i in 1..=3 {
        println!("main {i}");
        thread::sleep(Duration::from_millis(10));
    }

    // join はスレッドの終了を待ち、戻り値を受け取る
    let bytes = handle.join().expect("スレッドが panic しました");
    println!("戻り値: {bytes}");
}
