fn add(prices: &mut [u32]) {
    prices.push(400);
}

fn main() {
    let mut prices = vec![100, 200, 300];
    add(&mut prices);
    println!("{prices:?}");
}
