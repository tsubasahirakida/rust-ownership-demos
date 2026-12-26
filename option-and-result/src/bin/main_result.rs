fn main() -> Result<(), Box<dyn std::error::Error>> {
    let line = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "120,3".to_string());
    let (price, quantity) = line.split_once(',').ok_or("区切りの , がありません")?;
    let price: u32 = price.parse()?;
    let quantity: u32 = quantity.parse()?;
    println!("合計 {}円", u64::from(price) * u64::from(quantity));
    Ok(())
}
