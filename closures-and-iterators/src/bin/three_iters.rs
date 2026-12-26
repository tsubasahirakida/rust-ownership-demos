fn main() {
    let mut prices = vec![100, 200, 300];

    // iter()：&T を順に渡す。for p in &prices と同じ
    let total: u32 = prices.iter().sum();
    println!("合計 {total}");

    // iter_mut()：&mut T を順に渡す。for p in &mut prices と同じ
    prices.iter_mut().for_each(|p| *p += 10);
    println!("{prices:?}");

    // into_iter()：T を順に渡す。for p in prices と同じ。prices は使えなくなる
    let labels: Vec<String> = prices.into_iter().map(|p| format!("{p}円")).collect();
    println!("{labels:?}");
}
