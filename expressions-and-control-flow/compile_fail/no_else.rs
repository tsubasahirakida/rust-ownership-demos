fn main() {
    let total = 6000;
    let fee = if total >= 5000 {
        0
    };
    println!("{fee}");
}
