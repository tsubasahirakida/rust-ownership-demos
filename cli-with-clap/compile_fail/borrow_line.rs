use std::collections::HashMap;
use std::io::BufRead;

fn main() {
    let input = "go rust\nrust".as_bytes();
    let mut counts = HashMap::new();
    for line in input.lines() {
        let line = line.expect("読み込みに失敗");
        for word in line.split_whitespace() {
            *counts.entry(word).or_insert(0) += 1;
        }
    }
    println!("{counts:?}");
}
