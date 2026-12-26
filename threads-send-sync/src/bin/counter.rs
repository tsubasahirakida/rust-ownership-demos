use std::sync::{Arc, Mutex};
use std::thread;

fn count(threads: u32, times: u32) -> u32 {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();

    for _ in 0..threads {
        // 増えるのは参照カウントだけ。中の値は1つ
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..times {
                let mut value = counter.lock().unwrap();
                *value += 1;
            } // value（ガード）が破棄されると解錠
        }));
    }

    for handle in handles {
        handle.join().expect("スレッドが panic しました");
    }

    *counter.lock().unwrap()
}

fn main() {
    println!("{}", count(8, 1000));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_all_increments() {
        assert_eq!(count(8, 1000), 8000);
    }
}
