use std::rc::Rc;
use std::thread;

fn main() {
    let counter = Rc::new(0);
    let shared = Rc::clone(&counter);
    let handle = thread::spawn(move || {
        println!("{shared}");
    });
    handle.join().unwrap();
    println!("{counter}");
}
