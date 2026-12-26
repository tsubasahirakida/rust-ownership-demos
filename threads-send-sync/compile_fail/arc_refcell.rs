use std::cell::RefCell;
use std::sync::Arc;
use std::thread;

fn main() {
    let counter = Arc::new(RefCell::new(0));
    let shared = Arc::clone(&counter);
    let handle = thread::spawn(move || {
        *shared.borrow_mut() += 1;
    });
    handle.join().unwrap();
    println!("{}", counter.borrow());
}
