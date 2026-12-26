fn show(passed: bool) {
    let score: u32;
    if passed {
        score = 80;
    }
    println!("{score}");
}

fn main() {
    show(true);
}
