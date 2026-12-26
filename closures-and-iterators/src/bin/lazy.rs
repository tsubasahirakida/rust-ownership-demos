fn main() {
    let numbers = [1, 2, 3, 4, 5];

    let pipeline = numbers
        .iter()
        .map(|n| {
            println!("map    {n}");
            n * 10
        })
        .filter(|n| {
            println!("filter {n}");
            *n >= 20
        })
        .take(2);

    println!("--- ここまで何も呼ばれていない ---");
    let result: Vec<u32> = pipeline.collect();
    println!("{result:?}");
}
