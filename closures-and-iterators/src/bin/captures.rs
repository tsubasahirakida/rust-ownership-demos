// Fn を受ける：呼ぶだけで、何度でも呼べる
fn apply_twice(f: impl Fn(u32) -> u32, x: u32) -> u32 {
    f(f(x))
}

// FnMut を受ける：呼ぶと中の状態が変わるので mut が要る
fn call_three_times(mut f: impl FnMut()) {
    f();
    f();
    f();
}

// FnOnce を受ける：1回だけ呼ぶ
fn run_once(f: impl FnOnce() -> String) -> String {
    f()
}

fn main() {
    // 共有参照で捕まえる（Fn）
    let tax = 10;
    let add_tax = |price: u32| price * (100 + tax) / 100;
    println!("{}", apply_twice(add_tax, 1000));
    println!("tax = {tax}"); // 借りただけなので、まだ使える

    // 可変参照で捕まえる（FnMut）
    let mut count = 0;
    call_three_times(|| count += 1);
    println!("count = {count}");

    // 所有権を持ち出す（FnOnce）
    let name = String::from("Rust");
    let greet = move || {
        let owned = name; // name を本体の外へ移す
        format!("こんにちは、{owned}")
    };
    println!("{}", run_once(greet));

    // move：値をクロージャに移す。呼び出し方は Fn のまま
    let prefix = String::from("ID");
    let label = move |n: u32| format!("{prefix}-{n}");
    println!("{} {}", label(1), label(2));

    // Copy の型を move すると、コピーが入る
    let mut total = 0;
    let mut add = move || {
        total += 1;
        total
    };
    println!("{} {}", add(), add());
    println!("外の total = {total}");

    // move を外すと、可変参照で捕まえる
    let mut total = 0;
    let mut add = || {
        total += 1;
        total
    };
    println!("{} {}", add(), add());
    println!("外の total = {total}");

    // クロージャは1つずつ別の型。1つの Vec に入れるなら Box<dyn Fn>
    let steps: Vec<Box<dyn Fn(u32) -> u32>> = vec![Box::new(|n| n + 1), Box::new(|n| n * 10)];
    let result = steps.iter().fold(1, |acc, step| step(acc));
    println!("{result}");
}
