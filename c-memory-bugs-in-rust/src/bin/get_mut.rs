// 範囲外を失敗として扱いたいときは get_mut を使う
fn set_score(scores: &mut [u32], index: usize, value: u32) -> bool {
    match scores.get_mut(index) {
        Some(slot) => {
            *slot = value;
            true
        }
        None => false,
    }
}

fn main() {
    let mut scores = vec![72, 85, 90];
    println!("{}", set_score(&mut scores, 1, 100));
    println!("{}", set_score(&mut scores, 3, 100));
    println!("{scores:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn out_of_range_changes_nothing() {
        let mut scores = vec![72, 85, 90];
        assert!(!set_score(&mut scores, 3, 100));
        assert_eq!(scores, vec![72, 85, 90]);
    }
}
