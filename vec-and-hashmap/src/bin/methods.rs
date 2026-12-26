fn main() {
    let mut v = vec![3, 1, 4];
    v.push(1);
    println!("push {v:?}");
    let last = v.pop();
    println!("pop {last:?} {v:?}");
    println!("{v:?} len={} empty={}", v.len(), v.is_empty());

    v.insert(0, 5);
    println!("insert {v:?}");
    let removed = v.remove(1);
    println!("remove {removed} {v:?}");

    v.extend([9, 2, 2]);
    println!("extend {v:?} contains(9)={}", v.contains(&9));

    v.sort();
    println!("sort {v:?}");
    v.dedup();
    println!("dedup {v:?}");

    v.retain(|x| *x != 4);
    println!("retain {v:?}");

    let mut words = vec!["banana", "fig", "apple"];
    words.sort_by_key(|w| w.len());
    println!("sort_by_key {words:?}");
}
