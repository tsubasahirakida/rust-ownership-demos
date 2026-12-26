// 配列でも Vec でも、その一部でも受けられる
fn total(prices: &[u32]) -> u32 {
    let mut sum = 0;
    for price in prices {
        sum += price;
    }
    sum
}

// 可変スライスは、要素を書き換えられる（長さは変えられない）
fn double(prices: &mut [u32]) {
    for price in prices {
        *price *= 2;
    }
}

fn main() {
    let array = [100, 200, 300];
    let mut list = vec![10, 20, 30, 40];

    println!("{}", total(&array));
    println!("{}", total(&list));
    println!("{}", total(&list[1..3]));

    double(&mut list[..2]);
    println!("{list:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn total_accepts_a_part_of_an_array() {
        let prices = [100, 200, 300];
        assert_eq!(total(&prices[1..]), 500);
    }
}
