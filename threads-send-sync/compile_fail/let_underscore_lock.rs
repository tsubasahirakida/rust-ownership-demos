use std::sync::Mutex;

fn main() {
    let count = Mutex::new(0);
    let _ = count.lock();
    println!("ロックしたつもりの区間");
}
