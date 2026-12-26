fn main() {
    // loop は break で値を返せる
    let mut n: u64 = 1;
    let over_1000 = loop {
        n *= 3;
        if n > 1000 {
            break n;
        }
    };
    println!("{over_1000}");

    // while は条件が真の間くり返す
    let mut left = 3;
    while left > 0 {
        print!("{left} ");
        left -= 1;
    }
    println!();

    // for と範囲。0..3 は3を含まず、1..=3 は3を含む
    for i in 0..3 {
        print!("{i} ");
    }
    println!();
    for i in (1..=3).rev() {
        print!("{i} ");
    }
    println!();

    // 配列の要素を順に取り出す
    let scores = [72, 85, 90];
    for score in scores {
        print!("{score} ");
    }
    println!();

    // ラベルを付けると、外側のループを抜けられる
    'outer: for a in 1..10 {
        for b in a..10 {
            if a * b == 42 {
                println!("{a} x {b} = 42");
                break 'outer;
            }
        }
    }
}
