fn main() {
    // Vec の範囲外を見せるため、配列にしない
    #[allow(clippy::useless_vec)]
    let v = vec![10, 20, 30];

    // get は範囲外でも None を返す
    println!("{:?}", v.get(1));
    println!("{:?}", v.get(10));
    match v.get(10) {
        Some(value) => println!("値: {value}"),
        None => println!("10番目はありません"),
    }
    println!("{:?} {:?}", v.first(), v.last());

    // 引数に panic を渡したときだけ、添字で範囲外を読む
    if std::env::args().nth(1).as_deref() == Some("panic") {
        println!("{}", v[10]);
    }
}
