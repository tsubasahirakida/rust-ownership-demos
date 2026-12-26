// Cell と RefCell：共有参照を通して中身を変える
use std::cell::{Cell, RefCell};
use std::rc::Rc;

struct Counter {
    hits: Cell<u32>,
}

impl Counter {
    // &self なのに値が変わる
    fn hit(&self) {
        self.hits.set(self.hits.get() + 1);
    }
}

fn main() {
    let counter = Counter { hits: Cell::new(0) };
    counter.hit();
    counter.hit();
    println!("hits = {}", counter.hits.get());

    let log = RefCell::new(vec!["起動".to_string()]); // mut は付けていない
    {
        let mut entries = log.borrow_mut(); // RefMut（ガード）
        entries.push("受付".to_string());
    } // ここでガードが破棄され、借用が終わる
    println!("{:?}", log.borrow());

    // Rc<RefCell<T>>：複数の持ち主が変更する
    let shared = Rc::new(RefCell::new(Vec::new()));
    let writer_a = Rc::clone(&shared);
    let writer_b = Rc::clone(&shared);
    writer_a.borrow_mut().push("A");
    writer_b.borrow_mut().push("B");
    println!(
        "{:?}（持ち主 {}）",
        shared.borrow(),
        Rc::strong_count(&shared)
    );
}
