use std::collections::HashMap;

// 単語ごとの出現回数を数える
fn count_words(text: &str) -> HashMap<&str, u32> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

fn main() {
    let text = "to be or not to be that is the question";
    let counts = count_words(text);

    // HashMap の順番は決まっていない
    for (word, count) in &counts {
        print!("{word}={count} ");
    }
    println!();

    // 順番をそろえたいときは、Vec に移して並べ替える
    let mut rows = Vec::new();
    for (word, count) in &counts {
        rows.push((*word, *count));
    }
    rows.sort();
    println!("{rows:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_repeated_words() {
        let counts = count_words("a b a");
        assert_eq!(counts.get("a"), Some(&2));
        assert_eq!(counts.get("b"), Some(&1));
        assert_eq!(counts.get("c"), None);
    }
}
