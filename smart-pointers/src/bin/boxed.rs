// Box：値をヒープに置いて、1人で所有する

// 「自分を含む型」は、Box を挟むと大きさが決まる
enum List {
    Cons(i32, Box<List>),
    Nil,
}

fn sum(list: &List) -> i32 {
    match list {
        List::Cons(value, rest) => value + sum(rest),
        List::Nil => 0,
    }
}

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop: {}", self.0);
    }
}

fn main() {
    let boxed = Box::new(5);
    // Deref により、参照と同じように * で中身を読める
    println!("中身 = {}", *boxed + 1);

    let list = List::Cons(
        1,
        Box::new(List::Cons(2, Box::new(List::Cons(3, Box::new(List::Nil))))),
    );
    println!("合計 = {}", sum(&list));

    println!("size_of::<Box<i32>>() = {}", size_of::<Box<i32>>());
    println!("size_of::<List>()     = {}", size_of::<List>());

    {
        let _boxed = Box::new(Noisy("Box の中の値"));
        println!("ブロックの終わりの直前");
    }
    println!("ブロックを抜けた");
}
