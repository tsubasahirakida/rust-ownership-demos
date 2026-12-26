use std::sync::Arc;
use std::thread;

fn main() {
    let counter = Arc::new(0);
    let shared = Arc::clone(&counter);
    let handle = thread::spawn(move || {
        *shared += 1;
    });
    handle.join().unwrap();
    println!("{counter}");
}
