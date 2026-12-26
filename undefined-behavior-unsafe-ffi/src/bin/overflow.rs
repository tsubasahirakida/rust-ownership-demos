// C の add_100 を Rust で書く
fn add_100(x: i32) -> Option<i32> {
    x.checked_add(100)
}

fn main() {
    let x: i32 = std::env::args()
        .nth(1)
        .and_then(|text| text.parse().ok())
        .unwrap_or(i32::MAX);
    match add_100(x) {
        Some(value) => println!("{x} + 100 = {value}"),
        None => println!("{x} + 100 はあふれる"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overflow_is_none() {
        assert_eq!(add_100(i32::MAX), None);
        assert_eq!(add_100(1), Some(101));
    }
}
