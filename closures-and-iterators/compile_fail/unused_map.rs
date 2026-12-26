// コンパイルは通るが、警告が出る例
fn main() {
    let numbers = [1, 2, 3];
    numbers.iter().map(|n| n * 2);
}
