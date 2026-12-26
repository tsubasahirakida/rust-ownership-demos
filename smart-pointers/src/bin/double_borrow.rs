// RefCell の二重借用は panic になる。引数なしなら直した版を実行する
use std::cell::RefCell;

fn main() {
    let numbers = RefCell::new(vec![1, 2, 3]);

    if std::env::args().nth(1).as_deref() == Some("panic") {
        let first = numbers.borrow_mut();
        let second = numbers.borrow_mut(); // first がまだ生きている
        println!("{first:?} {second:?}");
    }

    if std::env::args().nth(1).as_deref() == Some("read-write") {
        let reader = numbers.borrow();
        let writer = numbers.borrow_mut(); // 読むガードがある
        println!("{reader:?} {writer:?}");
    }

    if std::env::args().nth(1).as_deref() == Some("write-read") {
        let writer = numbers.borrow_mut();
        let reader = numbers.borrow(); // 書き換えるガードがある
        println!("{writer:?} {reader:?}");
    }

    // borrow どうしは、何度でも借りられる
    {
        let first = numbers.borrow();
        let second = numbers.borrow();
        println!("読むだけなら2つ: {first:?} {second:?}");
    }

    // try_borrow_mut は、panic の代わりに Result を返す
    {
        let _first = numbers.borrow_mut();
        match numbers.try_borrow_mut() {
            Ok(_) => println!("借りられた"),
            Err(e) => println!("借りられない: {e}"),
        }
    }

    // 借用の範囲をブロックで区切れば、次の borrow_mut は通る
    {
        numbers.borrow_mut().push(4);
    }
    numbers.borrow_mut().push(5);
    println!("{:?}", numbers.borrow());
}
