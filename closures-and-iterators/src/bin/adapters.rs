fn main() {
    let words = ["a", "bb", "ccc"];
    let nums = [1, 2, 3, 4, 5];

    // アダプタ：新しいイテレータを作る
    let v: Vec<usize> = words.iter().map(|w| w.len()).collect();
    println!("map        {v:?}");
    let v: Vec<&i32> = nums.iter().filter(|n| *n % 2 == 1).collect();
    println!("filter     {v:?}");
    let v: Vec<i32> = ["1", "x", "3"]
        .iter()
        .filter_map(|s| s.parse().ok())
        .collect();
    println!("filter_map {v:?}");
    let v: Vec<(usize, &&str)> = words.iter().enumerate().collect();
    println!("enumerate  {v:?}");
    let v: Vec<(&&str, &i32)> = words.iter().zip(&nums).collect();
    println!("zip        {v:?}");
    let v: Vec<&i32> = nums.iter().skip(1).take(3).collect();
    println!("skip, take {v:?}");
    let v: Vec<&i32> = nums
        .iter()
        .take(2)
        .chain(nums.iter().rev().take(2))
        .collect();
    println!("chain, rev {v:?}");
    let v: Vec<char> = words.iter().flat_map(|w| w.chars()).collect();
    println!("flat_map   {v:?}");

    // 消費するメソッド：値を作って終わる
    let sum: i32 = nums.iter().sum();
    println!("sum      {sum}");
    println!("count    {}", nums.iter().filter(|n| **n > 2).count());
    println!("fold     {}", nums.iter().fold(0, |acc, n| acc * 10 + n));
    println!("find     {:?}", nums.iter().find(|n| **n > 2));
    println!("position {:?}", nums.iter().position(|n| *n == 3));
    println!("any      {}", nums.iter().any(|n| *n > 4));
    println!("all      {}", nums.iter().all(|n| *n > 0));
    println!("min, max {:?} {:?}", nums.iter().min(), nums.iter().max());
    nums.iter().take(2).for_each(|n| println!("for_each {n}"));

    // Vec のメソッドにもクロージャを渡せる。こちらは Vec をその場で書き換える
    let mut stock = vec![("ノート", 200), ("ペン", 120), ("消しゴム", 80)];
    stock.sort_by_key(|item| item.1);
    println!("{stock:?}");
    stock.retain(|item| item.1 >= 100);
    println!("{stock:?}");
}
