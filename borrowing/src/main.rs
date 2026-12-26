struct Counter {
    name: String,
    count: u32,
}

// 共有参照を受け取る。読むだけで、持ち主は変わらない
fn describe(counter: &Counter) -> String {
    format!("{}: {}", counter.name, counter.count)
}

// 可変参照を受け取る。指す先を書き換えられる
fn increment(counter: &mut Counter) {
    counter.count += 1;
}

fn add_ten(n: &mut u32) {
    *n += 10;
}

fn main() {
    let mut counter = Counter {
        name: String::from("来客"),
        count: 0,
    };

    // 共有参照は何本でも持てる
    let first = &counter;
    let second = &counter;
    println!("{} / {}", describe(first), describe(second));

    // 可変参照を渡して書き換える。持ち主は counter のまま
    increment(&mut counter);
    add_ten(&mut counter.count);
    println!("{}", describe(&counter));

    // * で参照先に書き込む
    let mut total = 10;
    let r = &mut total;
    *r += 5;
    println!("total = {total}");

    // 可変参照は Copy でないが、関数に渡すときは借り直すので何度も使える
    let mut score = 0;
    let handle = &mut score;
    add_ten(handle);
    add_ten(handle);
    println!("score = {score}");
}
