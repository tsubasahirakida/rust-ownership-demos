use std::thread;

fn main() {
    let name = String::from("在庫");
    let handle = thread::spawn(|| {
        println!("{name}の確認");
    });
    handle.join().unwrap();
}
