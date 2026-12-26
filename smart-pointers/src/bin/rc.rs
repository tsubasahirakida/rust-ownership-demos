// Rc：参照カウントで持ち主を複数にする
use std::rc::Rc;

struct Settings {
    name: String,
}

impl Drop for Settings {
    fn drop(&mut self) {
        println!("drop: {}", self.name);
    }
}

fn main() {
    let original = Rc::new(Settings {
        name: "共通の設定".to_string(),
    });
    println!("作った直後: {}", Rc::strong_count(&original));

    let for_api = Rc::clone(&original);
    println!("clone の後: {}", Rc::strong_count(&original));

    {
        let for_batch = Rc::clone(&original);
        println!("{}を使う: {}", for_batch.name, Rc::strong_count(&original));
    }
    println!("ブロックを抜けた後: {}", Rc::strong_count(&original));

    drop(original);
    println!(
        "original を捨てた後も使える: {}（{}）",
        for_api.name,
        Rc::strong_count(&for_api)
    );
}
